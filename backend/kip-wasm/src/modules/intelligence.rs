//! Module 3 — `intelligence.rs`: context building.
//!
//! Everything a brain needs to answer as Tia, assembled in one place and bounded
//! before it reaches the voice: the frozen Gospel, live scripture, the caller's
//! recent turns, knowledge-graph facts and enabled skills. Today the rule layer
//! only uses part of it; the shape is what the model path will consume unchanged.
//!
//! Status: wired — gathers from live canister state. `rendered` is the prompt
//! block a model would be given, capped at `PROMPT_BUDGET` characters.

use super::manager::RequestContext;
use super::orchestrator::Route;

/// Roughly 3k tokens of prompt: gospel head + scripture head + memory + facts.
pub const PROMPT_BUDGET: usize = 12_000;
const GOSPEL_HEAD: usize = 4_000;
const SCRIPTURE_HEAD: usize = 4_000;

#[derive(Clone, Debug, Default)]
pub struct ContextBundle {
    pub gospel_version: String,
    pub gospel_sections: usize,
    pub scripture_chars: usize,
    pub anchors: usize,
    pub history_turns: usize,
    pub kg_facts: usize,
    pub skills: Vec<String>,
    /// The assembled, budgeted context block.
    pub rendered: String,
}

pub fn gather(ctx: &RequestContext, _route: &Route) -> ContextBundle {
    let gospel = crate::state_get("gospel").unwrap_or_default();
    let scripture = crate::get_scripture();
    let history = crate::load_history(&ctx.caller);

    let mut bundle = ContextBundle {
        gospel_version: ctx.gospel_version.clone(),
        gospel_sections: crate::gospel_sections().len(),
        scripture_chars: scripture.chars().count(),
        anchors: crate::all_anchors().len(),
        history_turns: history.len(),
        kg_facts: super::knowledge_graph::count(),
        skills: super::skills::enabled(&ctx.caller),
        rendered: String::new(),
    };

    let mut out = String::new();
    out.push_str(&format!(
        "[context] gospel v{} · {} sections · {} anchors · {} turns · {} facts · {} skills\n\n",
        bundle.gospel_version,
        bundle.gospel_sections,
        bundle.anchors,
        bundle.history_turns,
        bundle.kg_facts,
        bundle.skills.len()
    ));

    out.push_str("[gospel]\n");
    out.push_str(&take(&gospel, GOSPEL_HEAD));
    out.push_str("\n\n[scripture]\n");
    if scripture.is_empty() {
        out.push_str("(empty)\n");
    } else {
        out.push_str(&take(&scripture, SCRIPTURE_HEAD));
        out.push('\n');
    }

    if !history.is_empty() {
        out.push_str("\n[recent turns]\n");
        let start = history.len().saturating_sub(6);
        for turn in &history[start..] {
            out.push_str(&format!("{}: {}\n", turn.role, take(&turn.text, 300)));
        }
    }

    bundle.rendered = take(&out, PROMPT_BUDGET);
    bundle
}

fn take(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}
