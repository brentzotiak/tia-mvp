//! Module 7 — `knowledge_graph.rs`: nodes, edges, and the queries over them.
//!
//! People, projects, events and how they relate — the layer that lets Tia answer
//! "who is Dave", "what is Rescue Desk", "what did we decide about billing"
//! without re-reading a transcript.
//!
//! The recovery was the thinnest of the ten (2 blocks, node/proposition types
//! only), so most of this is **rebuilt from spec**: the design's entry points
//! (`kg_query`, `kg_upsert`), the node/proposition vocabulary from the
//! launch-readiness transcript's KG section, and a KML subset — `QUERY
//! Kind(subject, relation, object)` with `*` wildcards — for the query entry
//! point. What survived and is kept: nodes carry a kind and a label; edges are
//! bidirectional propositions; both live in stable memory and survive upgrades.
//!
//! Storage is the module's own map (MemoryId 5) with four key spaces, so
//! neighbour queries are an index read instead of a full scan:
//!
//! ```text
//! n:<id>                     node JSON
//! e:<from>|<rel>|<to>        edge JSON
//! o:<from>|<edge id>         outgoing adjacency
//! i:<to>|<edge id>           incoming adjacency
//! ```

use std::cell::RefCell;
use std::collections::BTreeMap;

use candid::CandidType;
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::gospel::Draft;
use super::manager::RequestContext;
use super::orchestrator::Route;
use super::store::{self, Mem};

thread_local! {
    static KG: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(5));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    KG.with(|m| f(&mut m.borrow_mut()))
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct Node {
    pub id: String,
    /// person | project | event | fact | place | org — free text, not an enum, so
    /// a new kind never needs a canister upgrade.
    pub kind: String,
    pub label: String,
    pub props: BTreeMap<String, String>,
    pub at: u64,
    pub updated: u64,
    pub mentions: u64,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct Edge {
    pub id: String,
    pub from: String,
    pub relation: String,
    pub to: String,
    pub at: u64,
}

fn node_key(id: &str) -> String {
    format!("n:{id}")
}

fn edge_key(from: &str, relation: &str, to: &str) -> String {
    format!("e:{from}|{relation}|{to}")
}

/// Stable, readable id: lowercase, punctuation to dashes, collapsed.
pub use crate::modules::store::slug;

fn save_node(node: &Node) -> Result<(), String> {
    let json = serde_json::to_string(node).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| store::put(m, &node_key(&node.id), &json));
    Ok(())
}

pub fn get(id: &str) -> Option<Node> {
    with(|m| store::get(m, &node_key(id))).and_then(|j| serde_json::from_str(&j).ok())
}

/// Store or refresh a fact. The id is the slug of the label, so the same person
/// mentioned twice lands on one node; a repeat mention bumps `mentions` instead
/// of duplicating.
pub fn upsert(kind: &str, label: &str) -> Result<String, String> {
    upsert_with(kind, label, BTreeMap::new())
}

pub fn upsert_with(
    kind: &str,
    label: &str,
    props: BTreeMap<String, String>,
) -> Result<String, String> {
    let label = label.trim();
    if label.is_empty() {
        return Err("A knowledge node needs a label".to_string());
    }
    let id = slug(label);
    if id.is_empty() {
        return Err("That label has no letters or numbers in it".to_string());
    }
    let now = crate::now();
    let node = match get(&id) {
        Some(mut existing) => {
            existing.mentions += 1;
            existing.updated = now;
            if !kind.trim().is_empty() {
                existing.kind = kind.trim().to_lowercase();
            }
            existing.label = label.to_string();
            for (k, v) in props {
                existing.props.insert(k, v);
            }
            existing
        }
        None => Node {
            id: id.clone(),
            kind: if kind.trim().is_empty() {
                "fact".to_string()
            } else {
                kind.trim().to_lowercase()
            },
            label: label.to_string(),
            props,
            at: now,
            updated: now,
            mentions: 1,
        },
    };
    save_node(&node)?;
    Ok(id)
}

/// Link two facts. Both ends must exist, so the graph cannot fill with dangling
/// edges from a typo'd id. Re-linking is a no-op that refreshes the timestamp.
pub fn link(from: &str, relation: &str, to: &str) -> Result<String, String> {
    if get(from).is_none() {
        return Err(format!("Unknown node: {from}"));
    }
    if get(to).is_none() {
        return Err(format!("Unknown node: {to}"));
    }
    let relation = relation.trim().to_lowercase().replace(' ', "_");
    if relation.is_empty() {
        return Err("A link needs a relation".to_string());
    }
    let id = format!("{from}|{relation}|{to}");
    let edge = Edge {
        id: id.clone(),
        from: from.to_string(),
        relation,
        to: to.to_string(),
        at: crate::now(),
    };
    let json = serde_json::to_string(&edge).map_err(|e| format!("Encode error: {e}"))?;
    let key = edge_key(&edge.from, &edge.relation, &edge.to);
    with(|m| {
        store::put(m, &key, &json);
        store::put(m, &format!("o:{}|{id}", edge.from), &json);
        store::put(m, &format!("i:{}|{id}", edge.to), &json);
    });
    Ok(id)
}

pub fn unlink(from: &str, relation: &str, to: &str) -> Result<(), String> {
    let relation = relation.trim().to_lowercase().replace(' ', "_");
    let id = format!("{from}|{relation}|{to}");
    with(|m| {
        store::del(m, &edge_key(from, &relation, to));
        store::del(m, &format!("o:{from}|{id}"));
        store::del(m, &format!("i:{to}|{id}"));
    });
    Ok(())
}

fn edges(prefix: &str) -> Vec<Edge> {
    with(|m| store::scan(m, prefix))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Edge>(&v).ok())
        .collect()
}

pub fn out_edges(id: &str) -> Vec<Edge> {
    edges(&format!("o:{id}|"))
}

pub fn in_edges(id: &str) -> Vec<Edge> {
    edges(&format!("i:{id}|"))
}

/// Everything directly connected to a node, as `relation → label`.
pub fn neighbours(id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for edge in out_edges(id) {
        if let Some(node) = get(&edge.to) {
            out.push(format!("{} → {}", edge.relation, node.label));
        }
    }
    for edge in in_edges(id) {
        if let Some(node) = get(&edge.from) {
            out.push(format!("← {} from {}", edge.relation, node.label));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// How many facts Tia holds.
pub fn count() -> usize {
    with(|m| store::count(m, "n:"))
}

pub fn edge_count() -> usize {
    with(|m| store::count(m, "e:"))
}

pub fn all_nodes() -> Vec<Node> {
    with(|m| store::scan(m, "n:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Node>(&v).ok())
        .collect()
}

/// The knowledge graph as one blob, for USER_DB's "knowledge graph backup
/// (compressed)" sync step. JSON of every node and edge, which is compact enough
/// for a graph of this size and readable if it ever has to be restored by hand.
pub fn backup_blob() -> Vec<u8> {
    let nodes = all_nodes();
    let edges: Vec<Edge> = with(|m| store::scan(m, "e:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Edge>(&v).ok())
        .collect();
    serde_json::to_vec(&serde_json::json!({
        "format": "tia-kg-backup/1",
        "at": crate::now(),
        "nodes": nodes,
        "edges": edges,
    }))
    .unwrap_or_default()
}

/// The node count, for the backup's metadata.
pub fn node_count() -> usize {
    count()
}

/// A one-line description of a node for an answer.
pub fn describe(id: &str) -> Option<String> {
    let node = get(id)?;
    let links = neighbours(id);
    let mut out = format!("{} ({})", node.label, node.kind);
    if !links.is_empty() {
        out.push(':');
        for link in links.iter().take(8) {
            out.push_str(&format!("\n• {link}"));
        }
    }
    Some(out)
}

fn rank_contains(node: &Node, q: &str) -> u8 {
    if node.id == q {
        100
    } else if node.label.to_lowercase() == q {
        95
    } else if node.id.starts_with(q) {
        80
    } else if node.label.to_lowercase().contains(q) {
        70
    } else if node.kind.contains(q) {
        40
    } else {
        0
    }
}

/// Free-text search over labels, ids and kinds. Returns best match first.
pub fn search(q: &str) -> Vec<Node> {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, Node)> = all_nodes()
        .into_iter()
        .filter_map(|n| {
            let score = rank_contains(&n, &q);
            if score > 0 {
                Some((score, n))
            } else {
                None
            }
        })
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.mentions.cmp(&a.1.mentions)));
    hits.into_iter().map(|(_, n)| n).collect()
}

// ---------------------------------------------------------------------------
// The KML subset: `QUERY Kind(subject, relation, object)`
// ---------------------------------------------------------------------------

/// Parse `QUERY Kind(subject, relation, object)` into its four parts.
pub fn parse_kml(kml: &str) -> Option<(String, String, String, String)> {
    let t = kml.trim().to_lowercase();
    let body = t.strip_prefix("query ").unwrap_or(&t).trim();
    let open = body.find('(')?;
    let close = body.rfind(')')?;
    let parts: Vec<String> = body[open + 1..close]
        .split(',')
        .map(|p| p.trim().trim_matches('"').to_string())
        .collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        body[..open].trim().to_string(),
        parts[0].clone(),
        parts[1].clone(),
        parts[2].clone(),
    ))
}

/// Run a KML-style query and return readable rows. An unparseable string is
/// treated as a free-text search, so `kg_query("dave")` still works.
pub fn query(kml: &str) -> Vec<String> {
    let Some((kind, subj, rel, obj)) = parse_kml(kml) else {
        return search(kml).into_iter().take(10).map(|n| n.label).collect();
    };
    let mut rows = Vec::new();

    // Node-shaped query: QUERY Person(*, *, *) / QUERY Person(dave, *, *)
    if rel == "*" && obj == "*" {
        let mut nodes: Vec<Node> = all_nodes()
            .into_iter()
            .filter(|n| kind == "*" || n.kind == kind)
            .filter(|n| subj == "*" || n.id.contains(subj.as_str()))
            .collect();
        nodes.sort_by(|a, b| b.mentions.cmp(&a.mentions));
        for n in nodes.into_iter().take(20) {
            rows.push(format!("{} [{}]", n.label, n.kind));
        }
        return rows;
    }

    // Proposition-shaped query: QUERY * (dave, *, *) etc.
    let mut all: Vec<Edge> = with(|m| store::scan(m, "e:"))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Edge>(&v).ok())
        .collect();
    all.sort_by_key(|e| e.at);
    for e in all {
        let ok = (subj == "*" || &e.from == &subj || slug(&e.from) == *subj)
            && (rel == "*" || &e.relation == &rel || e.relation.contains(rel.as_str()))
            && (obj == "*" || &e.to == &obj || slug(&e.to) == *obj || e.to.contains(obj.as_str()));
        if ok {
            let from = get(&e.from).map(|n| n.label).unwrap_or(e.from.clone());
            let to = get(&e.to).map(|n| n.label).unwrap_or(e.to.clone());
            rows.push(format!("{from} —{}→ {to}", e.relation));
        }
    }
    rows
}

// ---------------------------------------------------------------------------
// Fact writing and the knowledge intents
// ---------------------------------------------------------------------------

/// The core node everything a user says is anchored to.
pub fn ensure_user_node() -> String {
    upsert("person", "You").unwrap_or_else(|_| "you".to_string())
}

/// A single capitalised word is a person ("Dave"); anything longer is a thing
/// or an org ("Rescue Desk", "the warehouse"), which is the safe guess.
fn kind_hint(object: &str) -> &'static str {
    let words: Vec<&str> = object.split_whitespace().collect();
    let proper = words.iter().all(|w| {
        w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
    });
    if words.len() == 1 && proper {
        "person"
    } else {
        "thing"
    }
}

/// Write one "<subject> <relation> <object>" assertion into the graph and return
/// the sentence that proves it.
pub fn remember_fact(subject: &str, relation: &str, object: &str) -> Result<String, String> {
    let (s_id, o_id) = if subject.eq_ignore_ascii_case("user") || subject.eq_ignore_ascii_case("me") {
        (ensure_user_node(), upsert_with(kind_hint(object), object, BTreeMap::new())?)
    } else if object.eq_ignore_ascii_case("user") {
        (ensure_user_node(), upsert_with("person", subject, BTreeMap::new())?)
    } else {
        (
            upsert_with("thing", subject, BTreeMap::new())?,
            upsert_with(kind_hint(object), object, BTreeMap::new())?,
        )
    };
    link(&s_id, relation, &o_id)?;
    let s_label = get(&s_id).map(|n| n.label).unwrap_or(s_id);
    let o_label = get(&o_id).map(|n| n.label).unwrap_or(o_id);
    Ok(format!("{s_label} —{}→ {o_label}", relation.replace('_', " ")))
}

fn subject_from_query(text: &str) -> String {
    let t = text.trim().to_lowercase();
    for lead in ["who is ", "who's ", "what is ", "what's ", "tell me about ", "what do you know about "] {
        if let Some(rest) = t.strip_prefix(lead) {
            return rest
                .split(['?', '.', '!'])
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("the ")
                .to_string();
        }
    }
    t
}

/// Knowledge intents, handled here so `process_message` can prove it: assertions
/// are written to the graph, questions read from it before the Gospel is quoted.
pub fn handle(ctx: &RequestContext, route: &Route, text: &str) -> Draft {
    let _ = ctx;
    // A question is a read. Even if classify tagged it as an assertion, a
    // trailing '?' or a leading wh-word must not write a fact.
    let asking = super::orchestrator::is_question_text(text)
        || route.intent == super::orchestrator::Intent::KnowledgeQuery;
    if route.intent == super::orchestrator::Intent::KnowledgeAssert && !asking {
        let (subject, relation, object) = (
            route.params.subject.as_deref().unwrap_or("user"),
            route.params.relation.as_deref().unwrap_or("relates_to"),
            route.params.object.as_deref().unwrap_or_default(),
        );
        if object.is_empty() {
            return Draft {
                text: "I caught that as a fact but couldn't tell what to store. Say it as \"<thing> is <other thing>\" and I'll keep it. 💙".to_string(),
                source: "knowledge_graph:needs_object",
            };
        }
        return match remember_fact(subject, relation, object) {
            Ok(sentence) => Draft {
                text: format!("Kept: {sentence}. That's in the graph now — {} facts in all. 💙", count()),
                source: "knowledge_graph:written",
            },
            Err(e) => Draft {
                text: format!("I couldn't store that: {e}"),
                source: "knowledge_graph:write_failed",
            },
        };
    }

    let subject = subject_from_query(text);
    if subject.is_empty() {
        return Draft {
            text: "What should I look up? Name the person, project or thing. 💙".to_string(),
            source: "knowledge_graph:needs_subject",
        };
    }
    let hits = search(&subject);
    if let Some(node) = hits.first() {
        let body = describe(&node.id).unwrap_or_else(|| node.label.clone());
        return Draft {
            text: format!("{body}\n\nThat's from what you've told me — I don't invent the rest. 💙"),
            source: "knowledge_graph:answered",
        };
    }

    // Nothing in the graph: check the digest before admitting we don't know.
    let digest = super::memories::digest(&ctx.caller);
    if let Some(line) = digest
        .iter()
        .rev()
        .find(|l| l.to_lowercase().contains(&subject))
    {
        return Draft {
            text: format!(
                "I don't have a record of {subject} in the graph, but here's what I kept from our last exchange:\n\n{line}\n\nTell me the fact and I'll store it properly. 💙"
            ),
            source: "knowledge_graph:digest_fallback",
        };
    }

    Draft {
        text: format!(
            "I don't have anything on {subject} yet. Tell me the fact — \"{subject} is …\" — and I'll keep it. 💙"
        ),
        source: "knowledge_graph:miss",
    }
}

/// One-time move of the scaffold's STATE-stored `kg:*` keys into this module's
/// map, so nothing written by the earlier build is lost.
pub fn migrate() {
    if crate::state_get("migrated:kg").is_some() {
        return;
    }
    let mut moved = 0u64;
    for (key, value) in crate::state_scan("kg:") {
        if let Some(rest) = key.strip_prefix("kg:n:") {
            if let Ok(node) = serde_json::from_str::<Node>(&value) {
                let _ = save_node(&node);
                moved += 1;
            } else if let Ok(old) = serde_json::from_str::<serde_json::Value>(&value) {
                let label = old.get("label").and_then(|v| v.as_str()).unwrap_or(rest);
                let kind = old.get("kind").and_then(|v| v.as_str()).unwrap_or("fact");
                let _ = upsert(kind, label);
                moved += 1;
            }
        } else if let Some(rest) = key.strip_prefix("kg:e:") {
            // Old shape: { id: "<from>|<rel>|<to>", relation }. New shape adds
            // the ends explicitly, so accept both.
            let (from, relation, to) = if let Ok(edge) = serde_json::from_str::<Edge>(&value) {
                (edge.from, edge.relation, edge.to)
            } else {
                let parts: Vec<&str> = rest.split('|').collect();
                if parts.len() != 3 {
                    continue;
                }
                (parts[0].to_string(), parts[1].to_string(), parts[2].to_string())
            };
            let _ = link(&from, &relation, &to);
            moved += 1;
        }
    }
    crate::state_put("migrated:kg", &moved.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_stable_and_readable() {
        assert_eq!(slug("Brent Waters"), "brent-waters");
        assert_eq!(slug("  Rescue  Desk!! "), "rescue-desk");
        assert_eq!(slug("QA"), "qa");
    }

    #[test]
    fn kml_parses_node_and_proposition_queries() {
        assert_eq!(
            parse_kml("QUERY Person(*, *, *)"),
            Some(("person".into(), "*".into(), "*".into(), "*".into()))
        );
        assert_eq!(
            parse_kml("query * (dave, works_at, *)"),
            Some(("*".into(), "dave".into(), "works_at".into(), "*".into()))
        );
        assert_eq!(parse_kml("dave"), None);
    }

    #[test]
    fn kind_hint_prefers_people_for_proper_nouns() {
        assert_eq!(kind_hint("Dave"), "person");
        assert_eq!(kind_hint("Rescue Desk"), "thing");
        assert_eq!(kind_hint("dave"), "thing");
    }

    #[test]
    fn subject_extraction() {
        assert_eq!(subject_from_query("Who is Dave?"), "dave");
        assert_eq!(subject_from_query("what is rescue desk"), "rescue desk");
        assert_eq!(
            subject_from_query("what is my favourite colour?"),
            "my favourite colour"
        );
        assert_eq!(
            subject_from_query("what's my favourite colour"),
            "my favourite colour"
        );
    }

    fn colour_turn(ask: &str) -> (super::super::orchestrator::Route, Draft) {
        let route = super::super::orchestrator::classify(ask);
        let ctx = super::super::manager::RequestContext::default();
        let draft = handle(&ctx, &route, ask);
        (route, draft)
    }

    #[test]
    fn favourite_colour_questions_recall_without_writing() {
        // #48: after the fact is stored, both question shapes answer from the
        // graph (or say they do not know) and never write a new fact. A
        // matching scripture quote must not replace the graph answer.
        let stored = colour_turn("remember that my favourite colour is blue");
        assert_eq!(stored.0.intent, super::super::orchestrator::Intent::KnowledgeAssert);
        assert_eq!(stored.1.source, "knowledge_graph:written", "{}", stored.1.text);
        assert!(stored.1.text.to_lowercase().contains("blue"), "{}", stored.1.text);

        super::super::gospel::save_anchor(&super::super::gospel::Anchor {
            id: 9848,
            tier: "NR2".into(),
            title: "chlorophyll produces the green colour of most…".into(),
            pattern: "What produces the green colour of most plant leaves?".into(),
            correction: "chlorophyll produces the green colour of most plant leaves.".into(),
            result: String::new(),
            example: String::new(),
            status: "scripture".into(),
            author: candid::Principal::anonymous(),
            created_at: 0,
            promoted_at: None,
            validated_by: None,
        })
        .expect("plant chlorophyll");
        // An exact-pattern teaching about the same ask: scripture may fill a
        // miss, but it must not replace a graph answer.
        super::super::gospel::save_anchor(&super::super::gospel::Anchor {
            id: 9849,
            tier: "NR2".into(),
            title: "favourite colour is not a scripture quiz".into(),
            pattern: "what's my favourite colour".into(),
            correction: "this planted teaching must not replace a stored colour.".into(),
            result: String::new(),
            example: String::new(),
            status: "scripture".into(),
            author: candid::Principal::anonymous(),
            created_at: 0,
            promoted_at: None,
            validated_by: None,
        })
        .expect("plant colour teaching");

        let before = count();
        for ask in ["what is my favourite colour?", "what's my favourite colour"] {
            let (route, draft) = colour_turn(ask);
            assert_ne!(
                route.intent,
                super::super::orchestrator::Intent::KnowledgeAssert,
                "{ask} classified as a fact write"
            );
            assert_ne!(
                draft.source, "knowledge_graph:written",
                "{ask} wrote a fact: {}",
                draft.text
            );
            let replied = super::super::gospel::apply_scripture(ask, draft);
            assert_ne!(
                replied.source, "knowledge_graph:written",
                "{ask} wrote a fact after scripture: {}",
                replied.text
            );
            assert!(
                replied.text.to_lowercase().contains("blue"),
                "{ask} did not answer blue from the graph: {}",
                replied.text
            );
            assert!(
                !replied.text.to_lowercase().contains("chlorophyll"),
                "{ask} was replaced by chlorophyll: {}",
                replied.text
            );
            assert_ne!(
                replied.source, "gospel:scripture_applied",
                "{ask} lost the graph answer to scripture: {}",
                replied.text
            );
            assert_eq!(count(), before, "{ask} changed the fact count");
        }

        // A question ending in '?' never writes, even if the route was tagged
        // as an assertion.
        let ctx = super::super::manager::RequestContext::default();
        let fake = super::super::orchestrator::classify("my company is zotiak");
        for ask in [
            "what is my favourite colour?",
            "what's my favourite colour?",
            "is the sky blue?",
        ] {
            let refused = handle(&ctx, &fake, ask);
            assert_ne!(
                refused.source, "knowledge_graph:written",
                "{ask} wrote: {}",
                refused.text
            );
        }
        assert_eq!(count(), before);
    }

    #[test]
    fn favourite_colour_questions_do_not_write_when_nothing_is_stored() {
        // Unique labels so this does not depend on the recall test's graph.
        let before = count();
        for ask in [
            "what is my unstored hue 48?",
            "what's my unstored hue 48",
        ] {
            let (route, draft) = colour_turn(ask);
            assert_ne!(
                route.intent,
                super::super::orchestrator::Intent::KnowledgeAssert,
                "{ask}"
            );
            assert_ne!(draft.source, "knowledge_graph:written", "{}", draft.text);
            assert!(
                draft.source == "knowledge_graph:miss"
                    || draft.source == "knowledge_graph:answered"
                    || draft.source == "knowledge_graph:digest_fallback",
                "{ask} source {}",
                draft.source
            );
            let replied = super::super::gospel::apply_scripture(ask, draft);
            assert_ne!(replied.source, "knowledge_graph:written", "{}", replied.text);
            assert!(
                !replied.text.to_lowercase().contains("chlorophyll"),
                "{}",
                replied.text
            );
        }
        assert_eq!(count(), before);
    }
}
