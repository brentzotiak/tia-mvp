//! Module 2 — `orchestrator.rs`: intent classification and the 95/5 route.
//!
//! The design (`docs/GOSPEL_INTELLIGENCE.md` §6 "Your Hybrid Architecture",
//! §7.1 "Basic Pattern Matcher") is a two-path system: a pattern matcher answers
//! what it can, and only what it cannot place is offered to a model. This module
//! classifies the turn. `route_stats` records who actually answered — the rule
//! layer or an anchor, versus a model call that spent — not this classifier's
//! flag.
//!
//! Three tiers, named exactly as the design names them:
//! - `Tier::Gospel` — a rule layer match: intent, cues and parameters, no model.
//! - `Tier::Browser` — a workstation/browser command: still no model, but the
//!   work happens in a UI surface (`workstations.rs`).
//! - `Tier::Llm` — nothing matched with enough confidence. The model path is
//!   *flagged* here and answered by the rule layer's honest fallback until the
//!   `chj4z` gateway is wired (`gospel.rs`, `MODEL_SEAM`).
//!
//! Recovered: the `classify` → `Intent` shape and the "pattern match first,
//! default to the model" order are from
//! `docs/recovered/2025-claude-export/rust/orchestrator/` (`Orchestrator::classify`
//! and the CS-OS pattern-first sketch). Those fragments route a customer-service
//! bot's tiers, so the *cue tables* are rebuilt here from Tia's own rule layer
//! (`docs/GOSPEL_INTELLIGENCE.md`, the live `answer_from_gospel` cues) and from
//! `docs/NL_PATTERN_LIBRARY.md`; the KBOT/CS-OS business tiers are deliberately
//! not imported (KBOT is a separate project, per ARCHITECTURE_FINAL §12.3).

use candid::{CandidType, Deserialize};

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Intent {
    Empty,
    Greeting,
    Farewell,
    Gratitude,
    Celebration,
    Identity,
    Help,
    Stats,
    Gospel,
    Scripture,
    AnchorFormat,
    Promotion,
    Correction,
    KnowledgeAssert,
    KnowledgeQuery,
    Reminder,
    Calendar,
    Workstation,
    Skill,
    /// Open-ended: nothing matched, so this is the one the model takes.
    Open,
}

impl Intent {
    pub fn label(&self) -> String {
        match self {
            Intent::Empty => "empty",
            Intent::Greeting => "greeting",
            Intent::Farewell => "farewell",
            Intent::Gratitude => "gratitude",
            Intent::Celebration => "celebration",
            Intent::Identity => "identity",
            Intent::Help => "help",
            Intent::Stats => "stats",
            Intent::Gospel => "gospel",
            Intent::Scripture => "scripture",
            Intent::AnchorFormat => "anchor_format",
            Intent::Promotion => "promotion",
            Intent::Correction => "correction",
            Intent::KnowledgeAssert => "knowledge_assert",
            Intent::KnowledgeQuery => "knowledge",
            Intent::Reminder => "reminder",
            Intent::Calendar => "calendar",
            Intent::Workstation => "workstation",
            Intent::Skill => "skill",
            Intent::Open => "open",
        }
        .to_string()
    }

    /// Which module does the work for this intent. `process()` dispatches on
    /// this, so every intent is owned by a module instead of one catch-all.
    pub fn handler(&self) -> Handler {
        match self {
            Intent::Promotion | Intent::Correction | Intent::Scripture | Intent::AnchorFormat => {
                Handler::Scripture
            }
            Intent::Reminder | Intent::Calendar => Handler::Events,
            Intent::Workstation => Handler::Workstation,
            Intent::KnowledgeAssert | Intent::KnowledgeQuery => Handler::Knowledge,
            Intent::Skill => Handler::Skills,
            _ => Handler::Voice,
        }
    }
}

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Handler {
    /// gospel.rs: voice, frozen rules, scripture and promotion.
    Scripture,
    /// events.rs
    Events,
    /// workstations.rs
    Workstation,
    /// knowledge_graph.rs
    Knowledge,
    /// skills.rs
    Skills,
    /// gospel.rs small talk and the model fallback.
    Voice,
}

impl Handler {
    pub fn label(&self) -> String {
        match self {
            Handler::Scripture => "gospel",
            Handler::Events => "events",
            Handler::Workstation => "workstations",
            Handler::Knowledge => "knowledge_graph",
            Handler::Skills => "skills",
            Handler::Voice => "gospel",
        }
        .to_string()
    }
}

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Strategy {
    /// Deterministic path: pattern matched, no model call.
    RuleLayer,
    /// The model path — not wired yet, so it falls back to the rule layer.
    Model,
}

impl Strategy {
    pub fn label(&self) -> String {
        match self {
            Strategy::RuleLayer => "rule_layer",
            Strategy::Model => "model",
        }
        .to_string()
    }
}

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Tier {
    Gospel,
    Browser,
    Llm,
}

impl Tier {
    pub fn label(&self) -> String {
        match self {
            Tier::Gospel => "gospel",
            Tier::Browser => "browser",
            Tier::Llm => "llm",
        }
        .to_string()
    }
}

/// Parameters pulled out of the message so the owning module does not re-parse
/// the sentence. This is the recovered `extract_parameters(message) -> Vec<Param>`
/// step from the module map, as typed fields.
#[derive(CandidType, Deserialize, Clone, Debug, Default)]
pub struct Params {
    /// Workstation id or phrase ("vst rack", "browser").
    pub workstation: Option<String>,
    /// The time phrase as the user said it ("tomorrow at 9", "in 30 minutes").
    pub time_text: Option<String>,
    /// "<subject> <relation> <object>" for a knowledge assertion.
    pub subject: Option<String>,
    pub relation: Option<String>,
    pub object: Option<String>,
    pub skill: Option<String>,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Route {
    pub intent: Intent,
    pub strategy: Strategy,
    pub tier: Tier,
    pub handler: Handler,
    /// 0-100; rule matches report their cue strength, open requests report 0.
    pub confidence: u8,
    pub matched: Option<String>,
    pub params: Params,
}

impl Route {
    pub fn label(&self) -> String {
        format!(
            "{}/{}/{}@{}",
            self.intent.label(),
            self.strategy.label(),
            self.tier.label(),
            self.confidence
        )
    }
}

/// Confidence at or above this stays on the rule path. Below it the message is
/// genuinely open-ended and is flagged for the model (design: the 5%).
pub const RULE_THRESHOLD: u8 = 55;

fn norm(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .replace(['’', '‘'], "'")
        .replace(['“', '”'], "\"")
}

fn starts_with_any(t: &str, cues: &[&str]) -> Option<String> {
    cues.iter()
        .find(|c| t.starts_with(**c))
        .map(|c| (*c).to_string())
}

/// Same, but the cue has to end at a word: "what are you" must not swallow
/// "what are your rules", which is a question about the Gospel.
fn starts_with_word(t: &str, cues: &[&str]) -> Option<String> {
    cues.iter()
        .find(|c| {
            t.starts_with(**c)
                && t[c.len()..]
                    .chars()
                    .next()
                    .map_or(true, |ch| !ch.is_alphanumeric())
        })
        .map(|c| (*c).to_string())
}

fn any(t: &str, cues: &[&str]) -> Option<String> {
    cues.iter().find(|c| t.contains(**c)).map(|c| (*c).to_string())
}

/// Tokens of a message or cue: split on whitespace, strip surrounding
/// punctuation so "hi!" is the word "hi" and "what's" keeps its apostrophe.
fn cue_tokens(t: &str) -> Vec<&str> {
    t.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !(c.is_alphanumeric() || c == '\'')))
        .filter(|w| !w.is_empty())
        .collect()
}

/// Small-talk cues sit in messages of a few words, so a substring hit is
/// enough to misfire: "hi" inside "this", "ty" inside "pretty". A single-word
/// cue has to be a whole token; a multi-word cue has to be that sequence of
/// tokens. Trailing spaces on a cue ("yo ") are ignored — the token is the word.
fn any_cue(t: &str, cues: &[&str]) -> Option<String> {
    let tokens = cue_tokens(t);
    cues.iter().find_map(|c| {
        let cue = c.trim();
        let parts = cue_tokens(cue);
        if parts.is_empty() {
            return None;
        }
        let hit = if parts.len() == 1 {
            tokens.iter().any(|tok| *tok == parts[0])
        } else {
            tokens.windows(parts.len()).any(|w| w == parts.as_slice())
        };
        hit.then(|| cue.to_string())
    })
}

fn words(t: &str) -> usize {
    t.split_whitespace().count()
}

fn route(intent: Intent, confidence: u8, matched: Option<String>) -> Route {
    let handler = intent.handler();
    let tier = match handler {
        Handler::Workstation => Tier::Browser,
        _ => Tier::Gospel,
    };
    Route {
        intent,
        strategy: Strategy::RuleLayer,
        tier,
        handler,
        confidence,
        matched,
        params: Params::default(),
    }
}

/// Classify one message. Pure: no canister calls, so it is unit-tested directly.
pub fn classify(raw: &str) -> Route {
    let text = raw.trim();
    let t = norm(text);
    if text.is_empty() {
        return route(Intent::Empty, 100, None);
    }
    let wc = words(&t);

    // --- explicit commands first: they are unambiguous even when the words
    // inside them look like a correction ("remind me to never skip standup"). ---

    if let Some(cue) = starts_with_any(&t, &["promote #", "promote "]) {
        return route(Intent::Promotion, 98, Some(cue));
    }

    if super::gospel::parse_anchor(text).is_some() {
        return route(Intent::Correction, 97, Some("anchor-document".to_string()));
    }

    if let Some(cue) = starts_with_any(&t, &["show scripture", "list anchors", "show anchors"]) {
        return route(Intent::Scripture, 97, Some(cue));
    }
    if let Some(cue) = any(
        &t,
        &["what have you learned", "your anchors", "my scripture", "scripture file"],
    ) {
        return route(Intent::Scripture, 90, Some(cue));
    }

    if let Some(cue) = starts_with_any(&t, &["remind me", "reminder:", "set a reminder", "set reminder"]) {
        let mut r = route(Intent::Reminder, 96, Some(cue));
        r.params.time_text = find_time_phrase(&t);
        return r;
    }
    if let Some(cue) = any(&t, &["reminder", "remind me"]) {
        let mut r = route(Intent::Reminder, 78, Some(cue));
        r.params.time_text = find_time_phrase(&t);
        return r;
    }

    if let Some(cue) = starts_with_any(&t, &["schedule a", "schedule an", "add event", "new event", "put it on my calendar"]) {
        let mut r = route(Intent::Calendar, 94, Some(cue));
        r.params.time_text = find_time_phrase(&t);
        return r;
    }

    // A rack command is a workstation intent even without an "open" verb: "add
    // reverb 40%" changes the Music Studio's chain, and this is the only pure
    // place that decides so.
    if super::workstations::command_from_text(&t).is_some() {
        let mut r = route(Intent::Workstation, 93, Some("vst-command".to_string()));
        r.params.workstation = Some("music_studio".to_string());
        return r;
    }

    // A beat sentence is a Music Studio intent — "make me a saturated filthy
    // bassline with some dope drum and bass beats" is the studio's, not small
    // talk. A bare follow-up ("slower") is handled once a surface is open.
    if let Some(patch) = super::beat::parse(&t) {
        if !patch.bare {
            let mut r = route(Intent::Workstation, 90, Some("beat-patch".to_string()));
            r.params.workstation = Some("music_studio".to_string());
            return r;
        }
    }

    if let Some((cue, ws)) = workstation_command(&t) {
        let mut r = route(Intent::Workstation, 92, Some(cue));
        r.params.workstation = Some(ws);
        return r;
    }

    if let Some(cue) = starts_with_any(&t, &["enable skill", "disable skill", "load skill", "turn on skill"]) {
        let mut r = route(Intent::Skill, 96, Some(cue));
        r.params.skill = extract_skill(&t);
        return r;
    }
    if let Some(cue) = any(&t, &["what skills", "which skills", "skills enabled", "my skills"]) {
        return route(Intent::Skill, 84, Some(cue));
    }

    // An assertion about the user's world is a knowledge-graph write.
    if let Some((subject, relation, object)) = fact_shape(text) {
        let mut r = route(Intent::KnowledgeAssert, 88, Some("fact-shape".to_string()));
        r.params.subject = Some(subject);
        r.params.relation = Some(relation);
        r.params.object = Some(object);
        return r;
    }

    // A correction before a question: it becomes scripture (fast-path write).
    if looks_like_correction(&t) {
        return route(Intent::Correction, 82, Some("correction-cue".to_string()));
    }

    if let Some(cue) = starts_with_any(&t, &["anchor format", "anchor shape", "how do anchors", "how do you anchor", "what is an anchor"]) {
        return route(Intent::AnchorFormat, 92, Some(cue));
    }
    // The format question usually arrives mid-sentence, and "scripture" / "anchor"
    // would otherwise be quoted out of a gospel. Writing scripture is this path.
    let scripture_word = t.contains("scriptur") || t.contains("scritur") || t.contains("achor") || t.contains("anchor");
    let scripture_ask = t.contains("format") || t.contains("shape") || t.contains("write") || t.contains("anchor her");
    if scripture_word && scripture_ask {
        return route(Intent::AnchorFormat, 93, Some("scripture-format".to_string()));
    }
    // One list, in gospel::about_me, so "how you function" cannot miss here
    // and still miss in the answer.
    if super::gospel::about_me(&t) {
        return route(Intent::Identity, 94, Some("about-me".to_string()));
    }
    if let Some(cue) = starts_with_word(&t, &["who are you", "what are you", "your name", "are you tia"]) {

        return route(Intent::Identity, 96, Some(cue));
    }
    if let Some(cue) = starts_with_any(&t, &["help", "what can you do", "how do you work"]) {
        return route(Intent::Help, 90, Some(cue));
    }
    if let Some(cue) = any(&t, &["stats", "status report", "how many anchors", "how many users", "how many facts"]) {
        return route(Intent::Stats, 88, Some(cue));
    }

    if let Some(cue) = starts_with_any(
        &t,
        &["who is ", "who's ", "what is ", "what's ", "what did we", "remember when", "when did we"],
    ) {
        return route(Intent::KnowledgeQuery, 80, Some(cue));
    }

    // "read the Gospel", "read it and learn from it" — a request about the Gospel
    // itself, so it is answered by it rather than by the model-pending line.
    if super::gospel::is_read_request(&t) {
        return route(Intent::Gospel, 78, Some("gospel-read".to_string()));
    }
    if let Some(cue) = any(&t, &["gospel", "principle", "rule", "scripture", "anchor", "your values"]) {
        return route(Intent::Gospel, 72, Some(cue));
    }

    if wc <= 5 {
        if let Some(cue) = any_cue(&t, &["thank", "thanks", "appreciate it", "ty"]) {
            return route(Intent::Gratitude, 90, Some(cue));
        }
        if let Some(cue) = any_cue(&t, &["bye", "goodnight", "good night", "see you", "later"]) {
            return route(Intent::Farewell, 88, Some(cue));
        }
        if let Some(cue) = any_cue(&t, &["we shipped", "shipped it", "it's done", "finished it", "got approval", "we won"]) {
            return route(Intent::Celebration, 86, Some(cue));
        }
        if let Some(cue) = any_cue(
            &t,
            &["hello", "hi", "hey", "morning", "evening", "yooo", "yo", "what's up", "whats up"],
        ) {
            return route(Intent::Greeting, 92, Some(cue));
        }
    }

    // Nothing matched with confidence: flag the model path (design's 5%).
    Route {
        intent: Intent::Open,
        strategy: Strategy::Model,
        tier: Tier::Llm,
        handler: Handler::Voice,
        confidence: 0,
        matched: None,
        params: Params::default(),
    }
}

/// `looks_like_correction` — the live rule layer's test, kept the same so
/// routing and answering cannot disagree about what a correction is.
pub fn looks_like_correction(t: &str) -> bool {
    if t.trim_end().ends_with('?') {
        return false;
    }
    // A direct correction of the last answer. These are unambiguous enough that
    // a shorter sentence still counts: "no, the right answer is …".
    let strong = [
        "that's wrong",
        "that was wrong",
        "the right answer",
        "the correct answer",
        "you should have said",
        "you should say",
        "instead say",
        "anchor this",
        "correction:",
    ];
    if strong.iter().any(|c| t.contains(c)) && words(t) > 4 {
        return true;
    }
    let cues = [
        "no,", "no -", "don't ", "do not ", "instead", "next time", "you should have",
        "not like that", "keep it", "be more", "be less", "always ",
        "never ", "from now on", "remember", "stop ",
    ];
    cues.iter().any(|c| t.contains(c)) && words(t) > 6
}

/// The time phrase inside a message, as the user said it. `events::parse_when`
/// turns it into a timestamp — the phrase is kept for the trace and for asking
/// again ("you said *tomorrow at 9* — did you mean 9 AM?").
pub fn find_time_phrase(t: &str) -> Option<String> {
    let cues = [
        "tomorrow", "tonight", "today", "this morning", "this afternoon", "this evening",
        "next week", "next monday", "next tuesday", "next wednesday", "next thursday",
        "next friday", "next saturday", "next sunday", "monday", "tuesday", "wednesday",
        "thursday", "friday", "saturday", "sunday", "noon", "midnight",
    ];
    let mut hit: Option<(usize, &str)> = None;
    for c in cues {
        if let Some(i) = t.find(c) {
            if hit.map_or(true, |(best, _)| i < best) {
                hit = Some((i, c));
            }
        }
    }
    // "in 30 minutes" / "in two hours" carry their own phrase.
    if let Some(i) = t.find(" in ") {
        if t[i + 4..].starts_with(|c: char| c.is_ascii_digit()) || t[i + 4..].starts_with("an hour") {
            let tail: String = t[i + 1..].chars().take(24).collect();
            return Some(tail);
        }
    }
    hit.map(|(i, cue)| {
        let tail: String = t[i..].chars().take(40).collect();
        tail.split(['.', ',', '!', '?', ';']).next().unwrap_or(cue).trim().to_string()
    })
}

/// A "open X" / "launch X" command and the workstation it names.
fn workstation_command(t: &str) -> Option<(String, String)> {
    let verbs = [
        "open ", "launch ", "go to ", "take me to ", "start ", "switch to ", "show me ", "pull up ", "bring up ",
    ];
    for verb in verbs {
        let Some(i) = t.find(verb) else {
            continue;
        };
        let rest = t[i + verb.len()..].trim();
        if rest.is_empty() {
            continue;
        }
        if let Some(ws) = super::workstations::cues_for(rest) {
            let cue = format!("{verb}{}", rest.chars().take(30).collect::<String>());
            return Some((cue, ws));
        }
    }
    None
}

fn extract_skill(t: &str) -> Option<String> {
    let rest = t
        .split_once("skill")
        .map(|(before, _)| before)
        .unwrap_or(t)
        .split_whitespace()
        .last()?
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string();
    if rest.is_empty() {
        None
    } else {
        Some(rest)
    }
}

/// Byte index of `needle` in `hay`, ignoring ASCII case.
fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    let h = hay.to_lowercase();
    let n = needle.to_lowercase();
    if h.len() == hay.len() {
        h.find(&n)
    } else {
        // Non-ASCII lowercasing changed the byte length; fall back to the
        // lowercased copy (the label's case is then lost, not the fact).
        h.find(&n)
    }
}

fn strip_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if text.len() >= prefix.len() && text[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&text[prefix.len()..])
    } else {
        None
    }
}

fn cut_at<'a>(s: &'a str, stops: &[char]) -> &'a str {
    let end = s.find(|c| stops.contains(&c)).unwrap_or(s.len());
    s[..end].trim()
}

/// The three assertion shapes the knowledge graph can absorb without guessing.
/// Matched case-insensitively but sliced from the original text, so "my brother
/// is Dave" keeps the capital and Dave becomes a person, not a thing.
///
/// Rebuilt from spec: the recovered KG fragments carry node/proposition *types*
/// only (2 blocks), so the extraction patterns come from the KG entry-point spec
/// in the launch-readiness transcript.
fn first_word(text: &str) -> String {
    text.trim()
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| !(c.is_alphanumeric() || c == '\''))
        .to_lowercase()
}

fn is_question_word(word: &str) -> bool {
    matches!(
        word,
        "what"
            | "what's"
            | "whats"
            | "who"
            | "who's"
            | "whos"
            | "where"
            | "where's"
            | "wheres"
            | "when"
            | "when's"
            | "whens"
            | "why"
            | "how"
            | "how's"
            | "hows"
            | "which"
    )
}

/// A question is a read, never a fact write. Trailing '?' and a leading
/// wh-word both count, including the contracted "what's".
pub fn is_question_text(text: &str) -> bool {
    let t = text.trim();
    t.ends_with('?') || is_question_word(&first_word(t))
}

pub fn fact_shape(text: &str) -> Option<(String, String, String)> {
    if is_question_text(text) {
        return None;
    }
    let stops = ['.', ',', '!', '?'];

    // "call me Bren"
    if let Some(rest) = strip_ci(text, "call me ") {
        let name = cut_at(rest, &stops);
        if !name.is_empty() {
            return Some(("user".to_string(), "called".to_string(), name.to_string()));
        }
    }

    // "remember that Dave is my brother"
    if let Some(rest) = strip_ci(text, "remember that ") {
        if let Some(i) = find_ci(rest, " is ") {
            let (a, b) = (&rest[..i], &rest[i + 4..]);
            let obj = cut_at(b, &stops);
            if !a.trim().is_empty() && !obj.is_empty() {
                return Some((
                    a.trim().to_lowercase(),
                    "is".to_string(),
                    obj.to_string(),
                ));
            }
        }
    }

    // "my brother is Dave" / "my company is Zotiak"
    if let Some(rest) = strip_ci(text, "my ") {
        if let Some(i) = find_ci(rest, " is ") {
            let rel = rest[..i].trim();
            let obj = cut_at(&rest[i + 4..], &stops);
            if !rel.is_empty() && !obj.is_empty() && words(rel) <= 3 {
                return Some(("user".to_string(), rel.to_lowercase(), obj.to_string()));
            }
        }
    }

    // "Dave is my brother"
    if let Some(i) = find_ci(text, " is my ") {
        let subj = text[..i].trim();
        let obj = cut_at(&text[i + 7..], &stops);
        if !subj.is_empty()
            && !obj.is_empty()
            && words(subj) <= 3
            && !is_question_word(&subj.to_lowercase())
        {
            return Some((subj.to_lowercase(), obj.to_lowercase(), "user".to_string()));
        }
    }

    // Fixed relations.
    for (cue, rel) in [
        ("i work at ", "works_at"),
        ("i'm building ", "building"),
        ("im building ", "building"),
        ("my company is ", "company"),
    ] {
        if let Some(rest) = strip_ci(text, cue) {
            let obj = cut_at(rest, &stops);
            if !obj.is_empty() {
                return Some(("user".to_string(), rel.to_string(), obj.to_string()));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// The route record: who answered, plus how often each intent was classified.
// Stored in STATE (MemoryId 2) so it survives upgrades.
// `stats:route:rule` counts turns the rule layer or an anchor answered.
// `stats:route:model` counts turns where a model call actually spent.
// Query shape stays `(rule, model, rule_share_percent)`.
// ---------------------------------------------------------------------------

fn bump(key: &str) {
    let n = crate::state_get(key)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
        + 1;
    crate::state_put(key, &n.to_string());
}

/// Intent counts stay on the classifier. The rule/model counters are written
/// later by `record_answered`, once the reply is known.
pub fn record(route: &Route) {
    let ikey = format!("stats:intent:{}", route.intent.label());
    bump(&ikey);
}

/// Record who answered this turn. `brain_spent` is true only when the model
/// returned an answer (`brain:outcall` or `brain:ty`). A classify flag of
/// Model, a skipped brain, or a failed call counts as the rule path.
pub fn record_answered(brain_spent: bool) {
    let key = if brain_spent {
        "stats:route:model"
    } else {
        "stats:route:rule"
    };
    bump(key);
}

/// (rule_layer, model, rule_share_percent)
/// `rule_layer` is turns answered without a spent model call.
pub fn stats() -> (u64, u64, u64) {
    let rule = crate::state_get("stats:route:rule")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let model = crate::state_get("stats:route:model")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let total = rule + model;
    let share = if total == 0 { 0 } else { (rule * 100) / total };
    (rule, model, share)
}

pub fn intent_counts() -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = crate::state_scan("stats:intent:")
        .into_iter()
        .filter_map(|(k, v)| {
            Some((
                k.trim_start_matches("stats:intent:").to_string(),
                v.parse().ok()?,
            ))
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn intent(s: &str) -> Intent {
        classify(s).intent
    }

    #[test]
    fn reading_and_rules_are_gospel_turns_not_small_talk() {
        // "what are your rules" was answered as "who are you" because the cue
        // "what are you" matched inside it, and the Gospel never got a look.
        assert_eq!(intent("what are your rules"), Intent::Gospel);
        assert_eq!(intent("who are you"), Intent::Identity);
        assert_eq!(intent("what are you"), Intent::Identity);
        assert_eq!(intent("can you read gospel of Zo as well?"), Intent::Gospel);
        assert_eq!(intent("yeah can you read it and learn from it?"), Intent::Gospel);
    }

    #[test]
    fn empty_and_whitespace() {
        assert_eq!(intent(""), Intent::Empty);
        assert_eq!(intent("   "), Intent::Empty);
    }

    #[test]
    fn commands_beat_correction_words() {
        let r = classify("remind me to never skip standup tomorrow at 9");
        assert_eq!(r.intent, Intent::Reminder);
        assert_eq!(r.strategy, Strategy::RuleLayer);
        assert_eq!(r.params.time_text.as_deref(), Some("tomorrow at 9"));
    }

    #[test]
    fn a_pasted_anchor_is_a_scripture_write() {
        let r = classify(
            "**NR2: Keep the answer short**\n\nPattern: I answered with a long explanation when a sentence would do.\n\nCorrection: Two sentences, then the next step.\n\nResult: He could act without scrolling.\n\nReal-World Example: The browser answer about the Gospel ran on for a page.",
        );
        assert_eq!(r.intent, Intent::Correction);
        assert_eq!(r.handler, Handler::Scripture);
        assert_eq!(r.matched.as_deref(), Some("anchor-document"));
    }

    fn correction_is_a_scripture_write() {
        let r = classify("no, keep it to two sentences next time");
        assert_eq!(r.intent, Intent::Correction);
        assert_eq!(r.handler, Handler::Scripture);
    }

    #[test]
    fn question_is_not_a_correction() {
        let r = classify("don't you think we should always keep it shorter?");
        assert_ne!(r.intent, Intent::Correction);
    }

    #[test]
    fn a_rack_command_routes_without_an_open_verb() {
        let r = classify("add reverb 40%");
        assert_eq!(r.handler, Handler::Workstation);
        assert_eq!(r.params.workstation.as_deref(), Some("music_studio"));
        let r = classify("turn off the delay");
        assert_eq!(r.params.workstation.as_deref(), Some("music_studio"));
        // A sentence about a filter in a photo is not a rack command.
        let r = classify("what's the weather like");
        assert_ne!(r.handler, Handler::Workstation);
    }

    #[test]
    fn workstation_routes_to_browser_tier() {
        let r = classify("open the vst rack and add reverb");
        assert_eq!(r.intent, Intent::Workstation);
        assert_eq!(r.tier, Tier::Browser);
        assert_eq!(r.handler, Handler::Workstation);
        assert_eq!(r.params.workstation.as_deref(), Some("music_studio"));
    }

    #[test]
    fn knowledge_assertion_shapes() {
        assert_eq!(
            fact_shape("my brother is dave"),
            Some(("user".into(), "brother".into(), "dave".into()))
        );
        assert_eq!(
            fact_shape("dave is my brother"),
            Some(("dave".into(), "brother".into(), "user".into()))
        );
        assert_eq!(
            fact_shape("remember that rescue desk is my product"),
            Some(("rescue desk".into(), "is".into(), "my product".into()))
        );
        assert_eq!(fact_shape("what is the weather"), None);
    }

    #[test]
    fn favourite_colour_questions_are_not_facts() {
        // #48: "what is my X" used to match the `… is my …` rule with subject
        // "what", so asking a stored fact wrote "You —favourite colour→ what".
        assert_eq!(fact_shape("what is my favourite colour?"), None);
        assert_eq!(fact_shape("what's my favourite colour"), None);
        assert_eq!(fact_shape("what is my favourite colour"), None);
        assert_eq!(fact_shape("who is my brother?"), None);
        assert_eq!(fact_shape("where is my office?"), None);

        let asked = classify("what is my favourite colour?");
        assert_eq!(asked.intent, Intent::KnowledgeQuery);
        assert_ne!(asked.intent, Intent::KnowledgeAssert);
        assert_eq!(asked.matched.as_deref(), Some("what is "));

        let contracted = classify("what's my favourite colour");
        assert_eq!(contracted.intent, Intent::KnowledgeQuery);
        assert_ne!(contracted.intent, Intent::KnowledgeAssert);

        // The write that the questions must be able to recall still parses.
        assert_eq!(
            fact_shape("remember that my favourite colour is blue"),
            Some((
                "my favourite colour".into(),
                "is".into(),
                "blue".into()
            ))
        );
        assert_eq!(
            classify("remember that my favourite colour is blue").intent,
            Intent::KnowledgeAssert
        );
    }

    #[test]
    fn knowledge_assertion_routes_to_kg() {
        let r = classify("my company is zotiak");
        assert_eq!(r.intent, Intent::KnowledgeAssert);
        assert_eq!(r.handler, Handler::Knowledge);
        assert_eq!(r.params.relation.as_deref(), Some("company"));
    }

    #[test]
    fn small_talk_and_identity() {
        assert_eq!(intent("hey"), Intent::Greeting);
        assert_eq!(intent("who are you"), Intent::Identity);
        assert_eq!(intent("thanks"), Intent::Gratitude);
        assert_eq!(intent("show scripture"), Intent::Scripture);
        assert_eq!(intent("what is your scripture anchor format? can you write scripture?"), Intent::AnchorFormat);
        assert_eq!(intent("can you tell me why your special how you work?"), Intent::Identity);
        assert_eq!(intent("can you tell me how you function?"), Intent::Identity);
    }

    #[test]
    fn greeting_cues_are_whole_words() {
        // "hi" sits inside "this", "which", "think", "something". A page
        // question of five words or fewer used to come back as a greeting.
        let page = classify("what does this page say?");
        assert_ne!(page.intent, Intent::Greeting);
        assert_eq!(page.strategy, Strategy::Model);
        assert_eq!(page.matched, None);

        assert_ne!(intent("which page is this"), Intent::Greeting);
        assert_ne!(intent("I think so"), Intent::Greeting);

        assert_eq!(intent("hi"), Intent::Greeting);
        assert_eq!(intent("hi Tia"), Intent::Greeting);
        assert_eq!(intent("hi!"), Intent::Greeting);
        assert_eq!(intent("hello"), Intent::Greeting);
        assert_eq!(intent("yo"), Intent::Greeting);
        // "what's up" is also a greeting cue, but "what's " is a knowledge
        // prefix checked first, so that phrase never reaches this matcher.
        assert_eq!(intent("whats up"), Intent::Greeting);
        assert_eq!(classify("hi Tia").matched.as_deref(), Some("hi"));
        // #56 already made "hi" a whole word. "something" is five words, so the
        // small-talk table still runs, and it must not treat this as a greeting.
        assert_ne!(intent("tell me something about yourself"), Intent::Greeting);
        assert_eq!(intent("tell me something about yourself"), Intent::Identity);
        assert_eq!(intent("tell me about yourself"), Intent::Identity);
    }

    #[test]
    fn route_stats_count_who_answered_not_the_classify_flag() {
        let before = stats();
        let open = classify("why do you think clients keep pushing the inspection date back");
        assert_eq!(open.strategy, Strategy::Model);
        record(&open);
        record_answered(false);
        let mid = stats();
        assert_eq!(mid.0, before.0 + 1, "rule path when the brain did not spend");
        assert_eq!(mid.1, before.1, "classify Model must not bump the model counter");
        record_answered(true);
        let after = stats();
        assert_eq!(after.1, before.1 + 1, "model counter moves only when the brain spent");
    }

    #[test]
    fn short_small_talk_cues_are_whole_words() {
        // "ty" is inside "pretty" and "city"; "bye" is a word, not a fragment.
        assert_eq!(intent("thanks"), Intent::Gratitude);
        assert_eq!(intent("ty"), Intent::Gratitude);
        assert_ne!(intent("pretty good"), Intent::Gratitude);
        assert_eq!(intent("bye"), Intent::Farewell);
        assert_eq!(intent("see you"), Intent::Farewell);
    }

    #[test]
    fn open_message_is_flagged_for_the_model() {
        let r = classify("why do you think clients keep pushing the inspection date back");
        assert_eq!(r.intent, Intent::Open);
        assert_eq!(r.strategy, Strategy::Model);
        assert_eq!(r.tier, Tier::Llm);
    }

    #[test]
    fn time_phrase_extraction() {
        assert_eq!(
            find_time_phrase("remind me to call dave tomorrow at 9"),
            Some("tomorrow at 9".to_string())
        );
        assert!(find_time_phrase("remind me to call dave").is_none());
    }
}
