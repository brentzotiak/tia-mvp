//! The ten-module brain behind `process_message`.
//!
//! Design: `docs/ARCHITECTURE_FINAL_2026-12-13.md` §12.1 — manager, orchestrator,
//! intelligence, gospel, safety, memories, knowledge_graph, skills, workstations,
//! events. Each module owns one step of a request; `process()` runs them in order
//! and returns the reply plus a trace of what ran.
//!
//! The rule layer that actually answers today still lives in `answer_from_gospel`
//! at the crate root, so behaviour on the live canister does not change while the
//! seams become real: `gospel::respond` is the one place a model-backed brain
//! plugs in later (README: "the model-backed brain is wired in behind the same
//! method, so the front end never changes").
//!
//! Status per module is in its own header — `wired` (does real work today),
//! `seam` (real types, behaviour delegated), or `stub` (shape only, no storage yet).

#![allow(dead_code)]

pub mod events;
pub mod gospel;
pub mod intelligence;
pub mod knowledge_graph;
pub mod manager;
pub mod memories;
pub mod orchestrator;
pub mod safety;
pub mod skills;
pub mod workstations;

use candid::{CandidType, Deserialize, Principal};

/// What `process_message` returns: the reply, how it was reached, and anything
/// Safety_OS wants flagged. `trace` is ordered — it names each module that ran.
#[derive(CandidType, Deserialize, Clone, Debug, Default)]
pub struct ProcessResult {
    pub reply: String,
    pub intent: String,
    pub mode: String,
    pub strategy: String,
    pub trace: Vec<String>,
    pub flags: Vec<String>,
    pub coherence: bool,
}

/// One request through the ten modules. Order matters: identity before intent,
/// intent before context, context before voice, voice before the safety check,
/// and the turn is written back only once the reply has passed it.
pub fn process(caller: Principal, text: &str) -> ProcessResult {
    let mut trace: Vec<String> = Vec::new();

    // 1. manager — who is asking, in what mode, with what allowed
    let ctx = manager::prepare(caller, text);
    trace.push(format!("manager:{}", ctx.mode.label()));

    // 2. orchestrator — what this is, and which path answers it (95/5 design)
    let route = orchestrator::classify(text);
    trace.push(format!(
        "orchestrator:{}/{}",
        route.intent.label(),
        route.strategy.label()
    ));

    // 3. intelligence — gospel, scripture, memory, knowledge graph as one context
    let bundle = intelligence::gather(&ctx, &route);
    trace.push(format!("intelligence:{}c", bundle.rendered.chars().count()));

    // 4. gospel — the voice and the frozen rules that answer
    let draft = gospel::respond(&ctx, &route, &bundle, text);
    trace.push(format!("gospel:{}", draft.source));

    // 5. safety — Safety_OS: does this still sound like Tia
    let verdict = safety::check(&ctx, &draft);
    trace.push(format!(
        "safety:{}",
        if verdict.coherence_ok { "ok" } else { "flagged" }
    ));

    // 6. memories — short-term turn, promotion candidates later
    let turns = memories::record(&ctx, text, &verdict.reply);
    trace.push(format!("memories:{}t", turns));

    ProcessResult {
        reply: verdict.reply,
        intent: route.intent.label(),
        mode: ctx.mode.label(),
        strategy: route.strategy.label(),
        trace,
        flags: verdict.flags,
        coherence: verdict.coherence_ok,
    }
}
