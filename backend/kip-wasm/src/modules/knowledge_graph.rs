//! Module 7 — `knowledge_graph.rs`: nodes and edges.
//!
//! People, projects, events and how they relate — the layer that lets Tia answer
//! "who is Dave", "what is Rescue Desk", "what did we decide about billing"
//! without re-reading a transcript. Backed by the same stable STATE map the
//! Gospel uses, so it survives upgrades; the design's 10 MB–500 GB offset is
//! where it moves when it outgrows that.
//!
//! Status: wired — `kg_upsert` / `kg_query` on the canister call into this.
//!
//! Design entry points: `kg_query`, `kg_upsert` (§12 "Entry points").

use candid::CandidType;
use serde::{Deserialize as SerdeDeserialize, Serialize};

const NODE_PREFIX: &str = "kg:n:";
const EDGE_PREFIX: &str = "kg:e:";

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct Node {
    pub id: String,
    /// person | project | event | fact | place — free text, not an enum, so a
    /// new kind never needs a canister upgrade.
    pub kind: String,
    pub label: String,
    pub at: u64,
}

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct Edge {
    /// `<from>|<relation>|<to>` — stable, and re-upserting the same edge is a no-op.
    pub id: String,
    pub relation: String,
}

fn node_key(id: &str) -> String {
    format!("{NODE_PREFIX}{id}")
}

fn edge_key(from: &str, relation: &str, to: &str) -> String {
    format!("{EDGE_PREFIX}{from}|{relation}|{to}")
}

/// Store or refresh a fact. Returns its id, which is the lowercased label so the
/// same person mentioned twice lands on one node.
pub fn upsert(kind: &str, label: &str) -> Result<String, String> {
    let label = label.trim();
    if label.is_empty() {
        return Err("A knowledge node needs a label".to_string());
    }
    let id = label.to_lowercase().replace(' ', "-");
    let node = Node {
        id: id.clone(),
        kind: kind.trim().to_lowercase(),
        label: label.to_string(),
        at: crate::get_current_time(),
    };
    let json = serde_json::to_string(&node).map_err(|e| format!("Encode error: {e}"))?;
    crate::state_put(&node_key(&id), &json);
    Ok(id)
}

pub fn get(id: &str) -> Option<Node> {
    crate::state_get(&node_key(id)).and_then(|j| serde_json::from_str(&j).ok())
}

/// Link two facts. Both ends must exist, so the graph cannot fill with dangling
/// edges from a typo'd id.
pub fn link(from: &str, relation: &str, to: &str) -> Result<String, String> {
    if get(from).is_none() {
        return Err(format!("Unknown node: {from}"));
    }
    if get(to).is_none() {
        return Err(format!("Unknown node: {to}"));
    }
    let relation = relation.trim().to_lowercase().replace(' ', "_");
    let id = format!("{from}|{relation}|{to}");
    let edge = Edge {
        id: id.clone(),
        relation: relation.clone(),
    };
    let json = serde_json::to_string(&edge).map_err(|e| format!("Encode error: {e}"))?;
    crate::state_put(&edge_key(from, &relation, to), &json);
    Ok(id)
}

/// Everything directly connected to a node, as `relation → label`.
pub fn neighbours(id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (key, value) in crate::state_scan(EDGE_PREFIX) {
        let _ = key;
        if let Ok(edge) = serde_json::from_str::<Edge>(&value) {
            let parts: Vec<&str> = edge.id.split('|').collect();
            if parts.len() != 3 {
                continue;
            }
            let (from, relation, to) = (parts[0], parts[1], parts[2]);
            if from == id {
                if let Some(node) = get(to) {
                    out.push(format!("{relation} → {}", node.label));
                }
            } else if to == id {
                if let Some(node) = get(from) {
                    out.push(format!("← {relation} from {}", node.label));
                }
            }
        }
    }
    out
}

/// How many facts Tia holds — used by the context header and `get_stats`.
pub fn count() -> usize {
    crate::state_scan(NODE_PREFIX).len()
}

/// A one-line description of a node for an answer.
pub fn describe(id: &str) -> Option<String> {
    let node = get(id)?;
    let links = neighbours(id);
    let mut out = format!("{} ({})", node.label, node.kind);
    if !links.is_empty() {
        out.push_str(&format!("\n{}", links.join("\n")));
    }
    Some(out)
}
