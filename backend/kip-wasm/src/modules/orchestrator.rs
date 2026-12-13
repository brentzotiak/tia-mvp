//! Module 2 — `orchestrator.rs`: intent classification and routing.
//!
//! The 95/5 design: most requests are recognised by pattern and answered by the
//! rule layer for near-zero cost; only open-ended ones go to a model. The cue
//! tables here mirror the ones the live rule layer matches on, so routing and
//! answering never disagree about what a message is.
//!
//! Status: wired — it decides the path for every request through
//! `process_message`, and its strategy label is returned in the trace.

use candid::{CandidType, Deserialize};

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Intent {
    Empty,
    Greeting,
    Identity,
    Help,
    Gospel,
    Scripture,
    Promotion,
    Stats,
    AnchorFormat,
    Correction,
    Knowledge,
    Reminder,
    Workstation,
    /// Open-ended: nothing matched, so this is the one the model should take.
    Open,
}

impl Intent {
    pub fn label(&self) -> String {
        let s = match self {
            Intent::Empty => "empty",
            Intent::Greeting => "greeting",
            Intent::Identity => "identity",
            Intent::Help => "help",
            Intent::Gospel => "gospel",
            Intent::Scripture => "scripture",
            Intent::Promotion => "promotion",
            Intent::Stats => "stats",
            Intent::AnchorFormat => "anchor_format",
            Intent::Correction => "correction",
            Intent::Knowledge => "knowledge",
            Intent::Reminder => "reminder",
            Intent::Workstation => "workstation",
            Intent::Open => "open",
        };
        s.to_string()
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

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct Route {
    pub intent: Intent,
    pub strategy: Strategy,
    /// 0-100; rule matches report their cue strength, open requests report 0.
    pub confidence: u8,
    pub matched: Option<String>,
}

fn first_match<'a>(text: &str, cues: &[&'a str]) -> Option<&'a str> {
    cues.iter().copied().find(|c| text.contains(c))
}

pub fn classify(raw: &str) -> Route {
    let text = raw.trim();
    let t = text.to_lowercase();
    let words = t.split_whitespace().count();

    if text.is_empty() {
        return Route {
            intent: Intent::Empty,
            strategy: Strategy::RuleLayer,
            confidence: 100,
            matched: None,
        };
    }

    // Admin promotion is checked before generic gospel talk, same precedence as
    // the live rule layer ("promote #3" is an action, not a question).
    if let Some(cue) = first_match(&t, &["promote #", "promote "]) {
        return hit(Intent::Promotion, cue, 95);
    }

    if let Some(cue) = first_match(
        &t,
        &[
            "scripture file",
            "show scripture",
            "my scripture",
            "list anchors",
            "what have you learned",
            "your anchors",
        ],
    ) {
        return hit(Intent::Scripture, cue, 90);
    }

    if let Some(cue) = first_match(
        &t,
        &[
            "anchor format",
            "format of",
            "how do anchors",
            "how do you anchor",
            "what is an anchor",
            "anchor work",
            "how do you write",
        ],
    ) {
        return hit(Intent::AnchorFormat, cue, 85);
    }

    if let Some(cue) = first_match(&t, &["who are you", "your name", "are you tia", "what are you"]) {
        return hit(Intent::Identity, cue, 95);
    }

    if let Some(cue) = first_match(&t, &["stats", "status", "how many"]) {
        return hit(Intent::Stats, cue, 85);
    }

    if let Some(cue) = first_match(&t, &["help", "what can you do"]) {
        return hit(Intent::Help, cue, 85);
    }

    // A correction is a fast-path write, not a model call — it becomes scripture.
    if looks_like_correction(&t) {
        return Route {
            intent: Intent::Correction,
            strategy: Strategy::RuleLayer,
            confidence: 80,
            matched: Some("correction-cue".to_string()),
        };
    }

    if let Some(cue) = first_match(&t, &["gospel", "principle", "rule", "scripture", "anchor"]) {
        return hit(Intent::Gospel, cue, 75);
    }

    if let Some(cue) = first_match(&t, &["remind", "reminder", "calendar", "schedule", "tomorrow at"]) {
        return hit(Intent::Reminder, cue, 70);
    }

    if let Some(cue) = first_match(&t, &["open ", "launch ", "go to ", "start "]) {
        return hit(Intent::Workstation, cue, 60);
    }

    if let Some(cue) = first_match(&t, &["remember when", "you told me", "who is ", "what did we"]) {
        return hit(Intent::Knowledge, cue, 65);
    }

    if words <= 4 {
        if let Some(cue) = first_match(&t, &["hello", "hi", "hey", "morning", "evening"]) {
            return hit(Intent::Greeting, cue, 90);
        }
    }

    Route {
        intent: Intent::Open,
        strategy: Strategy::Model,
        confidence: 0,
        matched: None,
    }
}

fn hit(intent: Intent, cue: &str, confidence: u8) -> Route {
    Route {
        intent,
        strategy: Strategy::RuleLayer,
        confidence,
        matched: Some(cue.to_string()),
    }
}

/// Same test the live rule layer uses: a correction cue, long enough to carry a
/// rule, and not a question.
pub fn looks_like_correction(t: &str) -> bool {
    let cues = [
        "no,", "no ", "don't", "do not", "instead", "next time", "from now on", "always",
        "never", "remember", "anchor this", "keep it to", "stop ",
    ];
    let has_cue = cues.iter().any(|c| t.contains(c));
    let long_enough = t.split_whitespace().count() > 6;
    let not_a_question = !t.trim_end().ends_with('?');
    has_cue && long_enough && not_a_question
}
