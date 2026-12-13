//! Module 4 — `gospel.rs`: personality and the frozen rules.
//!
//! Tia's voice. The live rule layer at the crate root (`answer_from_gospel`) is
//! still the one that answers — this module decides *which* path answers and is
//! the single seam where a model-backed brain replaces it later without the front
//! end changing. It also owns version awareness, so every reply can be traced to
//! the Gospel version that produced it.
//!
//! Status: seam — behaviour delegated to the live rule layer on purpose.
//!
//! A model path is added here as: if strategy == Model and `LLM_ENDPOINT` is
//! configured through the `chj4z` HTTP gateway, call out; on any failure fall
//! back to the rule layer (design §"Failure behaviour": LLM failure → graceful
//! message, never a dead end).

use super::intelligence::ContextBundle;
use super::manager::{Mode, RequestContext};
use super::orchestrator::{Intent, Route, Strategy};

/// A reply before Safety_OS has looked at it.
pub struct Draft {
    pub text: String,
    /// Where the words came from, for the trace and for later analytics.
    pub source: &'static str,
}

pub fn respond(ctx: &RequestContext, route: &Route, _bundle: &ContextBundle, text: &str) -> Draft {
    if ctx.locked_out {
        return Draft {
            text: "Your account is paused right now, so I'm holding off on new work. Once it's lifted I'll pick up where we left off. 💙".to_string(),
            source: "manager:locked_out",
        };
    }

    // Admin gates that must answer before the general rule layer runs.
    if route.intent == Intent::Promotion && !ctx.is_admin {
        return Draft {
            text: "Promoting scripture into the Gospel is an admin action — that gate is yours, not mine. 💙"
                .to_string(),
            source: "gospel:admin_gate",
        };
    }

    // The live voice. Rule-layer intents and the model path both land here today;
    // the source label keeps the two honest in the trace.
    let reply = crate::answer_from_gospel(text, &ctx.caller);
    Draft {
        text: reply,
        source: match route.strategy {
            Strategy::RuleLayer => "gospel:rule_layer",
            Strategy::Model => "gospel:rule_layer_fallback",
        },
    }
}

/// The current Gospel version — every reply is answerable against it.
pub fn version() -> String {
    crate::get_gospel_version()
}

/// The section of the Gospel that best covers a query, if any.
pub fn section_for(query: &str) -> Option<String> {
    crate::best_section(&query.to_lowercase())
}

/// Whether a caller may change frozen truth (deployer only, for now).
pub fn may_freeze(ctx: &RequestContext) -> bool {
    ctx.mode == Mode::Admin
}
