//! The ten-module brain behind `process_message`.
//!
//! Design: `docs/ARCHITECTURE_FINAL_2026-12-13.md` §12.1 — manager, orchestrator,
//! intelligence, gospel, safety, memories, knowledge_graph, skills, workstations,
//! events. Each module owns one step of a request and its own store; `process()`
//! runs them in order, dispatches each intent to the module that owns it, and
//! returns the reply plus a trace of what ran.
//!
//! The order is the design's, and every step is load-bearing:
//!
//! 1. `manager` — identity, mode, capabilities, session (who, and allowed what)
//! 2. `safety` gate — is this account locked out? (before any work is done)
//! 3. `orchestrator` — what is this, and which path answers it (95/5)
//! 4. `intelligence` — the budgeted context every path reads
//! 5. the owning module for this intent — gospel / events / workstations /
//!    knowledge graph / skills
//! 6. `safety` validation — does the reply still sound like Tia
//! 7. `memories` — write the turn, compress what fell off, propose promotions
//!
//! Status per module is in its own header, and `module_status()` returns the same
//! table at runtime. The per-module build report is `docs/MODULE_BUILD_STATUS.md`.

#![allow(dead_code)]

pub mod beat;
pub mod brain;
pub mod browser;
pub mod charm;
pub mod events;
pub mod files;
pub mod games;
pub mod gospel;
pub mod intelligence;
pub mod knowledge_graph;
pub mod manager;
pub mod memories;
pub mod orchestrator;
pub mod reference;
pub mod safety;
pub mod skills;
pub mod store;
pub mod workstations;

use candid::{CandidType, Deserialize, Principal};

use orchestrator::{Handler, Intent};

/// What `process_message` returns: the reply, how it was reached, and anything
/// Safety_OS wants flagged. `trace` is ordered — it names each module that ran,
/// and the detail it contributed.
#[derive(CandidType, Deserialize, Clone, Debug, Default)]
pub struct ProcessResult {
    pub reply: String,
    pub intent: String,
    pub mode: String,
    pub strategy: String,
    /// gospel | browser | llm — the design's three tiers.
    pub tier: String,
    pub confidence: u8,
    /// Which module owned the work for this intent.
    pub handler: String,
    pub gospel_version: String,
    pub context_chars: u32,
    pub trace: Vec<String>,
    pub flags: Vec<String>,
    pub coherence: bool,
    /// Set when the intent opened a workstation, so the front end can act.
    pub ui_command: Option<String>,
}

/// One row of the status table (`module_status`).
#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct ModuleStatus {
    pub module: String,
    pub state: String,
    pub entry_point: String,
    pub store: String,
    pub facts: u64,
    pub note: String,
}

/// The browser tab prefixes a message with `[On the page <url> — "<title>"] `
/// and appends `\n\nPage text:\n<article>`. Neither is something the user
/// asked: routing, scripture matching, the history entry and the prompt
/// budget look at the question alone, or a whole article's words ("open",
/// "files", "http") turn every page question into a workstation command and
/// swallow the context budget. The brain's user turn still carries the full
/// message, so the model sees the page.
fn split_browser_context(text: &str) -> (&str, &str) {
    const MARKER: &str = "\n\nPage text:\n";
    let (head, page) = match text.find(MARKER) {
        Some(i) => (&text[..i], &text[i + MARKER.len()..]),
        None => (text, ""),
    };
    let question = if head.starts_with("[On the page ") {
        match head.find("] ") {
            Some(i) => &head[i + 2..],
            None => head,
        }
    } else {
        head
    };
    (question.trim(), page)
}

/// TAKE after a scripture answer. The kit rows replace a beat or a false Chat
/// open, so the screen stays unless this turn itself opened a surface.
fn scripture_take(
    before_scripture: &str,
    active: Option<&workstations::OpenState>,
) -> Option<String> {
    if before_scripture != "workstations:opened" {
        return None;
    }
    active.map(|state| format!("open:{}:{}", state.workstation, state.argument))
}

/// One request through the ten modules. Async because the model seam behind
/// `brain::answer` is an HTTPS outcall or an inter-canister call.
pub async fn process(caller: Principal, text: &str) -> ProcessResult {
    let mut trace: Vec<String> = Vec::new();
    let (question, page_text) = split_browser_context(text);

    // 1. manager — who is asking, in what mode, with what allowed
    let ctx = manager::prepare(caller, question);
    trace.push(format!("manager:{}", ctx.mode.label()));

    // 2. safety gate — the design's first step, before any work
    if let Some(draft) = safety::gate(&ctx) {
        trace.push("safety:gate_locked".to_string());
        let turns = memories::record(&ctx.caller, question, &draft.text);
        trace.push(format!("memories:{turns}t"));
        return ProcessResult {
            reply: draft.text,
            intent: "locked".to_string(),
            mode: ctx.mode.label(),
            strategy: orchestrator::Strategy::RuleLayer.label(),
            tier: orchestrator::Tier::Gospel.label(),
            confidence: 100,
            handler: "safety".to_string(),
            gospel_version: ctx.gospel_version.clone(),
            context_chars: 0,
            trace,
            flags: vec!["account:locked_out".to_string()],
            coherence: true,
            ui_command: None,
        };
    }
    trace.push("safety:gate_ok".to_string());

    // 3. orchestrator — what this is, and which path answers it (95/5 design)
    let mut route = orchestrator::classify(question);
    // The open Music Studio owns its own follow-ups: "slower", "more hats",
    // "more filthy" are about the beat, not small talk. Only while that surface
    // is the one that was last opened, so the words keep their everyday meaning
    // everywhere else.
    if route.handler != Handler::Workstation {
        let studio_open = workstations::active(&ctx.caller.to_text())
            .map(|s| s.workstation == "music_studio")
            .unwrap_or(false);
        if studio_open {
            if let Some(patch) = beat::parse(question) {
                if patch.bare {
                    route.handler = Handler::Workstation;
                    route.intent = Intent::Workstation;
                    route.confidence = 65;
                    route.matched = Some("music-studio:follow-up".to_string());
                }
            }
        }
    }
    // Naming a surface is a workstation turn even when it arrives as a question:
    // "can you control the software center?" used to fall through to small talk,
    // which is why she seemed not to know where she was or what she could drive.
    if route.handler != Handler::Workstation
        && (workstations::names_surface(question) || workstations::is_location_question(question))
    {
        route.handler = Handler::Workstation;
        route.intent = Intent::Workstation;
        route.confidence = route.confidence.max(70);
        route.matched = Some("named-surface".to_string());
    }

    orchestrator::record(&route);
    trace.push(format!("orchestrator:{}", route.label()));

    // 4. intelligence — gospel, scripture, memory, facts and skills as one
    //    budgeted context block
    let bundle = intelligence::gather(&ctx, &route, question);
    trace.push(format!(
        "intelligence:{}c/{}c",
        bundle.used, bundle.budget
    ));

    // 4b. games — a game in progress owns the turn before anything else reads it,
    //     and a "let's play …" starts one. This is the spec's chat-game path: no
    //     model, no assets, works in any conversation.
    // 4c. then the canister clock, then an HTTPS fetch for what nothing stored
    //     answers. `brain_spent` is true once any model call this turn answered.
    let mut brain_spent = false;
    let draft = if let Some(game) = games::intercept(&ctx, question) {
        trace.push(format!(
            "games:{}",
            game.source.trim_start_matches("games:")
        ));
        game
    } else if let Some(clock) = gospel::clock_draft(question, &ctx.timezone) {
        trace.push(clock.source.to_string());
        clock
    } else if let Some((draft, note, spent)) =
        reference::answer(&ctx, &route, question, !page_text.is_empty()).await
    {
        brain_spent |= spent;
        trace.push(note);
        draft
    } else {
        // 5. the module that owns this intent does the work
        match route.handler {
            Handler::Scripture => gospel::handle_scripture(&ctx, &route, question),
            Handler::Events => {
                if route.intent == Intent::Calendar {
                    events::handle_calendar(&ctx, &route, question)
                } else {
                    events::handle(&ctx, &route, question)
                }
            }
            Handler::Workstation => workstations::handle(&ctx, &route, question),
            Handler::Knowledge => knowledge_graph::handle(&ctx, &route, question),
            Handler::Skills => skills::handle(&ctx, &route, question),
            Handler::Voice => gospel::respond(&ctx, &route, &bundle, question),
        }
    };
    // 5b. the model seam — where `MODEL_PENDING` printed. `brain::answer`
    //     returns the rule layer's own draft unchanged when no provider is
    //     configured, the budget is spent, or the call fails; on success the
    //     draft is the model's answer and the Gospel still gets the last word
    //     through `apply_scripture` below.
    let pending = draft.source == "gospel:model_pending"
        || (route.strategy == orchestrator::Strategy::Model && draft.source == "gospel:fallback");
    let draft = if pending {
        // The brain gets the full message — question plus page text — so a
        // page question is answered from the page.
        let brain_ctx = brain::BrainContext::from_bundle(&bundle, &ctx.caller, text, draft);
        let answer = brain::answer(&brain_ctx).await;
        trace.push(answer.note);
        brain_spent |= reference::brain_spent(answer.draft.source);
        answer.draft
    } else {
        draft
    };
    let before_scripture = draft.source;
    let mut draft = gospel::apply_scripture(question, draft);
    if draft.source == "gospel:scripture_applied" {
        let (said, note, spent) = reference::voice_scripture(&ctx, question, draft).await;
        brain_spent |= spent;
        trace.push(note);
        draft = said;
    }
    orchestrator::record_answered(brain_spent);
    // A fetch or clock answer quotes the outside world and moves no screen.
    let referenced = draft.source.starts_with("live:") || draft.source.starts_with("clock:");
    if !draft.source.starts_with("brain:") {
        trace.push(format!("{}:{}", route.handler.label(), draft.source));
    }

    // 6. safety — Safety_OS: coherence, boundaries, and the flag ledger
    let verdict = safety::check(&ctx, &draft);
    trace.push(format!(
        "safety:{}",
        match verdict.severity {
            safety::Severity::Pass => "ok",
            safety::Severity::SoftFlag => "flagged",
            safety::Severity::Block => "blocked",
        }
    ));
    // A flag locks the account, so a fetched page's words never earn him one.
    // A reply that breaks a rule is still blocked.
    if !verdict.coherence_ok && !referenced {
        safety::record_flag(
            &ctx.caller,
            "coherence",
            &format!("blocked reply from {}", draft.source),
            &draft.text,
            "block",
        );
    } else if verdict.severity == safety::Severity::SoftFlag && !referenced {
        safety::record_flag(
            &ctx.caller,
            "voice",
            &format!("soft flag from {}", draft.source),
            &draft.text,
            "soft",
        );
    }

    // 7. memories — the turn is written only once the reply passed safety
    let turns = memories::record(&ctx.caller, question, &verdict.reply);
    trace.push(format!("memories:{turns}t"));

    let promo = memories::proposals(&ctx.caller);
    if !promo.is_empty() {
        trace.push(format!("memories:{}promo", promo.len()));
    }

    // The front end acts only on a command this turn produced; the open state is
    // read separately through `active_workstation`. A VST command is the change
    // itself (`vst:add:reverb:40`), so the rack tab applies exactly what was
    // saved; every other surface still just opens.
    let ui_command = if !verdict.coherence_ok || referenced {
        None
    } else if draft.source.starts_with("games:") {
        // The spec's game mode: the chat turns its colour while a game is on, and
        // back when it is over.
        Some(
            games::in_progress(&ctx.caller.to_text())
                .map(|(kind, _)| format!("game:{kind}"))
                .unwrap_or_else(|| "game:none".to_string()),
        )
    } else if draft.source == "gospel:scripture_applied" {
        // Scripture replaced the draft, so `beat_applied` / `vst_applied` are
        // gone and the fallback below would re-open whatever is active. Keep
        // the screen unless this turn itself opened a surface ("open music
        // studio" still has to move the tab).
        scripture_take(before_scripture, workstations::active(&ctx.caller.to_text()).as_ref())
    } else if route.handler == Handler::Workstation {
        // The rack already applied the command in `handle`; give the tab the same
        // command so its graph changes to match, but only when the surface that
        // opened really is the Music Studio.
        let active = workstations::active(&ctx.caller.to_text());
        match (draft.source, active) {
            ("vst_applied", Some(state)) if state.workstation == "music_studio" => {
                workstations::command_from_text(question)
            }
            // The patch is applied by the tab (that is where the sound is), so
            // the command here is just "re-read the song you saved".
            ("beat_applied", Some(state)) if state.workstation == "music_studio" => {
                Some("beat:reload".to_string())
            }
            (_, Some(state)) => Some(format!("open:{}:{}", state.workstation, state.argument)),
            _ => None,
        }
    } else {
        // A reply that says she is opening a surface still moves the screen,
        // even when the turn was not classified as a workstation command.
        workstations::parse_ui_commands(&verdict.reply)
            .into_iter()
            .next()
            .map(|command| format!("open:{}:{}", command.workstation, command.argument))
    };

    ProcessResult {
        reply: verdict.reply,
        intent: route.intent.label(),
        mode: ctx.mode.label(),
        strategy: route.strategy.label(),
        tier: route.tier.label(),
        confidence: route.confidence,
        handler: route.handler.label(),
        gospel_version: ctx.gospel_version,
        context_chars: bundle.used as u32,
        trace,
        flags: verdict.flags,
        coherence: verdict.coherence_ok,
        ui_command,
    }
}

/// A dry read of how a message would be routed and what context it would build,
/// without doing the work — the audit view behind `route_preview`.
#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct RoutePreview {
    pub intent: String,
    pub strategy: String,
    pub tier: String,
    pub confidence: u8,
    pub handler: String,
    pub matched: Option<String>,
    pub params: String,
    pub context_chars: u32,
    pub sections: Vec<String>,
    pub model_prompt_head: String,
    pub model_seam: String,
}

pub fn preview(caller: Principal, text: &str) -> RoutePreview {
    let (question, _page_text) = split_browser_context(text);
    let ctx = manager::prepare(caller, question);
    let route = orchestrator::classify(question);
    let bundle = intelligence::gather(&ctx, &route, question);
    let params = {
        let p = &route.params;
        let mut parts: Vec<String> = Vec::new();
        if let Some(ws) = &p.workstation {
            parts.push(format!("workstation={ws}"));
        }
        if let Some(t) = &p.time_text {
            parts.push(format!("time={t}"));
        }
        if let Some(s) = &p.subject {
            parts.push(format!(
                "fact={} {} {}",
                s,
                p.relation.clone().unwrap_or_default(),
                p.object.clone().unwrap_or_default()
            ));
        }
        if let Some(s) = &p.skill {
            parts.push(format!("skill={s}"));
        }
        parts.join("; ")
    };
    RoutePreview {
        intent: route.intent.label(),
        strategy: route.strategy.label(),
        tier: route.tier.label(),
        confidence: route.confidence,
        handler: route.handler.label(),
        matched: route.matched,
        params,
        context_chars: bundle.used as u32,
        sections: bundle
            .sections
            .iter()
            .filter(|s| s.chars > 0)
            .map(|s| format!("{}:{}{}", s.name, s.chars, if s.truncated { "*" } else { "" }))
            .collect(),
        model_prompt_head: bundle.model_prompt().chars().take(400).collect(),
        model_seam: intelligence::MODEL_SEAM.to_string(),
    }
}

/// The ten modules as the canister sees them right now: state, entry point,
/// store, how much is in it, and the one thing that is still missing. This is
/// the machine-readable half of `docs/MODULE_BUILD_STATUS.md`.
pub fn module_status() -> Vec<ModuleStatus> {
    let anchor_count = gospel::all_anchors().len() as u64;
    let (rule, model, share) = orchestrator::stats();
    let (flags, locked, pending) = safety::admin_stats();
    let brain_status = brain::status(&ic_cdk::caller());
    vec![
        ModuleStatus {
            module: "manager".into(),
            state: "wired".into(),
            entry_point: "prepare(caller, text)".into(),
            store: "USERS(0), SESSIONS(1)".into(),
            facts: crate::get_user_count(),
            note: "identity, mode, capabilities, 30-min session timeout".into(),
        },
        ModuleStatus {
            module: "orchestrator".into(),
            state: "wired".into(),
            entry_point: "classify(text) / record(route)".into(),
            store: "STATE(2) counters".into(),
            facts: rule + model,
            note: format!(
                "{rule} rule-layer, {model} model, {share}% on the rule path; {}",
                if brain_status.configured {
                    "model path wired behind brain::answer"
                } else {
                    "model path flagged, no provider key set"
                }
            ),
        },
        ModuleStatus {
            module: "brain".into(),
            state: if brain_status.configured { "wired" } else { "waiting_for_key" }.into(),
            entry_point: "brain::answer(ctx) -> Draft".into(),
            store: "STATE(2) brain:*".into(),
            facts: brain_status.tokens_total,
            note: format!(
                "seam {}, provider {} / {}, key {}, {} of {} tokens today for this caller, {} fallback(s) total",
                brain_status.seam,
                brain_status.provider,
                brain_status.model,
                if brain_status.key_set { "set" } else { "unset" },
                brain_status.tokens_today,
                brain_status.daily_tokens_per_user,
                brain_status.failures_total
            ),
        },
        ModuleStatus {
            module: "intelligence".into(),
            state: "wired".into(),
            entry_point: "gather(ctx, route, text)".into(),
            store: "reads all".into(),
            facts: intelligence::PROMPT_BUDGET as u64,
            note: format!(
                "budgeted context, {}-char ceiling, model prompt ready for {}",
                intelligence::PROMPT_BUDGET,
                intelligence::MODEL_SEAM
            ),
        },
        ModuleStatus {
            module: "gospel".into(),
            state: "wired".into(),
            entry_point: "respond / handle_scripture / add_anchor / promote".into(),
            store: "STATE(2) gospel, ANCHORS(3)".into(),
            facts: anchor_count,
            note: format!(
                "voice, frozen rules, scripture writes; Gospel v{}",
                gospel::version()
            ),
        },
        ModuleStatus {
            module: "safety".into(),
            state: "wired".into(),
            entry_point: "gate / check / record_flag / flush".into(),
            store: "SAFETY(9)".into(),
            facts: flags,
            note: format!(
                "{locked} account(s) locked, {pending} flag(s) held for {}",
                safety::ADMIN_DB_SEAM
            ),
        },
        ModuleStatus {
            module: "memories".into(),
            state: "wired".into(),
            entry_point: "record / recent / proposals".into(),
            store: "HISTORY(4), MEMORY(10)".into(),
            facts: memories::CAP as u64,
            note: format!(
                "{} turns short-term, rolling digest, {} seam",
                memories::CAP,
                memories::USER_DB_SEAM
            ),
        },
        ModuleStatus {
            module: "knowledge_graph".into(),
            state: "wired".into(),
            entry_point: "kg_upsert / kg_query / kg_link / kg_neighbours".into(),
            store: "KG(5)".into(),
            facts: knowledge_graph::count() as u64,
            note: format!(
                "{} nodes, {} edges, indexed adjacency, KML subset",
                knowledge_graph::count(),
                knowledge_graph::edge_count()
            ),
        },
        ModuleStatus {
            module: "skills".into(),
            state: "wired".into(),
            entry_point: "registry / enable / route / daily_check".into(),
            store: "SKILLS(7)".into(),
            facts: skills::registry().len() as u64,
            note: format!(
                "{} definition(s) from skills/, {} module skill(s), {} queued; {} not deployed",
                skills::counts().0,
                skills::counts().1,
                skills::pending().len(),
                skills::SKILLS_DB_SEAM
            ),
        },
        ModuleStatus {
            module: "workstations".into(),
            state: "wired".into(),
            entry_point: "open_workstation / route / parse_ui_commands".into(),
            store: "WORKSTATIONS(8)".into(),
            facts: workstations::catalog().len() as u64,
            note: "15 surfaces, open state per caller, capability gate".into(),
        },
        ModuleStatus {
            module: "events".into(),
            state: "wired".into(),
            entry_point: "create_reminder / create_event / due".into(),
            store: "EVENTS(6)".into(),
            facts: events::list_all().len() as u64,
            note: "reminders + calendar, recurrence roll-forward, timezone-aware parser".into(),
        },
    ]
}

/// Move whatever the scaffold stored in shared STATE into the module stores. Run
/// once from `post_upgrade`; each step is idempotent.
pub fn migrate() {
    knowledge_graph::migrate();
    events::migrate();
    skills::migrate();
    gospel::migrate();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant_routing_anchor(
        id: u64,
        title: &str,
        pattern: &str,
        correction: &str,
        example: &str,
    ) {
        gospel::save_anchor(&gospel::Anchor {
            id,
            tier: "NR2".into(),
            title: title.into(),
            pattern: pattern.into(),
            correction: correction.into(),
            result: String::new(),
            example: example.into(),
            status: "scripture".into(),
            author: candid::Principal::anonymous(),
            created_at: 0,
            promoted_at: None,
            validated_by: None,
        })
        .expect("plant");
    }

    #[test]
    fn twenty_asks_after_the_routing_gate_fix() {
        gospel::migrate();
        plant_routing_anchor(
            10,
            "Unknown stays unknown",
            "what do you do when you do not know",
            "I say I don't know it yet and I ask what the job is. I do not invent a fact.",
            "She answered with something that was not in the Gospel, scripture, or what he had just taught.",
        );
        plant_routing_anchor(
            3300,
            "open music studio surface not bright kit",
            "open music studio",
            "move into Music Studio; leave kit adjectives alone when the ask is to open the surface.",
            "restored from live citation of #441",
        );
        plant_routing_anchor(
            4269,
            "No, Lena and Nico cannot both be…",
            "Lena says the jar is full. Nico says the jar is empty. Can both be right?",
            "No, Lena and Nico cannot both be right.",
            "I don't know this, and my reasoning layer isn't wired yet, so I won't invent it. What's the job, in one sentence?",
        );
        plant_routing_anchor(
            4314,
            "chlorophyll produces the green colour of most…",
            "What produces the green colour of most plant leaves?",
            "chlorophyll produces the green colour of most plant leaves.",
            "I don't know this, and my reasoning layer isn't wired yet, so I won't invent it. What's the job, in one sentence?",
        );
        plant_routing_anchor(
            4366,
            "the thinking canister id is khojj-syaaa-aaaao-a4uja-cai.",
            "What is the thinking canister id?",
            "the thinking canister id is khojj-syaaa-aaaao-a4uja-cai.",
            "From scripture #44, \"Gospel of Tia is compiled in from…\": Gospel of Tia is compiled in from backend/kip-wasm/gospel/tia.md.",
        );
        plant_routing_anchor(
            4501,
            "Athens is the current capital of Greece.",
            "What is the current capital city of Greece?",
            "Athens is the current capital of Greece.",
            "From scripture #197, \"Brasilia.\": Brasilia.",
        );

        let asks = [
            "what day is it",
            "what is the capital of Greece",
            "Athens",
            "what's the weather like in GJ Colorado right now?",
            "make a dubstep beat",
            "tell me something about yourself",
            "hey",
            "who are you",
            "thanks",
            "what can you do",
            "show scripture",
            "how many anchors",
            "open music studio",
            "add reverb 40%",
            "make a trap beat",
            "remind me to stretch tomorrow at 9",
            "what's my favourite colour?",
            "what are your rules",
            "where am I",
            "why do you think clients keep pushing the inspection date back",
            "tell me about yourself",
        ];

        // `process` reads the IC clock through manager/safety, which unit tests
        // cannot call. This replay uses the same classify, clock, matcher and
        // apply_scripture order `process` uses, and records who answered.
        let before = orchestrator::stats();
        let mut rule_or_anchor = 0u64;
        let mut brain_offered = 0u64;
        let mut brain_spent = 0u64;
        for ask in asks {
            let mut route = orchestrator::classify(ask);
            if route.handler != Handler::Workstation
                && (workstations::names_surface(ask) || workstations::is_location_question(ask))
            {
                route.handler = Handler::Workstation;
                route.intent = Intent::Workstation;
            }
            orchestrator::record(&route);

            let (answered, detail, offered) = if let Some(clock) = gospel::clock_draft(ask, "UTC") {
                ("clock", clock.text, false)
            } else if route.intent == Intent::Identity || gospel::about_me(ask) {
                ("rule", "identity".to_string(), false)
            } else if route.intent == Intent::Scripture {
                // Listing leaves scripture alone: `apply_scripture` does not
                // rewrite `gospel:scripture_list`.
                ("rule", "scripture list".to_string(), false)
            } else if route.handler == Handler::Workstation
                || route.handler == Handler::Events
                || matches!(
                    route.intent,
                    Intent::Greeting
                        | Intent::Gratitude
                        | Intent::Help
                        | Intent::Stats
                        | Intent::Gospel
                        | Intent::Reminder
                )
            {
                let draft = gospel::Draft {
                    text: route.intent.label(),
                    source: "rule",
                };
                let after = gospel::apply_scripture(ask, draft);
                if after.source == "gospel:scripture_applied" {
                    ("anchor", after.text, false)
                } else {
                    ("rule", route.intent.label(), false)
                }
            } else if route.intent == Intent::KnowledgeQuery {
                let draft = gospel::Draft {
                    text: "knowledge miss".to_string(),
                    source: "knowledge_graph:miss",
                };
                let after = gospel::apply_scripture(ask, draft);
                if after.source == "gospel:scripture_applied" {
                    ("anchor", after.text, false)
                } else {
                    ("rule", "knowledge miss".to_string(), false)
                }
            } else if let Some(anchor) = gospel::matching_scripture(ask) {
                (
                    "anchor",
                    format!("#{} {}", anchor.id, anchor.correction),
                    false,
                )
            } else {
                // Open turn, no clock, no identity, no anchor: the brain is offered.
                // Unit tests have no provider, so the call does not spend.
                ("brain-offered", "no provider in unit tests".to_string(), true)
            };

            let spent = false;
            orchestrator::record_answered(spent);
            if offered {
                brain_offered += 1;
            }
            if spent {
                brain_spent += 1;
            } else {
                rule_or_anchor += 1;
            }
            eprintln!(
                "ASK\t{ask}\tintent={}\tanswered={answered}\tbrain_offered={offered}\tspent={spent}\t{detail}",
                route.intent.label()
            );

            match ask {
                "what day is it" => {
                    assert_eq!(answered, "clock");
                    assert!(detail.contains("Thursday, January 1, 1970"), "{detail}");
                }
                "what is the capital of Greece" | "Athens" => {
                    assert_eq!(answered, "anchor", "{detail}");
                    assert!(detail.to_lowercase().contains("athens"), "{detail}");
                }
                "what's the weather like in GJ Colorado right now?" => {
                    assert_ne!(answered, "anchor", "{detail}");
                    assert!(!detail.contains("Lena"), "{detail}");
                }
                "tell me something about yourself" | "tell me about yourself" => {
                    assert_eq!(answered, "rule", "{detail}");
                    assert_eq!(route.intent, Intent::Identity);
                }
                "what's my favourite colour?" => {
                    assert!(!detail.contains("chlorophyll"), "{detail}");
                    assert_ne!(answered, "anchor", "{detail}");
                }
                "why do you think clients keep pushing the inspection date back" => {
                    assert_eq!(answered, "brain-offered", "{detail}");
                    assert!(gospel::matching_scripture(ask).is_none());
                }
                "open music studio" => {
                    assert!(
                        gospel::matching_scripture(ask).map(|a| a.id) == Some(3300),
                        "planted studio pattern must still match"
                    );
                }
                _ => {}
            }
        }
        let after = orchestrator::stats();
        assert_eq!(after.1, before.1, "no model call spent in this local run");
        assert_eq!(after.0, before.0 + asks.len() as u64);
        assert_eq!(brain_spent, 0);
        eprintln!(
            "LOCAL 20+yourself: rule/anchor {rule_or_anchor}, brain offered {brain_offered}, brain spent {brain_spent}. Live route_stats stays put until a later upgrade."
        );
    }

    #[test]
    fn a_page_message_routes_on_the_question_and_keeps_the_page_for_the_model() {
        let message = "[On the page https://en.wikipedia.org/wiki/History_of_the_Internet — \"History of the internet\"] what does this page say about the history of the internet?\n\nPage text:\nThe internet originated in the efforts of scientists and engineers.";
        let (question, page) = split_browser_context(message);
        assert_eq!(question, "what does this page say about the history of the internet?");
        assert!(page.starts_with("The internet originated"));
        // The question alone is what the rule layer sees: no article words, no
        // surface names hidden in the page text.
        let route = orchestrator::classify(question);
        assert_eq!(route.intent, Intent::Open);
        assert_eq!(route.strategy, orchestrator::Strategy::Model);
    }

    #[test]
    fn a_short_page_question_is_not_a_greeting_and_keeps_the_page() {
        // B-03 / #49: "this" used to match the greeting cue "hi", so a page
        // question of five words never reached the model with the page text.
        let message = "[On the page https://example.com — \"Example\"] what does this page say?\n\nPage text:\nThis domain is for use in illustrative examples.";
        let (question, page) = split_browser_context(message);
        assert_eq!(question, "what does this page say?");
        assert!(page.contains("illustrative examples"));
        let route = orchestrator::classify(question);
        assert_ne!(route.intent, orchestrator::Intent::Greeting);
        assert_eq!(route.intent, orchestrator::Intent::Open);
        assert_eq!(route.strategy, orchestrator::Strategy::Model);
        // `process` hands the full message — question plus page text — to the
        // brain once the route is the model path.
        assert!(message.contains(page));
    }

    #[test]
    fn an_ordinary_message_is_untouched() {
        assert_eq!(split_browser_context("add reverb 40%"), ("add reverb 40%", ""));
        assert_eq!(split_browser_context("what is this page about?"), ("what is this page about?", ""));
    }

    #[test]
    fn a_page_prefix_without_page_text_still_strips() {
        let (question, page) = split_browser_context("[On the page https://example.com — \"Example\"] summarise this");
        assert_eq!(question, "summarise this");
        assert_eq!(page, "");
    }

    #[test]
    fn scripture_kit_answers_do_not_reopen_a_surface() {
        let studio = workstations::OpenState {
            principal: "aaaaa-aa".into(),
            workstation: "music_studio".into(),
            argument: "make it dirty chai now".into(),
            since: 0,
        };
        // Dirty chai was a beat follow-up; after scripture answers, TAKE stays
        // empty so Music Studio stays on screen.
        assert_eq!(scripture_take("beat_applied", Some(&studio)), None);
        assert_eq!(scripture_take("gospel:fallback", Some(&studio)), None);
        // A real open still moves the tab after its scripture reply.
        let opened = workstations::OpenState {
            principal: "aaaaa-aa".into(),
            workstation: "music_studio".into(),
            argument: "open music studio".into(),
            since: 0,
        };
        assert_eq!(
            scripture_take("workstations:opened", Some(&opened)).as_deref(),
            Some("open:music_studio:open music studio")
        );
    }

    #[test]
    fn open_music_studio_takes_the_studio_when_scripture_also_matches() {
        // A real turn: classify, open, then scripture. The TAKE source is the
        // draft handle produced, not a source written into the test.
        gospel::migrate();
        let author = Principal::from_text("aaaaa-aa").unwrap();
        let written = gospel::write_anchor(
            &author,
            true,
            gospel::AnchorFields {
                tier: "NR2".into(),
                title: "open music studio stays an open".into(),
                pattern: "open music studio".into(),
                correction: "answer from scripture, and still open Music Studio".into(),
                result: String::new(),
                example: String::new(),
            },
        );
        assert_eq!(written.source, "gospel:anchor_written");
        assert!(gospel::matching_scripture("open music studio").is_some());

        let ctx = manager::RequestContext {
            caller: author,
            ..manager::RequestContext::default()
        };
        let text = "open music studio";
        let route = orchestrator::classify(text);
        let draft = workstations::handle(&ctx, &route, text);
        assert_eq!(draft.source, "workstations:opened", "{}", draft.text);
        let before_scripture = draft.source;
        let replied = gospel::apply_scripture(text, draft);
        assert_eq!(replied.source, "gospel:scripture_applied", "{}", replied.text);
        assert_eq!(
            scripture_take(
                before_scripture,
                workstations::active(&author.to_text()).as_ref()
            )
            .as_deref(),
            Some("open:music_studio:open music studio")
        );
    }

    #[test]
    fn comma_lead_in_takes_the_studio_when_scripture_also_matches() {
        // A comma after the name must still open. Scripture may replace the
        // reply; TAKE still has to move the tab.
        gospel::migrate();
        let author = Principal::from_slice(&[80; 29]);
        let text = "hey tia, open music studio";
        let written = gospel::write_anchor(
            &author,
            true,
            gospel::AnchorFields {
                tier: "NR2".into(),
                title: "comma lead-in stays an open".into(),
                pattern: text.into(),
                correction: "answer from scripture, and still open Music Studio".into(),
                result: String::new(),
                example: String::new(),
            },
        );
        assert_eq!(written.source, "gospel:anchor_written");
        assert!(gospel::matching_scripture(text).is_some());

        let ctx = manager::RequestContext {
            caller: author,
            ..manager::RequestContext::default()
        };
        let route = orchestrator::classify(text);
        let draft = workstations::handle(&ctx, &route, text);
        assert_eq!(draft.source, "workstations:opened", "{}", draft.text);
        let before_scripture = draft.source;
        let replied = gospel::apply_scripture(text, draft);
        assert_eq!(replied.source, "gospel:scripture_applied", "{}", replied.text);
        assert_eq!(
            scripture_take(
                before_scripture,
                workstations::active(&author.to_text()).as_ref()
            )
            .as_deref(),
            Some("open:music_studio:hey tia, open music studio")
        );
    }
}
