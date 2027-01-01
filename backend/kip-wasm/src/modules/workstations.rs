//! Module 9 — `workstations.rs`: the 15 workstations, their commands, and
//! `executeUICommand` routing.
//!
//! Tia's "software center": each workstation is a full surface (VST rack, file
//! manager, calendar, browser, …). A plain-language command has to land on the
//! right surface, and the surface has to respect what the caller is allowed to
//! open — so this module owns three things the scaffold only sketched:
//!
//! 1. **The routing tables** — 15 workstations with the cues that reach them,
//!    each with the parameters the front end needs to act (spec:
//!    `docs/archive/2025-specs/wasm-module-flows.txt` "UI FLOW #1", and the
//!    workstation list in `docs/GOSPEL_INTELLIGENCE.md`).
//! 2. **Open state** — which surface a caller is in, in stable memory, so a
//!    reload puts them back where they were (`open_workstation`).
//! 3. **The gate** — `validate_command`: image/video/audio surfaces need the
//!    matching capability (`manager::RequestContext.allowed`), everything else
//!    is free.
//!
//! Rebuilt from spec: the recovered `workstations.rs` material is a set of
//! sketches (`parse_ui_command`, `validate_command`, `route_heavy_compute`, and
//! the entry-point list), not a compiled table, so the tables here are written
//! from those sketches plus the spec's workstation list. The `Future`/Flask
//! heavy-compute route is *not* imported — outbound work goes through the
//! `chj4z` gateway later (ARCHITECTURE_FINAL §12.2).

use std::cell::RefCell;

use candid::{CandidType, Deserialize};
use serde::Serialize;
use ic_stable_structures::StableBTreeMap;

use super::gospel::Draft;
use super::manager::RequestContext;
use super::orchestrator::Route;
use super::store::{self, Mem};

thread_local! {
    static WS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(8));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    WS.with(|m| f(&mut m.borrow_mut()))
}

#[derive(CandidType, Deserialize, Clone, Debug, PartialEq)]
pub enum Workstation {
    // --- the Software Center's ten (`ui-flows-archive-2.txt` line 4682) ---
    MusicStudio,
    Excel,
    PdfTools,
    ImageEditor,
    VectorGenerator,
    Notes,
    Drawing,
    TaskManager,
    Calendar,
    GameStation,
    // --- the app's own surfaces, still addressable by name ---
    Browser,
    Chat,
    Files,
    Settings,
    Research,
    Storage,
}

impl Workstation {
    /// The id the front end routes on.
    pub fn id(&self) -> &'static str {
        match self {
            Workstation::MusicStudio => "music_studio",
            Workstation::Excel => "excel",
            Workstation::PdfTools => "pdf",
            Workstation::ImageEditor => "image",
            Workstation::VectorGenerator => "vector",
            Workstation::Notes => "notes",
            Workstation::Drawing => "drawing",
            Workstation::TaskManager => "tasks",
            Workstation::Calendar => "calendar",
            Workstation::GameStation => "games",
            Workstation::Browser => "browser",
            Workstation::Chat => "chat",
            Workstation::Files => "files",
            Workstation::Settings => "settings",
            Workstation::Research => "research",
            Workstation::Storage => "storage",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Workstation::MusicStudio => "Music Studio",
            Workstation::Excel => "Excel",
            Workstation::PdfTools => "PDF Tools",
            Workstation::ImageEditor => "Image Editor",
            Workstation::VectorGenerator => "Vector Generator",
            Workstation::Notes => "Notes",
            Workstation::Drawing => "Drawing",
            Workstation::TaskManager => "Task Manager",
            Workstation::Calendar => "Calendar",
            Workstation::GameStation => "Game Station",
            Workstation::Browser => "Browser / Web",
            Workstation::Chat => "Chat",
            Workstation::Files => "Files",
            Workstation::Settings => "Settings",
            Workstation::Research => "Search / Research",
            Workstation::Storage => "Storage",
        }
    }

    /// Which shelf it belongs on: the Software Center's ten, or the app itself.
    pub fn section(&self) -> &'static str {
        match self {
            Workstation::MusicStudio
            | Workstation::Excel
            | Workstation::PdfTools
            | Workstation::ImageEditor
            | Workstation::VectorGenerator
            | Workstation::Notes
            | Workstation::Drawing
            | Workstation::TaskManager
            | Workstation::Calendar
            | Workstation::GameStation => "software",
            _ => "app",
        }
    }

    /// Is this surface something the app can actually do today? `false` is not a
    /// dead tile: `note()` says what it would need, and the grid shows that.
    pub fn ready(&self) -> bool {
        !matches!(
            self,
            Workstation::Excel
                | Workstation::PdfTools
                | Workstation::VectorGenerator
                | Workstation::Drawing
                | Workstation::ImageEditor
        )
    }

    pub fn note(&self) -> &'static str {
        match self {
            Workstation::MusicStudio => "WebAudio rack: effects in order, presets, file playback, WAV export.",
            Workstation::Excel => "Needs a spreadsheet engine — read-only cells would be a fake.",
            Workstation::PdfTools => "Needs a PDF library for merge/split, and a real file shelf for the output.",
            Workstation::ImageEditor => "Needs an editor surface — the generative side also needs the image capability on.",
            Workstation::VectorGenerator => "Needs an SVG/DXF writer — not built.",
            Workstation::Notes => "Notes in the canister, so they survive a reload.",
            Workstation::Drawing => "Needs a canvas tool with real save/export — not built.",
            Workstation::TaskManager => "Your reminders as tasks: add, complete, cancel.",
            Workstation::Calendar => "Your events, by day.",
            Workstation::GameStation => "Tia-led chat games, Chess and Checkers.",
            Workstation::Browser => "Reader pages and app tabs.",
            Workstation::Chat => "The conversation itself.",
            Workstation::Files => "Uploads in the canister's stable memory.",
            Workstation::Settings => "Profile, tokens, skills, capabilities, integrations.",
            Workstation::Research => "Reads a page and answers from it.",
            Workstation::Storage => "What you have kept, and how much space it takes.",
        }
    }

    /// The capability a caller must hold to open this surface. `None` is free.
    pub fn requires(&self) -> Option<&'static str> {
        match self {
            Workstation::ImageEditor => Some("image_generation"),
            _ => None,
        }
    }

    pub fn from_id(id: &str) -> Option<Workstation> {
        let id = id.trim().to_lowercase().replace('-', "_");
        Self::all().into_iter().find(|w| w.id() == id).or_else(|| {
            // The ids this module shipped before the Software Center existed, so a
            // saved open state or an old "open vst rack" still lands somewhere.
            let kept = match id.as_str() {
                "vst_rack" | "vst" | "audio" | "audio_editor" => Workstation::MusicStudio,
                "todo" | "to_do" => Workstation::TaskManager,
                "text" | "text_editor" | "code" | "code_editor" => Workstation::Notes,
                "video" | "video_editor" => Workstation::Browser,
                "spreadsheet" => Workstation::Excel,
                "pdf_tools" => Workstation::PdfTools,
                _ => return None,
            };
            Some(kept)
        })
    }

    pub fn all() -> Vec<Workstation> {
        vec![
            Workstation::MusicStudio,
            Workstation::Excel,
            Workstation::PdfTools,
            Workstation::ImageEditor,
            Workstation::VectorGenerator,
            Workstation::Notes,
            Workstation::Drawing,
            Workstation::TaskManager,
            Workstation::Calendar,
            Workstation::GameStation,
            Workstation::Browser,
            Workstation::Chat,
            Workstation::Files,
            Workstation::Settings,
            Workstation::Research,
            Workstation::Storage,
        ]
    }

    /// The Software Center's ten, in the spec's order.
    pub fn software_center() -> Vec<Workstation> {
        Self::all()
            .into_iter()
            .filter(|w| w.section() == "software")
            .collect()
    }
}

/// Cue table from the spec. Most-specific first: the first cue that matches wins.
const CUES: &[(Workstation, &[&str])] = &[
    (
        Workstation::MusicStudio,
        &["music studio", "vst", "reverb", "compressor", "eq ", "delay", "preset", "mix", "mixer", "remix", "remixes", "vocals", "effects", "beat", "beatmaker", "bpm", "song", "loop", "music"],
    ),
    (Workstation::Excel, &["spreadsheet", "excel", "csv", "formula"]),
    (Workstation::PdfTools, &["pdf", "merge the files", "split the pdf", "compress the file"]),
    (Workstation::ImageEditor, &["image editor", "photo", "photograph", "photographs", "crop", "resize", "logo"]),
    (Workstation::VectorGenerator, &["svg", "dxf", "vector"]),
    (Workstation::Notes, &["note", "notebook", "notepad", "write down", "jot"]),
    (Workstation::Drawing, &["draw", "drawing", "sketch", "sketchpad", "sketchbook", "canvas"]),
    (Workstation::TaskManager, &["todo", "to-do", "todolist", "task", "checklist", "task list"]),
    (Workstation::Calendar, &["calendar", "event", "appointment", "schedule", "scheduler"]),
    (
        Workstation::GameStation,
        &["game station", "play a game", "20 questions", "twenty questions", "chess", "checkers", "trivia", "adventure", "mad libs", "would you rather"],
    ),
    (Workstation::Browser, &["browser", "web", "website", "webpage", "http", "tab "]),
    (Workstation::Settings, &["setting", "preference", "profile", "account"]),
    (Workstation::Chat, &["chat", "conversation", "message history"]),
    (Workstation::Files, &["file", "folder", "rename", "move ", "copy ", "delete "]),
    (Workstation::Research, &["search for", "research", "look up", "find out about"]),
    (Workstation::Storage, &["storage", "quota", "space left", "backup"]),
];

#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct WorkstationInfo {
    pub id: String,
    pub label: String,
    pub requires: Option<String>,
    pub cues: Vec<String>,
    pub opens: u64,
    /// "software" (the Software Center's ten) or "app".
    pub section: String,
    /// "ready" or "needs" — the grid shows a Play button only for `ready`.
    pub status: String,
    /// One sentence: what it does, or what it would need.
    pub note: String,
}

/// The catalog the front end (and `workstation_catalog`) reads.
pub fn catalog() -> Vec<WorkstationInfo> {
    CUES.iter()
        .map(|(ws, cues)| WorkstationInfo {
            id: ws.id().to_string(),
            label: ws.label().to_string(),
            requires: ws.requires().map(|s| s.to_string()),
            cues: cues.iter().map(|c| c.to_string()).collect(),
            opens: with(|m| store::read_counter(m, &format!("usage:{}", ws.id()))),
            section: ws.section().to_string(),
            status: if ws.ready() { "ready" } else { "needs" }.to_string(),
            note: ws.note().to_string(),
        })
        .collect()
}

/// A surface cue is a whole word, or a whole phrase. A hyphenated cue such as
/// `to-do` stays one word, so `how to do a backflip` does not name Task Manager.
/// Other cues also see the words inside a hyphenated name: `web-browser` still
/// offers `browser`. A regular plural still counts for noun cues (`events`,
/// `todos`, `mixes`, `https`). Verb cues such as `move` and `tab` do not take a
/// plural, so `dance moves` and `guitar tabs` stay ordinary talk. A longer
/// ordinary word does not match: `table` is not `tab`, `equipment` is not `eq`,
/// and `horchata` is not `chat`.
fn cue_matches(text: &str, cue: &str) -> bool {
    let cue = cue.trim().to_lowercase();
    if cue.is_empty() {
        return false;
    }
    // A hyphenated cue matches only that spelling. Splitting it would turn
    // `to-do` into `to` and `do`.
    let split_hyphen = !cue.contains('-');
    let tokens = cue_tokens(text, split_hyphen);
    let cue_parts = cue_tokens(&cue, split_hyphen);
    if cue_parts.is_empty() || cue_parts.len() > tokens.len() {
        return false;
    }
    tokens.windows(cue_parts.len()).any(|window| {
        window
            .iter()
            .zip(cue_parts.iter())
            .all(|(word, cue_token)| token_matches_cue(word, cue_token))
    })
}

fn cue_tokens(text: &str, split_hyphen: bool) -> Vec<&str> {
    text.split(|c: char| {
        if split_hyphen {
            !c.is_alphanumeric()
        } else {
            !c.is_alphanumeric() && c != '-'
        }
    })
    .filter(|w| !w.is_empty())
    .collect()
}

fn token_matches_cue(word: &str, cue: &str) -> bool {
    if word == cue {
        return true;
    }
    // Short verb cues stay exact. Their plurals are ordinary words.
    if matches!(cue, "move" | "copy" | "delete" | "tab") {
        return false;
    }
    word == format!("{cue}s") || word == format!("{cue}es")
}

/// Drop a polite lead so "please open music studio" and "hey tia, open music
/// studio" are read as the same open as "open music studio". A trailing
/// "please" is not a lead, so "make the song more open please" stays a beat.
fn after_polite_lead(text: &str) -> &str {
    const LEADS: &[&str] = &[
        "please",
        "can you",
        "could you",
        "would you",
        "hey tia",
        "hi tia",
        "hey",
        "tia",
    ];
    let mut rest = text.trim();
    loop {
        let lower = rest.to_lowercase();
        let mut stripped = false;
        for lead in LEADS {
            if !lower.starts_with(lead) {
                continue;
            }
            let after = &lower[lead.len()..];
            let boundary = after
                .chars()
                .next()
                .map(|c| c.is_whitespace() || matches!(c, ',' | ':' | '!' | '.'))
                .unwrap_or(false);
            if !boundary {
                continue;
            }
            rest = rest[lead.len()..].trim_start_matches(|c: char| {
                c.is_whitespace() || matches!(c, ',' | ':' | '!' | '.')
            });
            stripped = true;
            break;
        }
        if !stripped {
            return rest;
        }
    }
}

/// The words after a leading open verb, when the sentence starts with one
/// after any polite lead. "restart" is not "start", and "more open" is not
/// an open command.
fn rest_after_open_verb(text: &str) -> Option<&str> {
    const VERBS: &[&str] = &[
        "open ",
        "launch ",
        "go to ",
        "take me to ",
        "start ",
        "switch to ",
        "show me ",
        "pull up ",
        "bring up ",
    ];
    let trimmed = after_polite_lead(text);
    let lower = trimmed.to_lowercase();
    for verb in VERBS {
        if lower.starts_with(verb) {
            let rest = trimmed[verb.len()..].trim();
            if !rest.is_empty() {
                return Some(rest);
            }
        }
    }
    None
}

/// A surface open may skip the beat parser only when the words after the open
/// verb are not themselves a beat. "open music studio" and "open my song" open.
/// "start a bright loop" and "switch to a brighter song" still save.
/// "open up the song" is a song change, not a surface open.
fn surface_open_without_a_beat(text: &str) -> bool {
    let Some(rest) = rest_after_open_verb(text) else {
        return false;
    };
    if rest.to_lowercase().starts_with("up ") {
        return false;
    }
    cues_for(text).is_some() && super::beat::parse(rest).is_none()
}

/// Find the workstation a phrase names. Used by the orchestrator's parameter
/// extraction ("open the **vst rack** and add reverb" → `vst_rack`), so it is
/// deliberately tolerant: an exact id, a label word, or a cue.
pub fn cues_for(phrase: &str) -> Option<String> {
    let p = phrase.to_lowercase();
    for ws in Workstation::all() {
        let spaced = ws.id().replace('_', " ");
        if cue_matches(&p, &spaced) || cue_matches(&p, ws.id()) {
            return Some(ws.id().to_string());
        }
    }
    for (ws, cues) in CUES {
        if cues.iter().any(|c| cue_matches(&p, c)) {
            return Some(ws.id().to_string());
        }
    }
    None
}

/// Which workstation a plain-language command belongs to.
pub fn route(command: &str) -> Option<Workstation> {
    let t = command.to_lowercase();
    for (ws, cues) in CUES {
        if cue_matches(&t, &ws.label().to_lowercase()) || cues.iter().any(|c| cue_matches(&t, c)) {
            return Some(ws.clone());
        }
    }
    None
}

/// The command an answered "open X" hands the front end.
#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct UiCommand {
    pub workstation: String,
    /// What was asked, so the front end can pre-fill rather than just open.
    pub argument: String,
}

pub fn open_command(command: &str) -> Option<UiCommand> {
    route(command).map(|ws| UiCommand {
        workstation: ws.id().to_string(),
        argument: command.to_string(),
    })
}

/// Every `open X` inside a model reply, so a model's prose can still drive the
/// UI (the recovered design's `parse_ui_commands(response) -> Vec<UICommand>`).
pub fn parse_ui_commands(reply: &str) -> Vec<UiCommand> {
    let mut out = Vec::new();
    let t = reply.to_lowercase();
    for marker in ["opening the ", "opening ", "switching to ", "i'll open the "] {
        let mut rest = t.as_str();
        while let Some(i) = rest.find(marker) {
            let after = &rest[i + marker.len()..];
            let phrase: String = after.chars().take(60).collect();
            if let Some(ws) = route(&phrase) {
                let cmd = UiCommand {
                    workstation: ws.id().to_string(),
                    argument: phrase.trim().to_string(),
                };
                if !out.iter().any(|c: &UiCommand| c.workstation == cmd.workstation) {
                    out.push(cmd);
                }
            }
            rest = &after[phrase.len()..];
            if rest.is_empty() {
                break;
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Open state
// ---------------------------------------------------------------------------

#[derive(CandidType, Deserialize, Clone, Debug, serde::Serialize)]
pub struct OpenState {
    pub principal: String,
    pub workstation: String,
    pub argument: String,
    pub since: u64,
}

fn state_key(principal: &str) -> String {
    format!("open:{principal}")
}

/// Close whatever was open and open `id`, if the caller may.
pub fn open_for(ctx: &RequestContext, id: &str, argument: &str) -> Result<OpenState, String> {
    let ws = Workstation::from_id(id).ok_or_else(|| format!("No workstation called {id}"))?;
    // The catalog is what the Software Center already shows. A tile whose
    // status is not `ready` must not claim to open, and this refusal must
    // not write the open state or bump the usage counter.
    let row = catalog()
        .into_iter()
        .find(|row| row.id == ws.id())
        .ok_or_else(|| format!("No workstation called {id}"))?;
    if row.status != "ready" {
        return Err(row.note);
    }
    if ctx.locked_out {
        return Err("Your account is paused, so I'm not opening surfaces right now.".to_string());
    }
    if let Some(cap) = ws.requires() {
        if !ctx.allowed.iter().any(|a| a == cap) {
            return Err(format!(
                "{} needs the {} capability — turn it on in Settings and I'll open it.",
                ws.label(),
                cap.replace('_', " ")
            ));
        }
    }
    let state = OpenState {
        principal: ctx.caller.to_text(),
        workstation: ws.id().to_string(),
        argument: argument.to_string(),
        since: crate::now(),
    };
    let json = serde_json::to_string(&state).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| {
        store::put(m, &state_key(&state.principal), &json);
        store::bump(m, &format!("usage:{}", ws.id()), 1);
    });
    Ok(state)
}

pub fn active(principal: &str) -> Option<OpenState> {
    with(|m| store::get(m, &state_key(principal)))
        .and_then(|j| serde_json::from_str(&j).ok())
}

pub fn close(principal: &str) {
    with(|m| store::del(m, &state_key(principal)));
}

/// How many times each surface has been opened — the number behind "which tools
/// does this user actually use".
pub fn usage() -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = with(|m| store::scan(m, "usage:"))
        .into_iter()
        .filter_map(|(k, v)| Some((k.trim_start_matches("usage:").to_string(), v.parse().ok()?)))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

/// The workstation intent, handled here so `process_message` can prove routing:
/// open the named surface and say so in Tia's voice.
/// Does this sentence name a surface (or the Software Center itself)? Naming one
/// is enough to be a workstation turn even when it is phrased as a question —
/// "can you control the software center?" was falling through to small talk.
pub fn names_surface(text: &str) -> bool {
    let t = text.to_lowercase();
    if t.contains("software center") || t.contains("workstation") {
        return true;
    }
    // Whole words only: "iceland" must not match the "land" in a label, and an id
    // like "text" must not match "context".
    let words: Vec<&str> = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    Workstation::all().iter().any(|w| {
        let label = w.label().to_lowercase();
        cue_matches(&t, &label) || words.contains(&w.id())
    })
}

/// "Where am I?" is a real question with a real answer: the surface last opened
/// for this caller. She had no idea before, which is half of why she felt lost.
pub fn is_location_question(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("where am i")
        || t.contains("where am i?")
        || t.contains("what tab")
        || t.contains("which tab")
        || t.contains("what page am i")
        || t.contains("where are we")
}

/// True when the sentence names a surface other than `only`. "open the game
/// station" was being eaten by the beat parser while the Music Studio was open.
pub fn names_other_than(text: &str, only: &str) -> bool {
    if !names_surface(text) {
        return false;
    }
    let t = text.to_lowercase();
    Workstation::all().iter().any(|w| {
        w.id() != only
            && (cue_matches(&t, &w.label().to_lowercase())
                || t.split(|c: char| !c.is_alphanumeric()).any(|x| x == w.id()))
    })
}

pub fn handle(ctx: &RequestContext, route: &Route, text: &str) -> Draft {
    let id = route
        .params
        .workstation
        .clone()
        .or_else(|| cues_for(text))
        .and_then(|p| {
            if Workstation::from_id(&p).is_some() {
                Some(p)
            } else {
                cues_for(&p)
            }
        });

    // The VST rack is the one surface that answers a command, not just "open":
    // "add reverb 40%" changes the saved chain here, and the command the front
    // end takes (`take_ui_command`) is what makes the same graph audible in the
    // tab. The saved state is the source of truth, so this works with no tab open
    // and survives a reload.
    if let Some(command) = command_from_text(text) {
        return match apply_command(&ctx.caller.to_text(), &command) {
            Ok(change) => {
                let _ = open_for(ctx, "vst_rack", text);
                Draft {
                    text: format!("{change} 💙"),
                    source: "vst_applied",
                }
            }
            Err(e) => Draft {
                text: e,
                source: "vst_refused",
            },
        };
    }

    // The beat language: "make a saturated filthy bassline over drum and bass
    // beats", "slower", "more hats". The patch is parsed and parked in
    // `beat.rs`; the Music Studio applies the numbers and saves the song, and her
    // line already names what she set.
    // A named surface wins over a beat patch: "open the game station" is not a
    // request to change the kit.
    if let Some(patch) = super::beat::parse(text)
        .filter(|_| !names_other_than(text, "music_studio"))
        .filter(|_| !surface_open_without_a_beat(text))
    {
        // Scripture may replace the reply and keep the screen. It must not
        // stop a real beat from being parked for the studio.
        let caller = ctx.caller.to_text();
        if patch.bare && !super::beat::studio_open(&caller) {
            return Draft {
                text: "There's no beat open to change yet — open the Music Studio and say that again. 💙"
                    .to_string(),
                source: "beat_idle",
            };
        }
        match super::beat::apply_text(&caller, text) {
            Ok(Some(line)) => {
                let _ = open_for(ctx, "vst_rack", text);
                return Draft {
                    text: line,
                    source: "beat_applied",
                };
            }
            // Not a beat instruction after all: ordinary routing takes it.
            Ok(None) => {}
            Err(e) => {
                return Draft {
                    text: e,
                    source: "beat_refused",
                }
            }
        }
    }

    if is_location_question(text) {
        let caller = ctx.caller.to_text();
        let here = active(&caller)
            .and_then(|s| Workstation::from_id(&s.workstation))
            .map(|w| w.label().to_string())
            .unwrap_or_else(|| "Chat".to_string());
        return Draft {
            text: format!("You're in the {here}. Say 'open the software center' and I'll show you the ten. 💙"),
            source: "workstations:location",
        };
    }

    let Some(id) = id else {
        return Draft {
            text: "The Software Center has ten: Music Studio, Excel, PDF Tools, Image Editor, Vector Generator, Notes, Drawing, Task Manager, Calendar, Game Station. Which one? 💙"
                .to_string(),
            source: "workstations:unknown",
        };
    };

    match open_for(ctx, &id, text) {
        Ok(_state) => {
            let ws = Workstation::from_id(&id).expect("checked");
            let extra = if id == "browser" {
                " Tabs are yours to drive — tell me a page and I'll pull it up."
            } else {
                ""
            };
            Draft {
                text: format!("{} is open.{} 💙", ws.label(), extra),
                source: "workstations:opened",
            }
        }
        Err(e) => Draft {
            text: e,
            source: "workstations:gated",
        },
    }
}

// ---------------------------------------------------------------------------
// The VST rack: the chain and the presets, saved per principal
// ---------------------------------------------------------------------------
//
// The rack is a real WebAudio graph in the tab (`frontend/src/lib/audioRack.js`),
// but the chain itself is the user's state, so it lives here: a reload, another
// machine, and Tia changing it by message all read the same document.
// `save_vst` validates every node (known effect, known numeric params, clamped
// ranges) so a hand-edited or outdated payload cannot reach the tab, and
// `apply_command` mutates the same document so "add reverb 40%" is still true
// after a refresh.

/// The effects the rack can build, in the order the UI lists them. Each id is a
/// real node graph in the front end; `vst_effects_match_the_front_end` keeps the
/// two tables honest.
pub const VST_EFFECTS: [&str; 6] = ["reverb", "delay", "distortion", "eq", "compressor", "filter"];

const MAX_CHAIN: usize = 16;
const MAX_PRESETS: usize = 24;
const MAX_PRESET_NAME: usize = 40;
const MAX_STATE_BYTES: usize = 16 * 1024;

fn vst_key(principal: &str) -> String {
    format!("vst:{principal}")
}

/// The beat patch waiting to be applied by the Music Studio. Parked here (same
/// map, different key) so a sentence changes the song with no tab open, and the
/// tab finds it on open instead of Tia's line being a promise.
fn pending_key(principal: &str) -> String {
    format!("beat:pending:{principal}")
}

pub fn put_pending_patch(principal: &str, json: &str) {
    with(|m| store::put(m, &pending_key(principal), json));
}

pub fn pending_patch(principal: &str) -> Option<String> {
    with(|m| store::get(m, &pending_key(principal)))
}

fn effect_label(id: &str) -> &'static str {
    match id {
        "reverb" => "Reverb",
        "delay" => "Delay",
        "distortion" => "Distortion",
        "eq" => "EQ",
        "compressor" => "Compressor",
        "filter" => "Filter",
        _ => "Effect",
    }
}

/// The parameter set a freshly added effect starts with. Kept equal to
/// `EFFECT_DEFS` in the front end's `audioRack.js`.
fn effect_defaults(id: &str) -> serde_json::Value {
    match id {
        "reverb" => serde_json::json!({"mix": 50.0, "time": 2.0, "decay": 2.0}),
        "delay" => serde_json::json!({"mix": 50.0, "time": 0.5, "feedback": 30.0}),
        "distortion" => serde_json::json!({"amount": 50.0, "level": 50.0}),
        "eq" => serde_json::json!({"low": 0.0, "mid": 0.0, "high": 0.0}),
        "compressor" => serde_json::json!({"threshold": -24.0, "ratio": 12.0, "attack": 3.0, "release": 250.0}),
        "filter" => serde_json::json!({"frequency": 1000.0, "resonance": 1.0}),
        _ => serde_json::json!({}),
    }
}

/// The clamp for one parameter. Anything outside it is pulled to the edge, so a
/// tab bug can never ask a node for a value the browser rejects.
fn param_bounds(id: &str, param: &str) -> Option<(f64, f64)> {
    match (id, param) {
        ("reverb", "mix") => Some((0.0, 100.0)),
        ("reverb", "time") => Some((0.1, 8.0)),
        ("reverb", "decay") => Some((0.1, 6.0)),
        ("delay", "mix") => Some((0.0, 100.0)),
        ("delay", "time") => Some((0.01, 2.0)),
        ("delay", "feedback") => Some((0.0, 90.0)),
        ("distortion", "amount") => Some((0.0, 100.0)),
        ("distortion", "level") => Some((0.0, 100.0)),
        ("eq", "low") => Some((-24.0, 24.0)),
        ("eq", "mid") => Some((-24.0, 24.0)),
        ("eq", "high") => Some((-24.0, 24.0)),
        ("compressor", "threshold") => Some((-60.0, 0.0)),
        ("compressor", "ratio") => Some((1.0, 20.0)),
        ("compressor", "attack") => Some((0.0, 100.0)),
        ("compressor", "release") => Some((10.0, 1000.0)),
        ("filter", "frequency") => Some((20.0, 20000.0)),
        ("filter", "resonance") => Some((0.1, 20.0)),
        _ => None,
    }
}

fn normalize_chain(chain: &serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let arr = chain
        .as_array()
        .ok_or_else(|| "The chain has to be a list of effects.".to_string())?;
    if arr.len() > MAX_CHAIN {
        return Err(format!("A rack holds at most {MAX_CHAIN} effects."));
    }
    let mut out = Vec::with_capacity(arr.len());
    for node in arr {
        let obj = node
            .as_object()
            .ok_or_else(|| "Each effect has to be an object.".to_string())?;
        let id = obj.get("effect").and_then(|v| v.as_str()).unwrap_or("");
        if !VST_EFFECTS.contains(&id) {
            return Err(format!("I don't have an effect called \"{id}\"."));
        }
        let enabled = obj.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
        let mut params = serde_json::Map::new();
        if let Some(defaults) = effect_defaults(id).as_object() {
            for (k, v) in defaults {
                params.insert(k.clone(), v.clone());
            }
        }
        if let Some(given) = obj.get("params").and_then(|v| v.as_object()) {
            for (k, v) in given {
                let (Some(value), Some((lo, hi))) = (v.as_f64(), param_bounds(id, k)) else {
                    continue;
                };
                if !value.is_finite() {
                    continue;
                }
                params.insert(k.clone(), serde_json::json!(value.clamp(lo, hi)));
            }
        }
        let mut clean = serde_json::Map::new();
        clean.insert("effect".into(), serde_json::json!(id));
        clean.insert("enabled".into(), serde_json::json!(enabled));
        clean.insert("params".into(), serde_json::Value::Object(params));
        out.push(serde_json::Value::Object(clean));
    }
    Ok(out)
}

fn normalize_state(value: &serde_json::Value) -> Result<serde_json::Value, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| "The rack state has to be an object.".to_string())?;
    let empty = serde_json::json!([]);
    let chain = normalize_chain(obj.get("chain").unwrap_or(&empty))?;
    let given = obj
        .get("presets")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if given.len() > MAX_PRESETS {
        return Err(format!("The rack holds at most {MAX_PRESETS} presets."));
    }
    let mut presets = Vec::with_capacity(given.len());
    for preset in given {
        let p = preset
            .as_object()
            .ok_or_else(|| "Each preset needs a name and a chain.".to_string())?;
        let name = p
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if name.is_empty() || name.chars().count() > MAX_PRESET_NAME {
            return Err(format!(
                "A preset name has to be 1–{MAX_PRESET_NAME} characters."
            ));
        }
        let chain = normalize_chain(p.get("chain").unwrap_or(&empty))?;
        presets.push(serde_json::json!({"name": name, "chain": chain}));
    }
    let song = match obj.get("song") {
        Some(song) => normalize_song(song).unwrap_or_else(empty_song),
        None => empty_song(),
    };
    Ok(serde_json::json!({
        "chain": chain,
        "presets": presets,
        "song": song,
        "updated_at": crate::now(),
    }))
}

/// The beat tracks the Music Studio plays, in the order the tab draws them.
/// The canister does not make any sound — the pattern, the voices and the
/// adjective table live in the tab (`frontend/src/lib/beatLab.js`) — but the song
/// is the user's, so it is saved here, clamped, and every tab reads the same one.
pub const BEAT_TRACKS: [&str; 5] = ["kick", "snare", "hat", "bass", "lead"];
const BEAT_STEPS: usize = 16;

fn track_defaults(id: &str) -> serde_json::Value {
    match id {
        "kick" => serde_json::json!({"volume": 85, "tune": 50, "decay": 28, "tone": 60, "drive": 30}),
        "snare" => serde_json::json!({"volume": 70, "tune": 50, "decay": 36, "tone": 62, "drive": 22}),
        "hat" => serde_json::json!({"volume": 46, "tune": 55, "decay": 16, "tone": 70, "drive": 12}),
        "bass" => serde_json::json!({"volume": 78, "tune": 45, "decay": 55, "tone": 45, "drive": 24}),
        _ => serde_json::json!({"volume": 55, "tune": 55, "decay": 35, "tone": 55, "drive": 15}),
    }
}

fn clamp0_100(v: Option<&serde_json::Value>, default: f64) -> f64 {
    v.and_then(|v| v.as_f64())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
        .clamp(0.0, 100.0)
        .round()
}

fn steps_of(value: Option<&serde_json::Value>) -> Vec<u8> {
    let mut steps = vec![0u8; BEAT_STEPS];
    if let Some(arr) = value.and_then(|v| v.as_array()) {
        for (i, cell) in arr.iter().take(BEAT_STEPS).enumerate() {
            let on = cell.as_bool().unwrap_or_else(|| cell.as_f64().unwrap_or(0.0) > 0.5);
            steps[i] = u8::from(on);
        }
    }
    steps
}

fn notes_of(value: Option<&serde_json::Value>) -> Vec<i32> {
    let mut notes = vec![0i32; BEAT_STEPS];
    if let Some(arr) = value.and_then(|v| v.as_array()) {
        for (i, note) in arr.iter().take(BEAT_STEPS).enumerate() {
            notes[i] = note.as_i64().unwrap_or(0).clamp(-24, 24) as i32;
        }
    }
    notes
}

/// A song, clamped. `None` when it is not an object at all — the callers then
/// keep whatever was stored rather than wiping the beat with a bad payload.
pub fn normalize_song(value: &serde_json::Value) -> Option<serde_json::Value> {
    let obj = value.as_object()?;
    let genre = obj
        .get("genre")
        .and_then(|v| v.as_str())
        .unwrap_or("empty")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(32)
        .collect::<String>();
    let tempo = obj
        .get("tempo")
        .and_then(|v| v.as_f64())
        .filter(|v| v.is_finite())
        .unwrap_or(120.0)
        .clamp(40.0, 220.0)
        .round();
    let swing = obj
        .get("swing")
        .and_then(|v| v.as_f64())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .clamp(0.0, 45.0)
        .round();
    let root = obj
        .get("root")
        .and_then(|v| v.as_i64())
        .unwrap_or(33)
        .clamp(24, 60);
    let seed = obj.get("seed").and_then(|v| v.as_u64()).unwrap_or(1);

    let given = obj.get("tracks").and_then(|v| v.as_object());
    let mut tracks = serde_json::Map::new();
    for id in BEAT_TRACKS {
        let defaults = track_defaults(id);
        let t = given.and_then(|g| g.get(id));
        let mut track = serde_json::Map::new();
        track.insert("steps".into(), serde_json::json!(steps_of(t.and_then(|t| t.get("steps")))));
        for param in ["volume", "tune", "decay", "tone", "drive"] {
            let default = defaults[param].as_f64().unwrap_or(50.0);
            track.insert(
                param.into(),
                serde_json::json!(clamp0_100(t.and_then(|t| t.get(param)), default)),
            );
        }
        if id == "bass" || id == "lead" {
            track.insert("notes".into(), serde_json::json!(notes_of(t.and_then(|t| t.get("notes")))));
        }
        tracks.insert(id.to_string(), serde_json::Value::Object(track));
    }

    Some(serde_json::json!({
        "genre": genre,
        "label": obj.get("label").and_then(|v| v.as_str()).unwrap_or("").chars().take(40).collect::<String>(),
        "tempo": tempo,
        "swing": swing,
        "root": root,
        "seed": seed,
        "tracks": tracks,
        "updated_at": crate::now(),
    }))
}

/// An empty song — a grid you can draw on before picking a genre.
pub fn empty_song() -> serde_json::Value {
    normalize_song(&serde_json::json!({"genre": "empty", "tempo": 120}))
        .unwrap_or_else(|| serde_json::json!({"genre": "empty", "tempo": 120, "tracks": {}}))
}

/// The rack as the tab reads it: always valid, empty before the first save.
pub fn vst_state(principal: &str) -> serde_json::Value {
    let mut state = with(|m| store::get(m, &vst_key(principal)))
        .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
        .filter(|v| v.get("chain").is_some())
        .unwrap_or_else(|| {
            serde_json::json!({
                "chain": [],
                "presets": [],
                "song": empty_song(),
                "updated_at": 0,
            })
        });
    // A document saved before beats existed still has to answer with a song.
    if state.get("song").and_then(|s| s.get("tracks")).is_none() {
        state["song"] = empty_song();
    }
    state
}

/// Persist a chain and its presets. Returns the normalized document the tab
/// should adopt (defaults filled, values clamped, `updated_at` set).
pub fn save_vst(principal: &str, json: &str) -> Result<String, String> {
    if json.len() > MAX_STATE_BYTES {
        return Err("That rack is too large to save.".to_string());
    }
    let mut value: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "That is not valid rack JSON.".to_string())?;
    // A payload from before beats existed has no song: keep the one we have
    // rather than wiping the beat because a slider moved.
    if value.get("song").is_none() {
        value["song"] = vst_state(principal).get("song").cloned().unwrap_or(empty_song());
    }
    let normalized = normalize_state(&value)?;
    let out = serde_json::to_string(&normalized)
        .map_err(|e| format!("Could not encode the rack: {e}"))?;
    with(|m| store::put(m, &vst_key(principal), &out));
    Ok(out)
}

/// Cues a plain-language command uses for each effect, most specific first.
const EFFECT_CUES: &[(&str, &[&str])] = &[
    ("reverb", &["reverb", "reverberation", "room sound", "hall"]),
    ("delay", &["delay", "echo"]),
    ("distortion", &["distortion", "distort", "overdrive", "fuzz"]),
    ("compressor", &["compressor", "compression", "compress"]),
    ("eq", &["equalizer", "equaliser", "eq"]),
    ("filter", &["lowpass", "low-pass", "highpass", "high-pass", "filter"]),
];

fn effect_in(text: &str) -> Option<&'static str> {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    EFFECT_CUES
        .iter()
        .find(|(_, cues)| {
            cues.iter().any(|c| {
                if c.len() <= 3 {
                    // "eq" is short enough to hide inside other words ("request",
                    // "equal"); a two-letter cue only counts as a whole word.
                    words.contains(c)
                } else {
                    text.contains(c)
                }
            })
        })
        .map(|(id, _)| *id)
}

/// A percentage in the message ("40%", "40 percent") — what a mix request means.
fn percent_in(text: &str) -> Option<f64> {
    fn number_before(head: &str) -> Option<f64> {
        let digits: String = head
            .chars()
            .rev()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        digits.parse::<f64>().ok().map(|v| v.clamp(0.0, 100.0))
    }
    let lower = text.to_lowercase();
    let mut from = 0;
    while let Some(pos) = lower[from..].find('%').map(|p| p + from) {
        if let Some(v) = number_before(&lower[..pos]) {
            return Some(v);
        }
        from = pos + 1;
    }
    lower
        .find("percent")
        .and_then(|pos| number_before(&lower[..pos]))
}

/// The name after "preset", if the message gives one.
fn preset_name_in(text: &str, lower: &str) -> Option<String> {
    // `lower` is the same text lowercased; the offsets line up because every cue
    // this parser keys on is ASCII, which keeps the name's own capitals.
    let i = lower.find("preset")?;
    let rest = text[i + "preset".len()..]
        .trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == '-' || c == '"');
    let rest = rest.trim_start_matches("named ").trim_start_matches("called ");
    let rest = rest.trim_matches(|c: char| c == '"' || c == '\'');
    let name: String = rest
        .chars()
        .take(MAX_PRESET_NAME)
        .take_while(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    let name = name.trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// A plain-language VST command, as the string the tab acts on:
/// `vst:add:reverb:40`, `vst:remove:delay`, `vst:bypass:eq:on`,
/// `vst:mix:reverb:30`, `vst:set:filter:frequency:800`, `vst:clear`,
/// `vst:savepreset:<name>`, `vst:loadpreset:<name>`.
pub fn command_from_text(text: &str) -> Option<String> {
    let t = text.to_lowercase();
    let percent = percent_in(&t);

    if (t.contains("clear") || t.contains("empty") || t.contains("reset") || t.contains("wipe"))
        && (t.contains("rack") || t.contains("chain") || t.contains("effects"))
    {
        return Some("vst:clear".to_string());
    }

    if t.contains("preset") {
        if let Some(name) = preset_name_in(text, &t) {
            if t.contains("save") || t.contains("store") || t.contains("capture") {
                return Some(format!("vst:savepreset:{name}"));
            }
            if t.contains("load")
                || t.contains("recall")
                || t.contains("use")
                || t.contains("bring back")
                || t.contains("switch to")
            {
                return Some(format!("vst:loadpreset:{name}"));
            }
        }
    }

    let effect = effect_in(&t)?;

    if t.contains("remove")
        || t.contains("delete")
        || t.contains("take out")
        || t.contains("take off")
        || t.contains("get rid")
        || t.contains("drop")
    {
        return Some(format!("vst:remove:{effect}"));
    }
    if t.contains("bypass") || t.contains("turn off") || t.contains("switch off") || t.contains("disable")
    {
        return Some(format!("vst:bypass:{effect}:on"));
    }
    if t.contains("turn on") || t.contains("switch on") || t.contains("enable") || t.contains("unbypass")
    {
        return Some(format!("vst:bypass:{effect}:off"));
    }
    // "set the filter to 800 Hz" — a named parameter beats a bare percentage.
    for param in ["frequency", "feedback", "threshold", "ratio", "resonance"] {
        if t.contains(param) {
            let after = &t[t.find(param).unwrap() + param.len()..];
            let digits: String = after
                .chars()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            if let Ok(v) = digits.parse::<f64>() {
                return Some(format!("vst:set:{effect}:{param}:{v}"));
            }
        }
    }
    if t.contains("add")
        || t.contains("insert")
        || t.contains("put")
        || t.contains("throw in")
        || t.contains("give me")
        || t.contains("apply")
    {
        return Some(match percent {
            Some(p) => format!("vst:add:{effect}:{p}"),
            None => format!("vst:add:{effect}"),
        });
    }
    if let Some(p) = percent {
        if t.contains("set") || t.contains("make") || t.contains("more") || t.contains("less") {
            return Some(format!("vst:mix:{effect}:{p}"));
        }
    }
    None
}

fn chain_label(chain: &[serde_json::Value]) -> String {
    if chain.is_empty() {
        return "the rack is empty".to_string();
    }
    chain
        .iter()
        .map(|n| effect_label(n.get("effect").and_then(|v| v.as_str()).unwrap_or("")))
        .collect::<Vec<_>>()
        .join(" → ")
}

fn unit_for(id: &str, param: &str) -> &'static str {
    match (id, param) {
        ("eq", _) => " dB",
        ("filter", "frequency") | ("delay", "time") | ("reverb", "time") => " Hz",
        ("compressor", "attack") | ("compressor", "release") => " ms",
        ("distortion", "amount") | ("distortion", "level") => "%",
        _ => "%",
    }
}

/// Apply one `vst:` command to the caller's saved rack and describe what
/// changed, in words Tia can say. The description is the reply's second half.
pub fn apply_to_state(
    mut state: serde_json::Value,
    command: &str,
) -> Result<(serde_json::Value, String), String> {
    let parts: Vec<&str> = command.split(':').collect();
    let op = *parts.get(1).unwrap_or(&"");
    let mut chain: Vec<serde_json::Value> = state
        .get("chain")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    fn describe_add(id: &str, mix: Option<f64>, chain: &[serde_json::Value]) -> String {
        let at = mix.map(|m| format!(" at {m:.0}% mix")).unwrap_or_default();
        format!(
            "{}{at} is in — chain is now {}.",
            effect_label(id),
            chain_label(chain)
        )
    }

    let summary = match op {
        "add" => {
            let id = *parts.get(2).unwrap_or(&"");
            if !VST_EFFECTS.contains(&id) {
                return Err(format!("I don't have an effect called \"{id}\"."));
            }
            if chain.len() >= MAX_CHAIN {
                return Err(format!("The rack is full at {MAX_CHAIN} effects."));
            }
            let mix = parts.get(3).and_then(|p| p.parse::<f64>().ok());
            let mut params = serde_json::json!({});
            if let Some(m) = mix {
                // A percentage is a mix on everything that has one; distortion
                // calls it `amount`, and its `level` stays at default.
                let key = if id == "distortion" { "amount" } else { "mix" };
                params = serde_json::json!({ key: m });
            }
            let node = serde_json::json!({"effect": id, "enabled": true, "params": params});
            let mut clean = normalize_chain(&serde_json::json!([node]))?;
            chain.append(&mut clean);
            let text = describe_add(id, mix, &chain);
            text
        }
        "remove" => {
            let id = *parts.get(2).unwrap_or(&"");
            let Some(idx) = chain
                .iter()
                .position(|n| n.get("effect").and_then(|v| v.as_str()) == Some(id))
            else {
                return Err(format!("There's no {} on the rack to remove.", effect_label(id)));
            };
            chain.remove(idx);
            format!("{} is gone. Chain is now {}.", effect_label(id), chain_label(&chain))
        }
        "bypass" => {
            let id = *parts.get(2).unwrap_or(&"");
            let on = parts.get(3).map(|p| *p != "off").unwrap_or(true);
            let Some(node) = chain
                .iter_mut()
                .find(|n| n.get("effect").and_then(|v| v.as_str()) == Some(id))
            else {
                return Err(format!("There's no {} on the rack to switch.", effect_label(id)));
            };
            node["enabled"] = serde_json::json!(!on);
            if on {
                format!("{} is bypassed. Chain: {}.", effect_label(id), chain_label(&chain))
            } else {
                format!("{} is back on. Chain: {}.", effect_label(id), chain_label(&chain))
            }
        }
        "mix" => {
            let id = *parts.get(2).unwrap_or(&"");
            let value: f64 = parts
                .get(3)
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| "Tell me what percentage you want.".to_string())?;
            let key = if id == "distortion" { "amount" } else { "mix" };
            if let Some(node) = chain
                .iter_mut()
                .find(|n| n.get("effect").and_then(|v| v.as_str()) == Some(id))
            {
                node["params"][key] = serde_json::json!(value);
                format!(
                    "{} is at {value:.0}% {key}. Chain: {}.",
                    effect_label(id),
                    chain_label(&chain)
                )
            } else {
                if chain.len() >= MAX_CHAIN {
                    return Err(format!("The rack is full at {MAX_CHAIN} effects."));
                }
                let node = serde_json::json!({"effect": id, "enabled": true, "params": { key: value }});
                let mut clean = normalize_chain(&serde_json::json!([node]))?;
                chain.append(&mut clean);
                let text = describe_add(id, Some(value), &chain);
                text
            }
        }
        "set" => {
            let id = *parts.get(2).unwrap_or(&"");
            let param = *parts.get(3).unwrap_or(&"");
            let value: f64 = parts
                .get(4)
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| "Tell me what value you want.".to_string())?;
            let Some(node) = chain
                .iter_mut()
                .find(|n| n.get("effect").and_then(|v| v.as_str()) == Some(id))
            else {
                return Err(format!("There's no {} on the rack to set.", effect_label(id)));
            };
            if param_bounds(id, param).is_none() {
                return Err(format!("{} has no {param} control.", effect_label(id)));
            }
            node["params"][param] = serde_json::json!(value);
            format!(
                "{} {param} is at {value:.0}{}. Chain: {}.",
                effect_label(id),
                unit_for(id, param),
                chain_label(&chain)
            )
        }
        "clear" => {
            chain.clear();
            "Rack cleared — every effect off the chain.".to_string()
        }
        "savepreset" => {
            let name = parts[2..].join(":");
            let name = name.trim();
            if name.is_empty() || name.chars().count() > MAX_PRESET_NAME {
                return Err("Give the preset a name I can keep.".to_string());
            }
            if chain.is_empty() {
                return Err("There is nothing on the rack to save yet.".to_string());
            }
            let mut presets = state
                .get("presets")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let entry = serde_json::json!({"name": name, "chain": chain});
            match presets
                .iter()
                .position(|p| p.get("name").and_then(|v| v.as_str()) == Some(name))
            {
                Some(i) => presets[i] = entry,
                None => {
                    if presets.len() >= MAX_PRESETS {
                        return Err(format!("I already keep {MAX_PRESETS} presets — delete one first."));
                    }
                    presets.push(entry);
                }
            }
            state["presets"] = serde_json::Value::Array(presets);
            return Ok((
                state,
                format!("Saved \"{name}\" as a preset. Say \"load preset {name}\" to bring it back."),
            ));
        }
        "loadpreset" => {
            let name = parts[2..].join(":");
            let name = name.trim();
            let presets = state
                .get("presets")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let Some(preset) = presets
                .iter()
                .find(|p| p.get("name").and_then(|v| v.as_str()) == Some(name))
            else {
                return Err(format!("I don't have a preset called \"{name}\"."));
            };
            chain = preset
                .get("chain")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            format!("Preset \"{name}\" loaded — chain is {}.", chain_label(&chain))
        }
        _ => return Err("That rack command is not one I know.".to_string()),
    };

    state["chain"] = serde_json::Value::Array(chain);
    Ok((state, summary))
}

/// Apply a command to the caller's saved rack and keep the result.
pub fn apply_command(principal: &str, command: &str) -> Result<String, String> {
    let (state, summary) = apply_to_state(vst_state(principal), command)?;
    save_vst(principal, &state.to_string())?;
    Ok(summary)
}

// ---------------------------------------------------------------------------
// Notes (Software Center #6)
// ---------------------------------------------------------------------------
//
// The spec's Notes workstation used to be a placeholder. These are the user's own
// notes in the same WORKSTATIONS map, per principal, so they survive a reload and
// a second tab; the body is capped so one note cannot fill the canister.

#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub updated_at: u64,
}

pub const MAX_NOTE_CHARS: usize = 20_000;
pub const MAX_NOTES: usize = 200;

fn note_key(principal: &str, id: &str) -> String {
    format!("note:{principal}:{id}")
}

fn notes_prefix(principal: &str) -> String {
    format!("note:{principal}:")
}

pub fn notes(principal: &str) -> Vec<Note> {
    let mut out: Vec<Note> = with(|m| store::scan(m, &notes_prefix(principal)))
        .into_iter()
        .filter(|(k, _)| !k.ends_with(":counter"))
        .filter_map(|(_, v)| serde_json::from_str::<Note>(&v).ok())
        .collect();
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    out
}

pub fn save_note(principal: &str, id: &str, title: &str, body: &str) -> Result<Note, String> {
    if body.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("A note is limited to {MAX_NOTE_CHARS} characters."));
    }
    let id = id.trim();
    let mut existing = notes(principal);
    if id.is_empty() && existing.len() >= MAX_NOTES {
        return Err(format!("You have {MAX_NOTES} notes — delete one first."));
    }
    let id = if id.is_empty() {
        let counter = format!("note:{principal}:counter");
        with(|m| store::next_id(m, &counter)).to_string()
    } else {
        // Editing keeps the note's place in the list.
        existing.retain(|n| n.id != id);
        id.to_string()
    };
    let note = Note {
        id: id.clone(),
        title: if title.trim().is_empty() {
            body.lines().next().unwrap_or("Untitled").chars().take(60).collect()
        } else {
            title.trim().chars().take(120).collect()
        },
        body: body.to_string(),
        updated_at: crate::get_current_time(),
    };
    let json = serde_json::to_string(&note).map_err(|e| format!("Could not encode the note: {e}"))?;
    with(|m| store::put(m, &note_key(principal, &note.id), &json));
    Ok(note)
}

pub fn delete_note(principal: &str, id: &str) -> Result<(), String> {
    let existed = with(|m| {
        let had = store::get(m, &note_key(principal, id)).is_some();
        store::del(m, &note_key(principal, id));
        had
    });
    if existed {
        Ok(())
    } else {
        Err("I don't have a note with that id.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naming_a_surface_is_enough_even_as_a_question() {
        // The one Brent hit: asked as a question, it fell through to small talk.
        assert!(names_surface("can you control the software center?"));
        assert!(is_location_question("where am I right now"));
        assert!(names_surface("take me to the music studio"));
        assert!(names_surface("open the game station"));
        assert!(!names_surface("what is the capital of iceland"));
        assert!(!is_location_question("what is the capital of iceland"));
    }

    #[test]
    fn horchata_does_not_name_chat() {
        // "chat" sits inside "horchata". A kit ask must not open Chat.
        assert!(!names_surface("make it horchata now"));
        assert!(!names_other_than("make it horchata now", "music_studio"));
        assert_eq!(cues_for("make it horchata now"), None);
        assert_eq!(route("make it horchata now"), None);
        assert!(names_surface("open chat"));
        assert_eq!(cues_for("chat").as_deref(), Some("chat"));
        assert_eq!(route("switch to chat").map(|w| w.id().to_string()).as_deref(), Some("chat"));
    }

    #[test]
    fn short_cues_do_not_match_inside_ordinary_words() {
        // "tab" is not "table", and "eq" is not "equipment". A cue has to be
        // its own word, not a prefix or a substring of a longer one.
        assert_eq!(cues_for("put it on the table"), None);
        assert_eq!(route("put it on the table"), None);
        assert!(!names_surface("put it on the table"));
        assert_eq!(cues_for("check the equipment list"), None);
        assert_eq!(route("the equipment is ready"), None);
        assert!(!names_surface("check the equipment list"));
        assert_eq!(cues_for("open a new tab").as_deref(), Some("browser"));
        assert_eq!(cues_for("turn up the eq").as_deref(), Some("music_studio"));
        assert_eq!(route("open the notes app").map(|w| w.id().to_string()).as_deref(), Some("notes"));
        // "tab" sits inside "stable", and "eq" sits inside "request".
        assert_eq!(cues_for("put it in the stable"), None);
        assert_eq!(cues_for("what does request mean"), None);
        assert!(!names_surface("put it in the stable"));
    }

    #[test]
    fn ordinary_opens_still_name_their_surface() {
        // These opens matched before this PR. A regular plural of the cue, or
        // `https` for the `http` cue, still names the surface.
        assert_eq!(cues_for("my events").as_deref(), Some("calendar"));
        assert_eq!(cues_for("my photos").as_deref(), Some("image"));
        assert_eq!(cues_for("my todos").as_deref(), Some("tasks"));
        assert_eq!(cues_for("my to-dos").as_deref(), Some("tasks"));
        assert_eq!(cues_for("my presets").as_deref(), Some("music_studio"));
        assert_eq!(cues_for("https://example.com").as_deref(), Some("browser"));
        assert_eq!(
            route("open my events").map(|w| w.id().to_string()).as_deref(),
            Some("calendar")
        );
        assert_eq!(
            route("show me my photos").map(|w| w.id().to_string()).as_deref(),
            Some("image")
        );
        assert_eq!(
            route("open my todos").map(|w| w.id().to_string()).as_deref(),
            Some("tasks")
        );
        assert_eq!(
            route("open my to-dos").map(|w| w.id().to_string()).as_deref(),
            Some("tasks")
        );
        assert_eq!(
            route("show me my presets").map(|w| w.id().to_string()).as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            route("open https://example.com").map(|w| w.id().to_string()).as_deref(),
            Some("browser")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my events")
                .params
                .workstation
                .as_deref(),
            Some("calendar")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("show me my photos")
                .params
                .workstation
                .as_deref(),
            Some("image")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my todos")
                .params
                .workstation
                .as_deref(),
            Some("tasks")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my to-dos")
                .params
                .workstation
                .as_deref(),
            Some("tasks")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("show me my presets")
                .params
                .workstation
                .as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open https://example.com")
                .params
                .workstation
                .as_deref(),
            Some("browser")
        );
        assert_eq!(
            route("open my notebook").map(|w| w.id().to_string()).as_deref(),
            Some("notes")
        );
        assert_eq!(
            route("open the mixer").map(|w| w.id().to_string()).as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            route("open my mixes").map(|w| w.id().to_string()).as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            route("open my sketches").map(|w| w.id().to_string()).as_deref(),
            Some("drawing")
        );
        assert_eq!(
            route("open sketchpad").map(|w| w.id().to_string()).as_deref(),
            Some("drawing")
        );
        assert_eq!(
            route("open sketchbook").map(|w| w.id().to_string()).as_deref(),
            Some("drawing")
        );
        assert_eq!(
            route("open the webpage").map(|w| w.id().to_string()).as_deref(),
            Some("browser")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my notebook")
                .params
                .workstation
                .as_deref(),
            Some("notes")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open the mixer")
                .params
                .workstation
                .as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my mixes")
                .params
                .workstation
                .as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open my sketches")
                .params
                .workstation
                .as_deref(),
            Some("drawing")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open sketchpad")
                .params
                .workstation
                .as_deref(),
            Some("drawing")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open sketchbook")
                .params
                .workstation
                .as_deref(),
            Some("drawing")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open the webpage")
                .params
                .workstation
                .as_deref(),
            Some("browser")
        );
    }

    #[test]
    fn ordinary_show_me_questions_do_not_open_a_surface() {
        // "to-do" used to split into "to" and "do", so a how-to question named
        // Task Manager. "moves" and "tabs" are not the Files or Browser cues.
        for phrase in [
            "show me how to do a backflip",
            "show me some dance moves",
            "show me the guitar tabs",
        ] {
            assert_eq!(cues_for(phrase), None, "{phrase}");
            assert_eq!(route(phrase), None, "{phrase}");
            assert_eq!(
                crate::modules::orchestrator::classify(phrase)
                    .params
                    .workstation
                    .as_deref(),
                None,
                "{phrase}"
            );
        }
        assert_eq!(cues_for("my to-do list").as_deref(), Some("tasks"));
        assert_eq!(
            route("open my to-do list").map(|w| w.id().to_string()).as_deref(),
            Some("tasks")
        );
        assert_eq!(cues_for("open my notes").as_deref(), Some("notes"));
        assert_eq!(
            route("open my notes").map(|w| w.id().to_string()).as_deref(),
            Some("notes")
        );
    }

    #[test]
    fn todo_opens_still_name_task_manager() {
        for phrase in ["show me my todos", "go to my todo list", "open my todos"] {
            assert_eq!(cues_for(phrase).as_deref(), Some("tasks"), "{phrase}");
            assert_eq!(
                route(phrase).map(|w| w.id().to_string()).as_deref(),
                Some("tasks"),
                "{phrase}"
            );
            assert_eq!(
                crate::modules::orchestrator::classify(phrase)
                    .params
                    .workstation
                    .as_deref(),
                Some("tasks"),
                "{phrase}"
            );
        }
    }

    #[test]
    fn hyphenated_surface_names_still_name_their_surface() {
        // A hyphen joins two words. It is not a longer ordinary word, so
        // `web-browser` still names Browser and `photo-album` still names
        // Image Editor. `to-do` stays one word, so a how-to question does not.
        let cases = [
            ("open the web-browser", "browser"),
            ("open my photo-album", "image"),
            ("open the photo-editor", "image"),
            ("open the task-manager", "tasks"),
        ];
        for (phrase, surface) in cases {
            assert_eq!(cues_for(phrase).as_deref(), Some(surface), "{phrase}");
            assert_eq!(
                route(phrase).map(|w| w.id().to_string()).as_deref(),
                Some(surface),
                "{phrase}"
            );
            assert_eq!(
                crate::modules::orchestrator::classify(phrase)
                    .params
                    .workstation
                    .as_deref(),
                Some(surface),
                "{phrase}"
            );
        }
    }

    #[test]
    fn base_compound_opens_still_name_their_surface() {
        // These compounds matched on the base branch by substring. Whole-word
        // cues keep that open without matching the shorter cue inside them.
        assert_eq!(cues_for("remixes").as_deref(), Some("music_studio"));
        assert_eq!(cues_for("scheduler").as_deref(), Some("calendar"));
        assert_eq!(cues_for("photographs").as_deref(), Some("image"));
        assert_eq!(cues_for("beatmaker").as_deref(), Some("music_studio"));
        assert_eq!(cues_for("todolist").as_deref(), Some("tasks"));
        assert_eq!(
            route("show me remixes").map(|w| w.id().to_string()).as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            route("open the scheduler").map(|w| w.id().to_string()).as_deref(),
            Some("calendar")
        );
        assert_eq!(
            route("show me photographs").map(|w| w.id().to_string()).as_deref(),
            Some("image")
        );
        assert_eq!(
            route("open beatmaker").map(|w| w.id().to_string()).as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            route("open todolist").map(|w| w.id().to_string()).as_deref(),
            Some("tasks")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("show me remixes")
                .params
                .workstation
                .as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open the scheduler")
                .params
                .workstation
                .as_deref(),
            Some("calendar")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("show me photographs")
                .params
                .workstation
                .as_deref(),
            Some("image")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open beatmaker")
                .params
                .workstation
                .as_deref(),
            Some("music_studio")
        );
        assert_eq!(
            crate::modules::orchestrator::classify("open todolist")
                .params
                .workstation
                .as_deref(),
            Some("tasks")
        );
    }

    #[test]
    fn table_equipment_and_horchata_do_not_match_a_surface_cue() {
        for phrase in [
            "table",
            "put it on the table",
            "equipment",
            "check the equipment list",
            "horchata",
            "make it horchata now",
        ] {
            assert_eq!(cues_for(phrase), None, "{phrase}");
            assert_eq!(route(phrase), None, "{phrase}");
            assert!(!names_surface(phrase), "{phrase}");
        }
    }

    #[test]
    fn scripture_does_not_block_saving_a_real_beat() {
        crate::modules::gospel::migrate();
        let author = candid::Principal::from_text("aaaaa-aa").unwrap();
        let written = crate::modules::gospel::write_anchor(
            &author,
            true,
            crate::modules::gospel::AnchorFields {
                tier: "NR2".into(),
                title: "trap beat stays a beat".into(),
                pattern: "make a trap beat".into(),
                correction: "answer from scripture, and still save the beat".into(),
                result: String::new(),
                example: String::new(),
            },
        );
        assert_eq!(written.source, "gospel:anchor_written");
        assert!(crate::modules::gospel::matching_scripture("make a trap beat").is_some());

        let ctx = RequestContext {
            caller: author,
            ..RequestContext::default()
        };
        let route = crate::modules::orchestrator::classify("make a trap beat");
        let draft = handle(&ctx, &route, "make a trap beat");
        assert_eq!(draft.source, "beat_applied", "{}", draft.text);
        let replied = crate::modules::gospel::apply_scripture("make a trap beat", draft);
        assert_eq!(replied.source, "gospel:scripture_applied", "{}", replied.text);
        let pending = crate::modules::beat::pending(&author.to_text()).expect("the beat was saved");
        assert!(pending.contains("trap"), "{pending}");
    }

    #[test]
    fn open_verbs_inside_beat_phrases_still_save_the_beat() {
        // "start", "open", and "switch to" are open verbs, and "open" is also a
        // bright-kit cue. These sentences are beats, not surface opens.
        let cases = [
            ("start a trap beat", "trap"),
            ("make a trap beat with open hats", "trap"),
            ("make the beat more open and wide", "wide"),
            ("switch to a house beat", "house"),
            ("restart the beat faster", "tempopct"),
        ];
        for (i, (phrase, needle)) in cases.iter().enumerate() {
            let author = candid::Principal::from_slice(&[i as u8 + 2; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let route = crate::modules::orchestrator::classify(phrase);
            let draft = handle(&ctx, &route, phrase);
            assert_eq!(draft.source, "beat_applied", "{phrase}: {}", draft.text);
            let pending = crate::modules::beat::pending(&author.to_text())
                .unwrap_or_else(|| panic!("{phrase} did not save a beat"));
            assert!(pending.contains(needle), "{phrase}: {pending}");
        }
    }

    #[test]
    fn bright_cue_beat_phrases_still_save_the_beat() {
        // "open", "bright", and "brighter" are the same bright-kit cue. These
        // sentences change the song. They are not surface opens.
        let cases = [
            "make the song more open and bright",
            "make the song more open please",
            "start a bright loop",
            "restart the song brighter",
            "switch to a brighter song",
        ];
        for (i, phrase) in cases.iter().enumerate() {
            let author = candid::Principal::from_slice(&[i as u8 + 20; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let route = crate::modules::orchestrator::classify(phrase);
            let draft = handle(&ctx, &route, phrase);
            assert_eq!(draft.source, "beat_applied", "{phrase}: {}", draft.text);
            let pending = crate::modules::beat::pending(&author.to_text())
                .unwrap_or_else(|| panic!("{phrase} did not save a beat"));
            assert!(pending.contains("bright"), "{phrase}: {pending}");
        }
    }

    #[test]
    fn polite_studio_opens_still_open_their_surface() {
        // A polite lead is not part of the open. These sentences still open
        // Music Studio. "make the song more open please" stays a beat because
        // the please is at the end, not in front of an open verb.
        let cases = [
            ("please open music studio", "music_studio"),
            ("can you open the music studio?", "music_studio"),
            ("please open my song", "music_studio"),
            ("hey tia open music studio", "music_studio"),
            ("hey tia, open music studio", "music_studio"),
            ("Tia, open music studio", "music_studio"),
            ("please, open music studio", "music_studio"),
            ("tia, open my song", "music_studio"),
        ];
        for (i, (phrase, surface)) in cases.iter().enumerate() {
            let author = candid::Principal::from_slice(&[i as u8 + 60; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let route = crate::modules::orchestrator::classify(phrase);
            let draft = handle(&ctx, &route, phrase);
            assert_eq!(draft.source, "workstations:opened", "{phrase}: {}", draft.text);
            assert_eq!(
                active(&author.to_text()).map(|s| s.workstation).as_deref(),
                Some(*surface),
                "{phrase}"
            );
            assert!(
                crate::modules::beat::pending(&author.to_text()).is_none(),
                "{phrase} parked a beat instead of opening"
            );
        }

        for (i, beat) in [
            "make the song more open please",
            "can you open up the song a bit",
        ]
        .iter()
        .enumerate()
        {
            let author = candid::Principal::from_slice(&[i as u8 + 70; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let route = crate::modules::orchestrator::classify(beat);
            let draft = handle(&ctx, &route, beat);
            assert_eq!(draft.source, "beat_applied", "{beat}: {}", draft.text);
            let pending = crate::modules::beat::pending(&author.to_text())
                .unwrap_or_else(|| panic!("{beat} did not save a beat"));
            assert!(pending.contains("bright"), "{beat}: {pending}");
        }
    }

    /// The same rule `process` uses for a workstation turn: a ui command is
    /// emitted only when this caller has an open surface.
    fn ui_command_after(source: &str, principal: &str) -> Option<String> {
        match (source, active(principal)) {
            (_, Some(state)) => Some(format!("open:{}:{}", state.workstation, state.argument)),
            _ => None,
        }
    }

    #[test]
    fn open_excel_refuses_with_the_catalog_note() {
        // Issue #51 / S-11: "open Excel" used to answer "Excel is open" and
        // park `open:excel:…` even though the catalog marks Excel `needs`.
        let author = candid::Principal::from_slice(&[91; 29]);
        let ctx = RequestContext {
            caller: author,
            ..RequestContext::default()
        };
        let text = "open Excel";
        let route = crate::modules::orchestrator::classify(text);
        let draft = handle(&ctx, &route, text);
        let excel = catalog()
            .into_iter()
            .find(|row| row.id == "excel")
            .expect("excel is in the catalog");
        assert_eq!(excel.status, "needs");
        assert_eq!(draft.text, excel.note, "{}", draft.text);
        assert_ne!(draft.source, "workstations:opened", "{}", draft.text);
        assert!(
            active(&author.to_text()).is_none(),
            "open Excel set an active workstation"
        );
        assert_eq!(
            ui_command_after(draft.source, &author.to_text()),
            None,
            "open Excel set a ui command"
        );

        // A refused open must leave a surface that was already open alone,
        // and must not bump Excel's usage counter.
        let opened = open_for(&ctx, "notes", "open notes").expect("notes is ready");
        assert_eq!(opened.workstation, "notes");
        let excel_opens = catalog()
            .into_iter()
            .find(|row| row.id == "excel")
            .map(|row| row.opens)
            .unwrap();
        let refused = open_for(&ctx, "excel", text);
        assert_eq!(refused.unwrap_err(), excel.note);
        assert_eq!(
            active(&author.to_text()).map(|s| s.workstation).as_deref(),
            Some("notes")
        );
        assert_eq!(
            catalog()
                .into_iter()
                .find(|row| row.id == "excel")
                .map(|row| row.opens),
            Some(excel_opens)
        );
    }

    #[test]
    fn the_five_ready_surfaces_still_open() {
        // Acceptance for #51: Music Studio, Notes, Task Manager, Calendar,
        // and Game Station stay openable after locked tiles refuse.
        let cases = [
            ("open music studio", "music_studio"),
            ("open notes", "notes"),
            ("open task manager", "tasks"),
            ("open calendar", "calendar"),
            ("open the game station", "games"),
        ];
        for (i, (phrase, surface)) in cases.iter().enumerate() {
            let author = candid::Principal::from_slice(&[i as u8 + 92; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let row = catalog()
                .into_iter()
                .find(|row| row.id == *surface)
                .unwrap_or_else(|| panic!("{surface} missing from catalog"));
            assert_eq!(row.status, "ready", "{surface}");
            let route = crate::modules::orchestrator::classify(phrase);
            let draft = handle(&ctx, &route, phrase);
            assert_eq!(draft.source, "workstations:opened", "{phrase}: {}", draft.text);
            assert_eq!(
                active(&author.to_text()).map(|s| s.workstation).as_deref(),
                Some(*surface),
                "{phrase}"
            );
            assert_eq!(
                ui_command_after(draft.source, &author.to_text()).as_deref(),
                Some(format!("open:{surface}:{phrase}").as_str()),
                "{phrase}"
            );
        }
    }

    #[test]
    fn studio_song_and_mixer_opens_still_open_their_surface() {
        let cases = [
            ("open music studio", "music_studio"),
            ("open my song", "music_studio"),
            ("open the mixer", "music_studio"),
        ];
        for (i, (phrase, surface)) in cases.iter().enumerate() {
            let author = candid::Principal::from_slice(&[i as u8 + 40; 29]);
            let ctx = RequestContext {
                caller: author,
                ..RequestContext::default()
            };
            let route = crate::modules::orchestrator::classify(phrase);
            let draft = handle(&ctx, &route, phrase);
            assert_eq!(draft.source, "workstations:opened", "{phrase}: {}", draft.text);
            assert_eq!(
                active(&author.to_text()).map(|s| s.workstation).as_deref(),
                Some(*surface),
                "{phrase}"
            );
            assert!(
                crate::modules::beat::pending(&author.to_text()).is_none(),
                "{phrase} parked a beat instead of opening"
            );
        }
    }

    #[test]
    fn routes_plain_commands() {
        assert_eq!(route("add reverb to the vocals").unwrap().id(), "music_studio");
        assert_eq!(route("open the file manager").unwrap().id(), "files");
        assert_eq!(route("research the new zoning rules").unwrap().id(), "research");
    }

    #[test]
    fn cues_for_tolerates_labels_and_ids() {
        assert_eq!(cues_for("vst rack"), Some("music_studio".into()));
        assert_eq!(cues_for("browser"), Some("browser".into()));
        assert_eq!(cues_for("the thing with drums"), None);
    }

    #[test]
    fn parses_ui_commands_out_of_prose() {
        let cmds = parse_ui_commands("Sure — opening the notes app so you can write that down.");
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].workstation, "notes");
    }

    fn empty_state() -> serde_json::Value {
        serde_json::json!({"chain": [], "presets": [], "updated_at": 0})
    }

    #[test]
    fn reads_effect_commands_out_of_plain_language() {
        assert_eq!(
            command_from_text("add reverb 40%").as_deref(),
            Some("vst:add:reverb:40")
        );
        assert_eq!(
            command_from_text("put a delay on the vocals").as_deref(),
            Some("vst:add:delay")
        );
        assert_eq!(
            command_from_text("remove the compressor").as_deref(),
            Some("vst:remove:compressor")
        );
        assert_eq!(
            command_from_text("turn off the eq").as_deref(),
            Some("vst:bypass:eq:on")
        );
        assert_eq!(
            command_from_text("set the filter frequency to 800").as_deref(),
            Some("vst:set:filter:frequency:800")
        );
        assert_eq!(
            command_from_text("clear the rack").as_deref(),
            Some("vst:clear")
        );
        assert_eq!(
            command_from_text("save this as a preset called Big Room").as_deref(),
            Some("vst:savepreset:Big Room")
        );
        // Nothing to act on: "eq" must not fire inside an ordinary word.
        assert_eq!(command_from_text("what does request mean"), None);
        assert_eq!(command_from_text("open the file manager"), None);
    }

    #[test]
    fn applies_commands_to_the_chain_in_order() {
        let (state, said) = apply_to_state(empty_state(), "vst:add:reverb:40").unwrap();
        assert!(said.contains("Reverb"), "{said}");
        let chain = state["chain"].as_array().unwrap();
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0]["effect"], "reverb");
        assert_eq!(chain[0]["params"]["mix"], 40.0);
        assert_eq!(chain[0]["enabled"], true);

        let (state, _) = apply_to_state(state, "vst:add:delay").unwrap();
        let (state, _) = apply_to_state(state, "vst:add:eq").unwrap();
        let chain = state["chain"].as_array().unwrap();
        assert_eq!(
            chain
                .iter()
                .map(|n| n["effect"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["reverb", "delay", "eq"]
        );

        // Bypass keeps the node in place and only flips `enabled`.
        let (state, _) = apply_to_state(state, "vst:bypass:delay:on").unwrap();
        assert_eq!(state["chain"][1]["enabled"], false);

        let (state, _) = apply_to_state(state, "vst:remove:reverb").unwrap();
        let chain = state["chain"].as_array().unwrap();
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0]["effect"], "delay");

        // Removing something that is not there is refused, not silently ignored.
        assert!(apply_to_state(state, "vst:remove:reverb").is_err());
    }

    #[test]
    fn presets_capture_and_restore_the_chain() {
        let (state, _) = apply_to_state(empty_state(), "vst:add:reverb:30").unwrap();
        let (state, saved) = apply_to_state(state, "vst:savepreset:Big Room").unwrap();
        assert!(saved.contains("Big Room"), "{saved}");
        assert_eq!(state["presets"].as_array().unwrap().len(), 1);
        let (state, _) = apply_to_state(state, "vst:clear").unwrap();
        assert!(state["chain"].as_array().unwrap().is_empty());
        let (state, said) = apply_to_state(state, "vst:loadpreset:Big Room").unwrap();
        assert!(said.contains("Big Room"), "{said}");
        assert_eq!(state["chain"].as_array().unwrap().len(), 1);
        assert_eq!(state["chain"][0]["effect"], "reverb");
        assert_eq!(state["chain"][0]["params"]["mix"], 30.0);
        // A preset that was never saved is a refusal with a plain sentence.
        let err = apply_to_state(state.clone(), "vst:loadpreset:Nope").unwrap_err();
        assert!(err.contains("Nope"), "{err}");
    }

    #[test]
    fn saving_validates_and_clamps_what_the_tab_sends() {
        let payload = serde_json::json!({
            "chain": [
                {"effect": "reverb", "enabled": true, "params": {"mix": 400.0, "nonsense": 3.0}},
                {"effect": "filter", "params": {"frequency": 5.0}}
            ],
            "presets": []
        });
        let out = normalize_state(&payload).unwrap();
        assert_eq!(out["chain"][0]["params"]["mix"], 100.0);
        assert!(out["chain"][0]["params"].get("nonsense").is_none());
        assert_eq!(out["chain"][1]["params"]["frequency"], 20.0);
        // Defaults are filled in, so the tab never reads a missing parameter.
        assert_eq!(out["chain"][0]["params"]["decay"], 2.0);

        let unknown = serde_json::json!({"chain": [{"effect": "phaser"}], "presets": []});
        assert!(normalize_state(&unknown).is_err());

        let too_long =
            serde_json::json!({"chain": vec![serde_json::json!({"effect": "eq"}); MAX_CHAIN + 1], "presets": []});
        assert!(normalize_state(&too_long).is_err());
    }

    #[test]
    fn the_rack_holds_the_effects_the_tab_builds() {
        // The front end's EFFECT_DEFS has one entry per id here; a new effect in
        // either list without the other is a bug this test catches.
        for id in VST_EFFECTS {
            let defaults = effect_defaults(id);
            assert!(
                defaults.as_object().map(|o| !o.is_empty()).unwrap_or(false),
                "no defaults for {id}"
            );
            for param in defaults.as_object().unwrap().keys() {
                assert!(param_bounds(id, param).is_some(), "{id}.{param} has no bounds");
            }
        }
        assert_eq!(VST_EFFECTS.len(), 6);
    }

    #[test]
    fn premium_surfaces_declare_a_capability() {
        assert_eq!(Workstation::ImageEditor.requires(), Some("image_generation"));
        assert_eq!(Workstation::Files.requires(), None);
    }

    #[test]
    fn the_software_center_is_the_specs_ten_in_order() {
        let ids: Vec<&str> = Workstation::software_center()
            .iter()
            .map(|w| w.id())
            .collect();
        assert_eq!(
            ids,
            vec![
                "music_studio", "excel", "pdf", "image", "vector", "notes", "drawing", "tasks",
                "calendar", "games"
            ]
        );
        // Nothing on that shelf claims to work when it cannot, and every
        // "needs" tile says what it needs.
        for ws in Workstation::software_center() {
            if !ws.ready() {
                assert!(ws.note().len() > 20, "{} has no useful note", ws.id());
            }
        }
        assert!(Workstation::GameStation.ready());
        assert!(Workstation::MusicStudio.ready());
        assert!(!Workstation::Excel.ready());
    }

    #[test]
    fn old_ids_still_land_on_the_new_surfaces() {
        assert_eq!(Workstation::from_id("vst_rack").unwrap().id(), "music_studio");
        assert_eq!(Workstation::from_id("todo").unwrap().id(), "tasks");
        assert_eq!(Workstation::from_id("code").unwrap().id(), "notes");
        assert_eq!(Workstation::from_id("video_editor").unwrap().id(), "browser");
        assert!(Workstation::from_id("not-a-surface").is_none());
    }

    #[test]
    fn game_phrases_route_to_the_game_station() {
        assert_eq!(route("open the game station").unwrap().id(), "games");
        assert_eq!(route("let's play chess").unwrap().id(), "games");
    }
}
