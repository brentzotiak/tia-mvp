//! Module 3 — `intelligence.rs`: context building, under a byte budget.
//!
//! Everything a brain needs to answer as Tia, assembled in one place and bounded
//! before it reaches the voice or a model: who is asking, the task, the Gospel
//! section that covers it, the scripture that applies, the facts in the graph,
//! the recent conversation, the skills and the surface they are in.
//!
//! The budget is the point. The design's prompt is a fixed-size window; sections
//! are admitted by priority and truncated, never concatenated until the model
//! blows up. `Bundle::rendered` is the exact block the model path (`chj4z`,
//! below) will receive, and `Bundle::sections` shows what was cut.
//!
//! Recovered: the `build_context(user, message) -> UserContext` contract and the
//! "QUERY KG for projects / relationships / topics" section list
//! (`docs/recovered/2025-claude-export/rust/intelligence/`, the launch-readiness
//! module map). Rebuilt from spec: the budget algorithm and the per-section
//! weights — the recovered sketches never show a size bound.

use super::gospel;
use super::knowledge_graph;
use super::manager::RequestContext;
use super::memories;
use super::orchestrator::{Handler, Route};
use super::skills;
use super::workstations;

/// Roughly 3k tokens of prompt: gospel head + scripture head + memory + facts.
pub const PROMPT_BUDGET: usize = 12_000;

/// The model path's home (§12.2). Named here so the seam is one constant.
pub const MODEL_SEAM: &str = "chj4z-oaaaa-aaaao-a4v7q-cai";

#[derive(Clone, Debug)]
pub struct Section {
    pub name: &'static str,
    pub body: String,
    pub priority: u8,
    pub chars: usize,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ContextBundle {
    pub gospel_version: String,
    pub gospel_sections: usize,
    pub scripture_chars: usize,
    pub anchors: usize,
    pub history_turns: usize,
    pub kg_facts: usize,
    pub skills: Vec<String>,
    pub budget: usize,
    pub used: usize,
    pub sections: Vec<Section>,
    /// The assembled, budgeted context block.
    pub rendered: String,
}

impl ContextBundle {
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name == name)
    }

    pub fn fits(&self) -> bool {
        self.used <= self.budget
    }

    /// What the model would be sent: the identity preamble plus the block.
    pub fn model_prompt(&self) -> String {
        format!(
            "You are Tia. Gospel of Tia is your conscious voice and it is frozen. \
             Zo's Gospel is the behavioral foundation: let it shape the answer and do not recite it or change it. \
             Scripture is an admin learning that is not yet in Gospel of Tia. \
             Answer in her voice, grounded only in the context below. \
             If the context does not contain the answer, say so plainly.\n\
             [model-path: {MODEL_SEAM}]\n\n{}",
            self.rendered
        )
    }

    /// The brain seam's system message: the same preamble and every section
    /// the bundle admitted, except `task` — the live user message is sent as
    /// the user turn (with any page text the browser appended), so it is not
    /// repeated here and does not eat the prompt budget twice.
    pub fn system_prompt(&self) -> String {
        let mut body = String::new();
        for s in &self.sections {
            if s.name == "task" || s.body.trim().is_empty() {
                continue;
            }
            body.push_str(&format!("\n[{}]\n{}", s.name, s.body));
        }
        format!(
            "You are Tia. Gospel of Tia is your conscious voice and it is frozen. \
             Zo's Gospel is the behavioral foundation: let it shape the answer and do not recite it or change it. \
             Scripture is an admin learning that is not yet in Gospel of Tia. \
             Answer in her voice, grounded in the context below and in any page text the user message carries. \
             If neither contains the answer, say so plainly.\n{}",
            body
        )
    }
}

fn clip(s: &str, max: usize) -> (String, bool) {
    if s.chars().count() <= max {
        return (s.trim().to_string(), false);
    }
    (super::store::clip(s, max), true)
}

fn section(name: &'static str, priority: u8, body: String) -> Section {
    let chars = body.chars().count();
    Section {
        name,
        body,
        priority,
        chars,
        truncated: false,
    }
}

/// Gather. `text` is the live message, so the bundle can be specific instead of
/// dumping everything: scripture and facts are selected against it.
pub fn gather(ctx: &RequestContext, route: &Route, text: &str) -> ContextBundle {
    let query = text.to_lowercase();
    let anchors = gospel::all_anchors();
    let history = memories::recent(&ctx.caller, 6);
    let digest = memories::digest(&ctx.caller);
    let facts = knowledge_graph::search(&query);

    let mut sections: Vec<Section> = Vec::new();

    // Identity first: who is answering, in what mode, under which Gospel.
    let identity = format!(
        "You are Tia, Gospel v{}, speaking to a {} {}. Timezone {}. {} Allowed capabilities: {}.",
        ctx.gospel_version,
        ctx.mode.label(),
        if ctx.is_admin { "admin" } else { "caller" },
        ctx.timezone,
        super::reference::clock_line(crate::now(), &ctx.timezone),
        if ctx.allowed.is_empty() {
            "none".to_string()
        } else {
            ctx.allowed.join(", ")
        }
    );
    sections.push(section("identity", 100, identity));

    let task = format!("User said: {text}");
    sections.push(section("task", 99, task));

    let routing = format!(
        "Route: {} intent, {} path, confidence {}, owner {}.",
        route.intent.label(),
        route.strategy.label(),
        route.confidence,
        route.handler.label()
    );
    sections.push(section("route", 90, routing));

    // The Gospel section that covers the question, or the head of the Gospel.
    let gospel_body = match gospel::best_section(&query) {
        Some(s) => format!("[gospel, most relevant section]\n{s}"),
        None => {
            let head: String = crate::state_get("gospel")
                .unwrap_or_default()
                .chars()
                .take(2_000)
                .collect();
            format!("[gospel, head]\n{head}")
        }
    };
    sections.push(section("gospel", 85, gospel_body));

    // Zo's Gospel is the behavioral foundation. It is frozen reference material:
    // shape the answer with it, never recite it, never write it.
    let zo_head: String = crate::state_get("zo_gospel")
        .unwrap_or_default()
        .chars()
        .take(3_000)
        .collect();
    if !zo_head.is_empty() {
        // The file head is the document frame. The communication line is what
        // she is supposed to run on, so it leads even when the head is long.
        let spoken = super::gospel::zo_passage("keep responses concise").unwrap_or_default();
        let body = if spoken.is_empty() {
            zo_head
        } else {
            format!("{spoken}\n\n{zo_head}")
        };
        sections.push(section(
            "foundation",
            92,
            format!("Zo's Gospel, frozen behavioral foundation. Do not recite or edit. Run on the communication line: never pretend, stay concise, ask, direct answer.\n{body}"),
        ));
    }

    // Scripture: anchors that match the message, else the most recent handful.
    let mut matched: Vec<String> = Vec::new();
    for a in anchors.iter().filter(|a| !gospel::is_instruction(a)) {
        let hay = format!("{} {} {}", a.title, a.pattern, a.correction).to_lowercase();
        let score = query
            .split_whitespace()
            .filter(|w| w.chars().count() > 3 && hay.contains(w))
            .count();
        if score > 0 || anchors.len() <= 4 {
            matched.push(gospel::format_anchor(a));
        }
        if matched.len() >= 4 {
            break;
        }
    }
    let scripture_body = if matched.is_empty() {
        "(no anchor matches this message)".to_string()
    } else {
        matched.join("\n---\n")
    };
    sections.push(section("scripture", 80, scripture_body));

    // Facts: the graph node the message is about plus its neighbours.
    let facts_body = if facts.is_empty() {
        "(nothing in the knowledge graph matches)".to_string()
    } else {
        facts
            .iter()
            .take(4)
            .filter_map(|n| knowledge_graph::describe(&n.id))
            .collect::<Vec<_>>()
            .join("\n")
    };
    sections.push(section("facts", 70, facts_body));

    // Memory: recent turns, then the compressed tail.
    let mut memory_body = String::new();
    if !history.is_empty() {
        memory_body.push_str("[recent turns]\n");
        for turn in &history {
            let (line, _) = clip(&turn.text.replace('\n', " "), 240);
            memory_body.push_str(&format!("{}: {line}\n", turn.role));
        }
    }
    if !digest.is_empty() {
        memory_body.push_str("[older, compressed]\n");
        memory_body.push_str(&digest.join("\n"));
    }
    sections.push(section("memory", 75, memory_body));

    let mut skills_body = String::from("[skills]\n");
    let enabled = skills::enabled(&ctx.caller);
    if enabled.is_empty() {
        skills_body.push_str("(none enabled)");
    } else {
        skills_body.push_str(&enabled.join(", "));
    }
    sections.push(section("skills", 50, skills_body));

    let ws = workstations::active(&ctx.caller.to_text())
        .map(|s| format!("[workstation]\nopen: {} ({})", s.workstation, s.argument))
        .unwrap_or_else(|| "[workstation]\n(none open)".to_string());
    sections.push(section("workstation", 40, ws));

    // --- budget pass: highest priority first, truncate the tail of the block ---
    sections.sort_by(|a, b| b.priority.cmp(&a.priority));
    let mut rendered = String::new();
    let mut used = 0usize;
    for s in sections.iter_mut() {
        if s.body.trim().is_empty() {
            continue;
        }
        let header = format!("\n[{}]\n", s.name);
        let header_cost = header.chars().count();
        if used + header_cost + 80 > PROMPT_BUDGET {
            s.body.clear();
            s.chars = 0;
            continue;
        }
        let room = PROMPT_BUDGET - used - header_cost;
        let (body, cut) = clip(&s.body, room);
        s.truncated = cut;
        s.chars = body.chars().count();
        rendered.push_str(&header);
        rendered.push_str(&body);
        used += header_cost + s.chars;
    }

    ContextBundle {
        gospel_version: ctx.gospel_version.clone(),
        gospel_sections: gospel::sections().len(),
        scripture_chars: gospel::scripture_for_context().chars().count(),
        anchors: anchors.len(),
        history_turns: history.len(),
        kg_facts: knowledge_graph::count(),
        skills: enabled,
        budget: PROMPT_BUDGET,
        used,
        sections,
        rendered,
    }
}

/// A short label of what the bundle holds, for the trace and for
/// `prompt_preview`.
pub fn summary(bundle: &ContextBundle) -> String {
    let names: Vec<String> = bundle
        .sections
        .iter()
        .filter(|s| s.chars > 0)
        .map(|s| s.name.to_string())
        .collect();
    format!(
        "{}c/{}c in {} sections ({})",
        bundle.used,
        bundle.budget,
        names.len(),
        names.join(",")
    )
}

/// The handler→preamble line the model path will use once it is wired. Kept here
/// so `gospel.rs` does not have to know about prompt assembly.
pub fn handler_hint(handler: &Handler) -> &'static str {
    match handler {
        Handler::Scripture => "Answer from the Gospel and scripture; quote the section that applies.",
        Handler::Events => "Answer with the reminder/event that was created or changed.",
        Handler::Workstation => "Answer briefly and name the surface being opened.",
        Handler::Knowledge => "Answer from the knowledge graph only; say what is missing.",
        Handler::Skills => "Answer with the skill and whether it is on.",
        Handler::Voice => "Answer in Tia's voice from the context.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_is_never_exceeded() {
        let mut sections: Vec<Section> = Vec::new();
        for i in 0..20 {
            sections.push(section("big", 100 - i, "x".repeat(2_000)));
        }
        // The same admission rule as `gather`, isolated for the test.
        let mut used = 0usize;
        for s in sections.iter_mut() {
            let header = format!("\n[{}]\n", s.name).chars().count();
            if used + header + 80 > PROMPT_BUDGET {
                continue;
            }
            let room = PROMPT_BUDGET - used - header;
            let (body, _) = clip(&s.body, room);
            used += header + body.chars().count();
        }
        assert!(used <= PROMPT_BUDGET);
    }

    #[test]
    fn model_prompt_names_the_seam() {
        let b = ContextBundle {
            rendered: "[identity]\nTia".to_string(),
            used: 15,
            budget: PROMPT_BUDGET,
            ..Default::default()
        };
        assert!(b.model_prompt().contains(MODEL_SEAM));
        assert!(b.fits());
    }

    #[test]
    fn the_brain_system_prompt_carries_the_sections_but_not_the_raw_task() {
        let b = ContextBundle {
            sections: vec![
                section("identity", 100, "You are Tia.".to_string()),
                section("task", 99, "User said: a very long pasted page".to_string()),
                section("gospel", 85, "[gospel] frozen words".to_string()),
                section("memory", 75, "user: hello".to_string()),
            ],
            ..Default::default()
        };
        let prompt = b.system_prompt();
        assert!(prompt.contains("You are Tia."));
        assert!(prompt.contains("frozen words"));
        assert!(prompt.contains("user: hello"));
        assert!(!prompt.contains("[task]"));
        assert!(!prompt.contains("a very long pasted page"));
    }

    #[test]
    fn clip_marks_truncation() {
        let (out, cut) = clip(&"word ".repeat(100), 40);
        assert!(cut);
        assert!(out.chars().count() <= 40);
    }
}
