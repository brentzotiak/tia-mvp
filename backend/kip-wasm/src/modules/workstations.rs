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
        &["music studio", "vst", "reverb", "compressor", "eq ", "delay", "preset", "mix", "vocals", "effects", "beat", "bpm", "song", "loop", "music"],
    ),
    (Workstation::Excel, &["spreadsheet", "excel", "csv", "formula"]),
    (Workstation::PdfTools, &["pdf", "merge the files", "split the pdf", "compress the file"]),
    (Workstation::ImageEditor, &["image editor", "photo", "crop", "resize", "logo"]),
    (Workstation::VectorGenerator, &["svg", "dxf", "vector"]),
    (Workstation::Notes, &["note", "notepad", "write down", "jot"]),
    (Workstation::Drawing, &["draw", "drawing", "sketch", "canvas"]),
    (Workstation::TaskManager, &["todo", "to-do", "task", "checklist", "task list"]),
    (Workstation::Calendar, &["calendar", "event", "appointment", "schedule"]),
    (
        Workstation::GameStation,
        &["game station", "play a game", "20 questions", "twenty questions", "chess", "checkers", "trivia", "adventure", "mad libs", "would you rather"],
    ),
    (Workstation::Browser, &["browser", "web", "website", "http", "tab "]),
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

/// Find the workstation a phrase names. Used by the orchestrator's parameter
/// extraction ("open the **vst rack** and add reverb" → `vst_rack`), so it is
/// deliberately tolerant: an exact id, a label word, or a cue.
pub fn cues_for(phrase: &str) -> Option<String> {
    let p = phrase.to_lowercase();
    for ws in Workstation::all() {
        if p.contains(ws.id().replace('_', " ").as_str()) || p.contains(&ws.id()) {
            return Some(ws.id().to_string());
        }
    }
    for (ws, cues) in CUES {
        if cues.iter().any(|c| p.contains(c)) {
            return Some(ws.id().to_string());
        }
    }
    None
}

/// Which workstation a plain-language command belongs to.
pub fn route(command: &str) -> Option<Workstation> {
    let t = command.to_lowercase();
    for (ws, cues) in CUES {
        if cues.iter().any(|c| t.contains(c)) {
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
    if ctx.locked_out {
        return Err("Your account is paused, so I'm not opening surfaces right now.".to_string());
    }
    // Not-ready tiles must not claim "is open" or overwrite the previous surface —
    // Excel / Image Editor / etc. used to park a fake open and leak the last take.
    if !ws.ready() {
        return Err(format!("{} isn't ready yet — {}", ws.label(), ws.note()));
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
        since: crate::get_current_time(),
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

/// One key/value the front end sends with `send_message` so she knows which
/// tab/surface the person is looking at (clicks never called `open_for`).
#[derive(CandidType, Deserialize, Clone, Debug)]
pub struct MetaEntry {
    pub key: String,
    pub value: String,
}

/// Record the client's view without a capability check or usage bump — this is
/// "where they are", not "open this for me".
pub fn notice_view(principal: &str, workstation: &str, argument: &str) -> Option<OpenState> {
    let ws = Workstation::from_id(workstation)?;
    let state = OpenState {
        principal: principal.to_string(),
        workstation: ws.id().to_string(),
        argument: argument.chars().take(240).collect(),
        since: crate::now(),
    };
    let json = serde_json::to_string(&state).ok()?;
    with(|m| store::put(m, &state_key(&state.principal), &json));
    Some(state)
}

/// Apply `tab` / `surface` / `page` meta from the chat turn.
/// Prefer a named Software Center surface; otherwise map the app tab.
pub fn notice_from_meta(principal: &str, meta: &[MetaEntry]) {
    let get = |key: &str| {
        meta.iter()
            .find(|e| e.key.eq_ignore_ascii_case(key))
            .map(|e| e.value.trim())
            .filter(|v| !v.is_empty())
    };
    let tab = get("tab").unwrap_or("");
    let surface = get("surface").unwrap_or("");
    let page = get("page").unwrap_or("");

    let (id, argument) = if !surface.is_empty() && Workstation::from_id(surface).is_some() {
        // Named tile (Music Studio, etc.): do not stash "Software Center" in
        // argument — that marker is only for the empty grid (tab=software, no
        // surface) and was making "where am I" lie after a candid upgrade.
        let arg = if !page.is_empty() { page } else { "client" };
        (surface.to_string(), arg.to_string())
    } else {
        match tab {
            "browser" => (
                "browser".to_string(),
                if page.is_empty() {
                    "client".to_string()
                } else {
                    page.to_string()
                },
            ),
            "files" => ("files".to_string(), "client".to_string()),
            "settings" => ("settings".to_string(), "client".to_string()),
            "software" => ("chat".to_string(), "Software Center".to_string()),
            "scripture" => ("chat".to_string(), "Scripture".to_string()),
            "chat" => ("chat".to_string(), "client".to_string()),
            _ => return,
        }
    };
    let _ = notice_view(principal, &id, &argument);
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
        t.contains(&label) || words.contains(&w.id()) || words.contains(&label.as_str())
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

/// True when the sentence is asking to open / launch / switch to a surface.
fn is_open_verb(text: &str) -> bool {
    let t = text.to_lowercase();
    [
        "open ",
        "launch ",
        "go to ",
        "take me to ",
        "start ",
        "switch to ",
        "show me ",
        "bring up ",
    ]
    .iter()
    .any(|v| t.contains(v))
}

/// True when the person is asking what jobs belong on a surface, not to open it.
fn is_surface_task_question(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("what can i do")
        || t.contains("what can you do")
        || t.contains("what tasks")
        || t.contains("tasks belong")
        || t.contains("what belongs")
        || t.contains("what jobs")
        || t.contains("which tasks")
        || t.contains("capabilities here")
        || t.contains("what do i do here")
        || (t.contains("belong") && (t.contains("task") || t.contains("here")))
}

/// True when the ask is about the Software Center grid itself (not one tile).
fn is_software_center_ask(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("software center")
        || t.contains("software centre")
        || t.contains("the ten workstations")
        || t.contains("show me the ten")
}

const SOFTWARE_CENTER_LIST: &str = "The Software Center has ten: Music Studio, Excel, PDF Tools, Image Editor, Vector Generator, Notes, Drawing, Task Manager, Calendar, Game Station. Which one? 💙";

fn tasks_for(id: &str) -> String {
    match id {
        "music_studio" | "vst_rack" => {
            "In Music Studio you can park a genre kit on the sixteen-step grid, set kick/snare/hat/bass/lead voice knobs, load named free units (Nova, Pancake, Supermassive, Dirt), and move rack knobs — say the job and I'll apply it. 💙"
                .to_string()
        }
        "game" => {
            "In Game Station you can play 20 Questions, chess, checkers, trivia, adventure, mad libs, or would-you-rather. Name one and I'll start it. 💙"
                .to_string()
        }
        "notes" => "In Notes you can jot something down and keep it on the canister. 💙".to_string(),
        "tasks" => {
            "In Task Manager you can list reminders and check them off — the same ones I create from chat. 💙"
                .to_string()
        }
        "calendar" => {
            "In Calendar you can see events and add appointments — same store I write from chat. 💙"
                .to_string()
        }
        "browser" => {
            "In Browser you can open a public page and I'll read it — give me a URL or a search. 💙"
                .to_string()
        }
        other => {
            let label = Workstation::from_id(other)
                .map(|w| w.label().to_string())
                .unwrap_or_else(|| other.replace('_', " "));
            format!("You're asking about {label}. Name the job and I'll do what that surface can. 💙")
        }
    }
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
            && (t.contains(&w.label().to_lowercase())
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
    // Task questions name a surface but must not collapse into a bare open —
    // "what tasks belong in Music Studio" answers the job list.
    if is_surface_task_question(text) {
        let surface = cues_for(text)
            .or_else(|| active(&ctx.caller.to_text()).map(|s| s.workstation.clone()))
            .filter(|sid| Workstation::from_id(sid).is_some());
        if let Some(sid) = surface {
            return Draft {
                text: tasks_for(&sid),
                source: "workstations:tasks",
            };
        }
        if is_software_center_ask(text) {
            let _ = notice_view(&ctx.caller.to_text(), "chat", "Software Center");
            return Draft {
                text: SOFTWARE_CENTER_LIST.to_string(),
                source: "workstations:software_center",
            };
        }
    }

    // The Software Center grid itself — list the ten and park open:software:.
    if is_software_center_ask(text) && (is_open_verb(text) || cues_for(text).is_none()) {
        let _ = notice_view(&ctx.caller.to_text(), "chat", "Software Center");
        return Draft {
            text: SOFTWARE_CENTER_LIST.to_string(),
            source: "workstations:software_center",
        };
    }

    // A named surface wins over a beat patch: "open the game station" / "open the
    // music studio" is a tab move, not a kit adjective.
    if is_open_verb(text) {
        if let Some(id) = cues_for(text) {
            return match open_for(ctx, &id, text) {
                Ok(_) => {
                    let ws = Workstation::from_id(&id).expect("checked");
                    Draft {
                        text: format!("{} is open. 💙", ws.label()),
                        source: "workstations:opened",
                    }
                }
                Err(e) => {
                    let _ = notice_view(&ctx.caller.to_text(), "chat", "Software Center");
                    Draft {
                        text: e,
                        source: "workstations:gated",
                    }
                }
            };
        }
    }
    // Unsupported genre kits (afrobeat / ambient / boom bap) — clean menu, no
    // invent-refuse and no empty ". 💙" / kick-only pending. Check before parse
    // so "put an afrobeat kit on" still answers when parse finds no patch.
    if !names_other_than(text, "music_studio") {
        if let Some(line) = super::beat::unsupported_genre_reply(text) {
            return Draft {
                text: line,
                source: "beat_unknown_genre",
            };
        }
    }
    if let Some(patch) = super::beat::parse(text)
        .filter(|_| !names_other_than(text, "music_studio"))
    {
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
                // Genre-menu refuses are not applies — leave Music Studio alone.
                if line.contains("kit yet") {
                    return Draft {
                        text: line,
                        source: "beat_unknown_genre",
                    };
                }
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
        let reply = match active(&caller) {
            Some(s) if s.argument == "Software Center" => {
                "You're in the Software Center. Pick a tile, or name one and I'll open it. 💙".to_string()
            }
            Some(s) if s.argument == "Scripture" => {
                "You're on the Scripture tab. 💙".to_string()
            }
            Some(s) => {
                let label = Workstation::from_id(&s.workstation)
                    .map(|w| w.label().to_string())
                    .unwrap_or_else(|| s.workstation.clone());
                if s.workstation == "browser"
                    && !s.argument.is_empty()
                    && s.argument != "client"
                {
                    format!("You're in the {label}, on {}. 💙", s.argument)
                } else {
                    format!(
                        "You're in the {label}. Say 'open the software center' and I'll show you the ten. 💙"
                    )
                }
            }
            None => {
                "You're in Chat. Say 'open the software center' and I'll show you the ten. 💙"
                    .to_string()
            }
        };
        return Draft {
            text: reply,
            source: "workstations:location",
        };
    }

    let Some(id) = id else {
        // Naming the Software Center (or no tile) lands on the grid — park a take
        // so Chat clears the previous surface instead of listing with take=null.
        let _ = notice_view(&ctx.caller.to_text(), "chat", "Software Center");
        return Draft {
            text: SOFTWARE_CENTER_LIST.to_string(),
            source: "workstations:software_center",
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
        Err(e) => {
            // Leave the previous tile so the grid can replace it; do not keep
            // Music Studio (or anything else) as the parked open state.
            let _ = notice_view(&ctx.caller.to_text(), "chat", "Software Center");
            Draft {
                text: e,
                source: "workstations:gated",
            }
        }
    }
}

/// What `take_ui_command` should receive after a workstation turn.
/// Gated / not-ready opens park `open:software:` so the front end clears the
/// previous surface instead of replaying it.
pub fn take_command_for(source: &str, active: Option<&OpenState>, text: &str) -> Option<String> {
    match (source, active) {
        ("vst_applied", Some(state)) if state.workstation == "music_studio" => {
            command_from_text(text)
        }
        ("beat_applied", Some(state)) if state.workstation == "music_studio" => {
            Some("beat:reload".to_string())
        }
        ("workstations:opened", Some(state)) => {
            Some(format!("open:{}:{}", state.workstation, state.argument))
        }
        ("workstations:gated", _)
        | ("workstations:software_center", _)
        | ("workstations:unknown", _) => Some("open:software:".to_string()),
        // Task lists are answers; do not steal the UI with a bare open.
        ("workstations:tasks", _) => None,
        _ => None,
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
/// Free-unit names (Nova, Supermassive, Pancake, Dirt) map onto the same strips
/// the WebAudio rack owns, so chat can say the plugin and still hit `vst:set:…`.
const EFFECT_CUES: &[(&str, &[&str])] = &[
    (
        "reverb",
        &[
            "valhalla supermassive",
            "supermassive",
            "valhalla",
            "reverb",
            "reverberation",
            "room sound",
            "hall",
        ],
    ),
    ("delay", &["delay", "echo"]),
    (
        "distortion",
        &["dirt", "distortion", "distort", "overdrive", "fuzz"],
    ),
    (
        "compressor",
        &[
            "pancake 2",
            "pancake2",
            "pancake",
            "compressor",
            "compression",
            "compress",
        ],
    ),
    (
        "eq",
        &["tdr nova", "nova", "equalizer", "equaliser", "eq"],
    ),
    ("filter", &["lowpass", "low-pass", "highpass", "high-pass", "filter"]),
];

/// Free-unit plugin cues — longest first. A "load Nova" / "hook up Dirt" ask is
/// an add even without the word "add", as long as it is not a preset recall.
const FREE_PLUGIN_LOAD_CUES: &[&str] = &[
    "valhalla supermassive",
    "tdr nova",
    "supermassive",
    "pancake 2",
    "pancake2",
    "pancake",
    "valhalla",
    "nova",
    "dirt",
];

fn free_plugin_load_ask(text: &str) -> bool {
    // ARC r11/r15/r17/r19/r21/r24/r25: slot / slap / throw / get … going / dial / park /
    // fire up / drop in / spin up / stick / rack up / seat / cue up / plug in /
    // chain in / jam / arm / flip on / patch in / engage / toggle on / wake up /
    // summon / boot / mount / stage / snap on / punch … in / glue + named free unit.
    // "snap" / "punch" are also punchy-kit cues — load framing must win first or
    // beat_applied leaves scripture unable to teach the add.
    let has_load_verb = text.contains("load")
        || text.contains("hook up")
        || text.contains("hook in")
        || text.contains("bring in")
        || text.contains("pull up")
        || text.contains("put on")
        || text.contains("slot")
        || text.contains("slap")
        || text.contains("throw")
        || text.contains("dial")
        || text.contains("park")
        || text.contains("fire up")
        || text.contains("drop in")
        || text.contains("spin up")
        || text.contains("stick")
        || text.contains("rack up")
        || text.contains("seat")
        || text.contains("cue up")
        || text.contains("plug in")
        || text.contains("chain in")
        || text.contains("jam")
        || text.contains("arm")
        || text.contains("flip on")
        || text.contains("patch in")
        || text.contains("engage")
        || text.contains("toggle on")
        || text.contains("wake up")
        || text.contains("summon")
        || text.contains("boot")
        || text.contains("mount")
        || text.contains("stage")
        || text.contains("snap on")
        || (text.contains("punch ") && text.contains(" in"))
        || text.contains("glue")
        || (text.contains("drop")
            && (text.contains("onto") || text.contains("on the rack")))
        || (text.contains("get") && text.contains("going"))
        || (text.contains("use") && !text.contains("preset"));
    if !has_load_verb {
        return false;
    }
    FREE_PLUGIN_LOAD_CUES.iter().any(|cue| text.contains(cue))
}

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
/// `vst:voice:kick:volume:70`, `vst:savepreset:<name>`, `vst:loadpreset:<name>`.
pub fn command_from_text(text: &str) -> Option<String> {
    let t = text.to_lowercase();
    let percent = percent_in(&t);

    // "clear the rack" / "wipe the chain" wipe everything. A named strip in the
    // same ask ("wipe Nova from the rack", "clear Dirt off the rack") is a
    // single remove — clearing the whole rack first blocked that teach.
    if (t.contains("clear") || t.contains("empty") || t.contains("reset") || t.contains("wipe"))
        && (t.contains("rack") || t.contains("chain") || t.contains("effects"))
    {
        if let Some(effect) = effect_in(&t) {
            return Some(format!("vst:remove:{effect}"));
        }
        return Some("vst:clear".to_string());
    }

    // Track voice knobs beat genre/instrument focus: "set the kick volume to 70"
    // must not become beat:v1;inst=kick.
    if let Some(cmd) = track_voice_from_text(&t) {
        return Some(cmd);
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

    // ARC r17/r19: bare length/time/mix → Supermassive when no unit is named.
    let effect = effect_in(&t).or_else(|| default_reverb_for_bare_knob(&t))?;

    // Named knobs beat remove/bypass verbs. "drop Nova high to minus one" is a
    // band set — "drop" alone still removes when no param+value is present.
    // Aliases (length→time, recovery→release, drive→amount, loudness→level,
    // wet→mix, drier→mix, tail→decay) match the free-unit manuals. Longer cues
    // first so "threshold" wins over a stray "hold", and "high band" is read
    // before a bare "high" inside "highpass" when the effect is already EQ.
    if let Some((param, value)) = named_param_in(&t, effect) {
        // Emit the clamped value so take_ui_command matches what apply stores.
        let value = match param_bounds(effect, param) {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        };
        return Some(format!("vst:set:{effect}:{param}:{value}"));
    }
    // ARC r27: named free-unit loud/quiet/hard/soft must not become kit adjectives
    // ("quiet Dirt" / "make Dirt louder" used to park beat:reload).
    if FREE_PLUGIN_LOAD_CUES.iter().any(|c| t.contains(c)) {
        if (t.contains("silence") || t.contains("quiet") || t.contains("duck"))
            && !t.contains("louder")
            && !t.contains("quieter")
        {
            return Some(format!("vst:bypass:{effect}:on"));
        }
        if t.contains("louder") {
            let param = if effect == "distortion" { "level" } else { "mix" };
            return Some(format!("vst:set:{effect}:{param}:70"));
        }
        if t.contains("quieter") {
            let param = if effect == "distortion" { "level" } else { "mix" };
            return Some(format!("vst:set:{effect}:{param}:30"));
        }
        if effect == "compressor" && t.contains("harder") {
            return Some("vst:set:compressor:ratio:6".to_string());
        }
        if effect == "compressor" && t.contains("softer") {
            return Some("vst:set:compressor:ratio:2".to_string());
        }
    }
    // "drop in Supermassive" is a load — check before bare "drop" remove.
    if t.contains("add")
        || t.contains("insert")
        || t.contains("put")
        || t.contains("throw in")
        || t.contains("give me")
        || t.contains("apply")
        || free_plugin_load_ask(&t)
    {
        return Some(match percent {
            Some(p) => format!("vst:add:{effect}:{p}"),
            None => format!("vst:add:{effect}"),
        });
    }
    if t.contains("remove")
        || t.contains("delete")
        || t.contains("take out")
        || t.contains("take off")
        || t.contains("get rid")
        || (t.contains("drop")
            && !t.contains("drop in")
            && !t.contains("onto")
            && !t.contains("on the rack"))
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
    if let Some(p) = percent {
        if t.contains("set") || t.contains("make") || t.contains("more") || t.contains("less") {
            return Some(format!("vst:mix:{effect}:{p}"));
        }
    }
    None
}

/// Kit voice knobs on the sixteen-step grid (`TRACK_VOICE_PARAMS` in beatLab).
const VOICE_TRACK_CUES: &[(&str, &str)] = &[
    ("kick drum", "kick"),
    ("hi-hat", "hat"),
    ("hi hat", "hat"),
    ("hihat", "hat"),
    ("hats", "hat"),
    ("kick", "kick"),
    ("snare", "snare"),
    ("hat", "hat"),
    ("bass", "bass"),
    ("lead", "lead"),
];

const VOICE_PARAM_CUES: &[(&str, &str)] = &[
    ("volume", "volume"),
    ("loudness", "volume"),
    ("tune", "tune"),
    ("decay", "decay"),
    ("tone", "tone"),
    ("drive", "drive"),
];

/// `vst:voice:<track>:<param>:<0-100>` when a kit row and voice knob are named.
fn track_voice_from_text(text: &str) -> Option<String> {
    // Need a set-ish verb so "kick drum" talk alone is not a voice write.
    let setting = text.contains("set")
        || text.contains("make")
        || text.contains("turn")
        || text.contains("move")
        || text.contains("raise")
        || text.contains("lower")
        || text.contains("bump")
        || text.contains("drop");
    if !setting {
        return None;
    }
    // Free-unit strip names keep the rack path (Dirt drive, Pancake, Nova…).
    if effect_in(text).is_some() && !VOICE_TRACK_CUES.iter().any(|(cue, _)| text.contains(cue)) {
        return None;
    }
    if FREE_PLUGIN_LOAD_CUES.iter().any(|cue| text.contains(cue)) {
        // "set Dirt drive" is a rack set, not bass drive.
        if effect_in(text).is_some() {
            return None;
        }
    }
    let track = VOICE_TRACK_CUES
        .iter()
        .find(|(cue, _)| {
            if cue.len() <= 4 {
                text.split(|c: char| !c.is_alphanumeric() && c != '-')
                    .any(|w| w == *cue)
            } else {
                text.contains(cue)
            }
        })
        .map(|(_, id)| *id)?;
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    let (param, cue_idx, after) = VOICE_PARAM_CUES.iter().find_map(|(cue, param)| {
        let idx = words.iter().position(|w| *w == *cue)?;
        let after = after_word(text, cue)?;
        Some((*param, idx, after))
    })?;
    let value = signed_number_in(after)
        .or_else(|| signed_number_near_words(&words, cue_idx))?
        .clamp(0.0, 100.0);
    Some(format!("vst:voice:{track}:{param}:{value}"))
}

/// Spoken knob name → rack param id, longest cues first.
/// `(cue, canonical_param)` — cue is matched in the lowercased message.
const PARAM_CUES: &[(&str, &str)] = &[
    ("threshold", "threshold"),
    ("frequency", "frequency"),
    ("resonance", "resonance"),
    ("feedback", "feedback"),
    ("recovery", "release"),
    ("release", "release"),
    ("attack", "attack"),
    ("loudness", "level"),
    ("amount", "amount"),
    ("drive", "amount"),
    ("level", "level"),
    ("length", "time"),
    ("ratio", "ratio"),
    ("decay", "decay"),
    ("tail", "decay"),
    ("time", "time"),
    ("wet", "mix"),
    // ARC r17: "make Supermassive drier to ten" is mix, not kit dry.
    ("drier", "mix"),
    ("dryer", "mix"),
    ("mix", "mix"),
    ("high band", "high"),
    ("mid band", "mid"),
    ("low band", "low"),
    ("high", "high"),
    ("mid", "mid"),
    ("low", "low"),
];

/// Bare "set length/time/mix to …" with no unit name means Supermassive (#483/#515/#517).
fn default_reverb_for_bare_knob(text: &str) -> Option<&'static str> {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    let cue = ["length", "time", "mix", "wet"]
        .into_iter()
        .find(|c| words.iter().any(|w| *w == *c))?;
    let set_ish = text.contains("set")
        || text.contains("nudge")
        || text.contains("bump")
        || text.contains("make ")
        || text.contains(" to ");
    if !set_ish {
        return None;
    }
    let after = after_word(text, cue)?;
    signed_number_in(after).map(|_| "reverb")
}

fn named_param_in(text: &str, effect: &str) -> Option<(&'static str, f64)> {
    for (cue, param) in PARAM_CUES {
        // Band words only count on EQ — "low" in "lowpass" must not steal a filter set.
        if matches!(*param, "high" | "mid" | "low") && effect != "eq" {
            continue;
        }
        // Whole-word short cues: "mid" inside "middle" / "low" inside "below" / "high" in "highpass".
        if cue.len() <= 4 && !cue.contains(' ') {
            let words: Vec<&str> = text
                .split(|c: char| !c.is_alphanumeric() && c != '-')
                .filter(|w| !w.is_empty())
                .collect();
            if !words.iter().any(|w| *w == *cue) {
                continue;
            }
            let idx = words.iter().position(|w| *w == *cue)?;
            // Rebuild the slice after the cue word for the number parse.
            let after = after_word(text, cue)?;
            let value = signed_number_in(after).or_else(|| signed_number_near_words(&words, idx))?;
            if param_bounds(effect, param).is_some() {
                return Some((*param, value));
            }
            continue;
        }
        if let Some(pos) = text.find(cue) {
            let after = &text[pos + cue.len()..];
            if let Some(value) = signed_number_in(after) {
                if param_bounds(effect, param).is_some() {
                    return Some((*param, value));
                }
            }
        }
    }
    None
}

fn after_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let mut search = text;
    while let Some(pos) = search.find(word) {
        let abs = text.len() - search.len() + pos;
        let before_ok = abs == 0
            || !text.as_bytes().get(abs - 1).map(|b| b.is_ascii_alphanumeric()).unwrap_or(false);
        let end = abs + word.len();
        let after_ok = end >= text.len()
            || !text.as_bytes().get(end).map(|b| b.is_ascii_alphanumeric() || *b == b'-').unwrap_or(false);
        if before_ok && after_ok {
            return Some(&text[end..]);
        }
        search = &search[pos + word.len()..];
    }
    None
}

/// Number after a knob cue: `-18`, `minus 18`, `plus 6`, `18`, spoken
/// "twelve" / "four hundred", or `eighteen below zero`.
/// Also handles "down to -18" where the sign sits mid-phrase.
fn signed_number_in(after: &str) -> Option<f64> {
    let lower = after.to_lowercase();
    let mut trimmed = lower.trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == '=' || c == ',');
    for lead in ["down to ", "up to ", "down ", "up ", "to ", "to", "at ", "at"] {
        if let Some(rest) = trimmed.strip_prefix(lead) {
            trimmed = rest.trim_start();
            break;
        }
    }

    if let Some(idx) = trimmed.find("below zero") {
        let head = trimmed[..idx].trim();
        if let Some(v) = parse_magnitude(head) {
            return Some(-v.abs());
        }
    }

    let mut sign = 1.0f64;
    let mut rest = trimmed;
    if let Some(r) = rest.strip_prefix("plus") {
        rest = r.trim_start();
    } else if let Some(r) = rest.strip_prefix('+') {
        rest = r.trim_start();
    } else if let Some(r) = rest.strip_prefix("minus") {
        sign = -1.0;
        rest = r.trim_start();
    } else if let Some(r) = rest.strip_prefix('-') {
        sign = -1.0;
        rest = r.trim_start();
    }

    parse_magnitude(rest).map(|v| sign * v)
}

fn parse_magnitude(text: &str) -> Option<f64> {
    let rest = text.trim_start();
    // Keep a minus that sits immediately before the first digit ("… -18").
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && !bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i < bytes.len() {
        let negative = i > 0 && bytes[i - 1] == b'-';
        let digits: String = rest[i..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if !digits.is_empty() {
            let v: f64 = digits.parse().ok()?;
            return Some(if negative { -v } else { v });
        }
    }
    spoken_number(rest)
}

/// Small spoken-number table for chat knobs ("plus six", "four hundred").
fn spoken_number(text: &str) -> Option<f64> {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(4)
        .collect();
    if words.is_empty() {
        return None;
    }
    const ONES: &[(&str, f64)] = &[
        ("zero", 0.0),
        ("one", 1.0),
        ("two", 2.0),
        ("three", 3.0),
        ("four", 4.0),
        ("five", 5.0),
        ("six", 6.0),
        ("seven", 7.0),
        ("eight", 8.0),
        ("nine", 9.0),
        ("ten", 10.0),
        ("eleven", 11.0),
        ("twelve", 12.0),
        ("thirteen", 13.0),
        ("fourteen", 14.0),
        ("fifteen", 15.0),
        ("sixteen", 16.0),
        ("seventeen", 17.0),
        ("eighteen", 18.0),
        ("nineteen", 19.0),
        ("twenty", 20.0),
        ("thirty", 30.0),
        ("forty", 40.0),
        ("fifty", 50.0),
        ("sixty", 60.0),
        ("seventy", 70.0),
        ("eighty", 80.0),
        ("ninety", 90.0),
    ];
    fn one(w: &str) -> Option<f64> {
        ONES.iter().find(|(k, _)| *k == w).map(|(_, v)| *v)
    }
    match words.as_slice() {
        [a, "hundred"] => one(a).map(|v| v * 100.0),
        [a, "hundred", b] => Some(one(a)? * 100.0 + one(b)?),
        [a, b] => {
            let tens = one(a)?;
            if (20.0..100.0).contains(&tens) && tens % 10.0 == 0.0 {
                if let Some(ones) = one(b) {
                    if ones < 10.0 {
                        return Some(tens + ones);
                    }
                }
            }
            // "sixty on supermassive" — first word is still the magnitude.
            one(a)
        }
        [a] => one(a),
        // "sixty on supermassive" / "forty percent wet"
        _ => one(words[0]),
    }
}

fn signed_number_near_words(words: &[&str], cue_idx: usize) -> Option<f64> {
    // "high band to plus six" — number may sit a few tokens after the cue.
    let window = words.get(cue_idx + 1..)?.iter().take(6).copied();
    let joined = window.collect::<Vec<_>>().join(" ");
    signed_number_in(&joined)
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

/// Reply units match `EFFECT_DEFS` in the front end's `audioRack.js`.
fn unit_for(id: &str, param: &str) -> &'static str {
    match (id, param) {
        ("eq", _) => " dB",
        ("compressor", "threshold") => " dB",
        ("compressor", "ratio") => ":1",
        ("compressor", "attack") | ("compressor", "release") => " ms",
        ("filter", "frequency") => " Hz",
        ("filter", "resonance") => " Q",
        ("reverb", "time") | ("delay", "time") => " s",
        ("reverb", "decay") => "",
        ("reverb", "mix")
        | ("delay", "mix")
        | ("delay", "feedback")
        | ("distortion", "amount")
        | ("distortion", "level") => "%",
        _ => "",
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
            let raw: f64 = parts
                .get(4)
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| "Tell me what value you want.".to_string())?;
            let Some(node) = chain
                .iter_mut()
                .find(|n| n.get("effect").and_then(|v| v.as_str()) == Some(id))
            else {
                return Err(format!("There's no {} on the rack to set.", effect_label(id)));
            };
            let Some((lo, hi)) = param_bounds(id, param) else {
                return Err(format!("{} has no {param} control.", effect_label(id)));
            };
            // Same clamp as normalize_chain / audioRack — "length to thirty" stores 8 s, not 30.
            let value = raw.clamp(lo, hi);
            node["params"][param] = serde_json::json!(value);
            format!(
                "{} {param} is at {value:.0}{}. Chain: {}.",
                effect_label(id),
                unit_for(id, param),
                chain_label(&chain)
            )
        }
        "voice" => {
            let track = *parts.get(2).unwrap_or(&"");
            let param = *parts.get(3).unwrap_or(&"");
            let value: f64 = parts
                .get(4)
                .and_then(|p| p.parse::<f64>().ok())
                .ok_or_else(|| "Tell me what value you want on that voice.".to_string())?
                .clamp(0.0, 100.0);
            if !BEAT_TRACKS.contains(&track) {
                return Err(format!("I don't have a \"{track}\" track on the grid."));
            }
            if !["volume", "tune", "decay", "tone", "drive"].contains(&param) {
                return Err(format!("The {track} row has no {param} control."));
            }
            let mut song = state
                .get("song")
                .cloned()
                .unwrap_or_else(empty_song);
            if song.get("tracks").and_then(|t| t.get(track)).is_none() {
                song = empty_song();
            }
            song["tracks"][track][param] = serde_json::json!(value);
            let song = normalize_song(&song).unwrap_or(song);
            state["song"] = song;
            state["chain"] = serde_json::Value::Array(chain);
            return Ok((
                state,
                format!("{track} {param} is at {value:.0} on the grid."),
            ));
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
    fn client_meta_sets_active_to_the_open_surface() {
        let principal = "test-surface-principal";
        close(principal);
        notice_from_meta(
            principal,
            &[
                MetaEntry {
                    key: "tab".into(),
                    value: "software".into(),
                },
                MetaEntry {
                    key: "surface".into(),
                    value: "music_studio".into(),
                },
            ],
        );
        let open = active(principal).expect("music studio noticed");
        assert_eq!(open.workstation, "music_studio");
        assert_ne!(open.argument, "Software Center");

        notice_from_meta(
            principal,
            &[MetaEntry {
                key: "tab".into(),
                value: "software".into(),
            }],
        );
        let grid = active(principal).expect("software grid noticed");
        assert_eq!(grid.argument, "Software Center");

        notice_from_meta(
            principal,
            &[
                MetaEntry {
                    key: "tab".into(),
                    value: "browser".into(),
                },
                MetaEntry {
                    key: "page".into(),
                    value: "https://en.wikipedia.org/wiki/Tempo".into(),
                },
            ],
        );
        let browser = active(principal).expect("browser noticed");
        assert_eq!(browser.workstation, "browser");
        assert!(browser.argument.contains("wikipedia"));
        close(principal);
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
            command_from_text("wipe Nova from the rack").as_deref(),
            Some("vst:remove:eq")
        );
        assert_eq!(
            command_from_text("clear Dirt off the rack").as_deref(),
            Some("vst:remove:distortion")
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
    fn normalize_state_keeps_edited_song_grid_with_the_rack() {
        let mut song = empty_song();
        song["genre"] = serde_json::json!("trap");
        song["tempo"] = serde_json::json!(140);
        song["tracks"]["kick"]["steps"] = serde_json::json!([
            1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0
        ]);
        let doc = serde_json::json!({
            "chain": [{"effect": "reverb", "enabled": true, "params": {"mix": 40}}],
            "presets": [],
            "song": song,
        });
        let out = normalize_state(&doc).expect("song+rack normalize");
        assert_eq!(out["song"]["genre"], "trap");
        assert_eq!(out["song"]["tempo"].as_f64(), Some(140.0));
        assert_eq!(out["song"]["tracks"]["kick"]["steps"][0], 1);
        assert_eq!(out["song"]["tracks"]["kick"]["steps"][1], 0);
        assert_eq!(out["chain"][0]["effect"], "reverb");
        assert_eq!(out["chain"][0]["params"]["mix"].as_f64(), Some(40.0));
    }

    #[test]
    fn loads_named_free_plugins_as_rack_adds() {
        assert_eq!(
            command_from_text("load Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("load TDR Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("load Valhalla Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        assert_eq!(
            command_from_text("hook up Pancake 2").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("load Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("bring in the supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        // ARC r11 load paraphrases — slot / slap / throw / get … going.
        assert_eq!(
            command_from_text("slot in Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("slap Pancake on the rack").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("throw Supermassive on").as_deref(),
            Some("vst:add:reverb")
        );
        assert_eq!(
            command_from_text("get Dirt going").as_deref(),
            Some("vst:add:distortion")
        );
        // ARC r15 load paraphrases.
        assert_eq!(
            command_from_text("dial in Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("park Pancake on the chain").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("fire up Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("drop in Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        // ARC r17 load paraphrases.
        assert_eq!(
            command_from_text("spin up Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("stick Dirt on the chain").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("rack up Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("seat Nova on the rack").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("cue up Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        assert_eq!(
            command_from_text("plug in Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        assert_eq!(
            command_from_text("chain in Pancake").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("jam Pancake in").as_deref(),
            Some("vst:add:compressor")
        );
        // ARC r19 load paraphrases.
        assert_eq!(
            command_from_text("arm Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("flip on Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("patch in Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        assert_eq!(
            command_from_text("engage Pancake").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("toggle on Pancake").as_deref(),
            Some("vst:add:compressor")
        );
        // ARC r21 load paraphrases.
        assert_eq!(
            command_from_text("wake up Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("summon Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("boot Nova").as_deref(),
            Some("vst:add:eq")
        );
        assert_eq!(
            command_from_text("mount Pancake").as_deref(),
            Some("vst:add:compressor")
        );
        assert_eq!(
            command_from_text("stage Supermassive").as_deref(),
            Some("vst:add:reverb")
        );
        // ARC r24: snap/punch must add, not steal as punchy-kit cues.
        assert_eq!(
            command_from_text("snap on Dirt").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("punch Dirt in").as_deref(),
            Some("vst:add:distortion")
        );
        // ARC r25: drop … onto/on the rack loads; bare drop still removes.
        assert_eq!(
            command_from_text("drop Dirt onto the rack").as_deref(),
            Some("vst:add:distortion")
        );
        assert_eq!(
            command_from_text("drop Nova on the rack").as_deref(),
            Some("vst:add:eq")
        );
        // ARC r27: free-unit loud/quiet/hard/soft are rack knobs, not kit adjectives.
        assert_eq!(
            command_from_text("quiet Dirt").as_deref(),
            Some("vst:bypass:distortion:on")
        );
        assert_eq!(
            command_from_text("make Dirt louder").as_deref(),
            Some("vst:set:distortion:level:70")
        );
        assert_eq!(
            command_from_text("make Dirt quieter").as_deref(),
            Some("vst:set:distortion:level:30")
        );
        assert_eq!(
            command_from_text("make Pancake harder").as_deref(),
            Some("vst:set:compressor:ratio:6")
        );
        assert_eq!(
            command_from_text("make Pancake softer").as_deref(),
            Some("vst:set:compressor:ratio:2")
        );
        // ARC r28: glue + free unit is a load, not squashed-kit.
        assert_eq!(
            command_from_text("glue Dirt onto the rack").as_deref(),
            Some("vst:add:distortion")
        );
        // Bare drop still removes.
        assert_eq!(
            command_from_text("drop Supermassive").as_deref(),
            Some("vst:remove:reverb")
        );
        // Preset recall still wins over a free-plugin load verb.
        assert_eq!(
            command_from_text("load preset called Big Room").as_deref(),
            Some("vst:loadpreset:Big Room")
        );
    }

    #[test]
    fn reads_free_unit_knobs_including_signed_and_spoken_values() {
        assert_eq!(
            command_from_text("set the Nova high band to plus six").as_deref(),
            Some("vst:set:eq:high:6")
        );
        assert_eq!(
            command_from_text("set the Nova mid band to minus three").as_deref(),
            Some("vst:set:eq:mid:-3")
        );
        assert_eq!(
            command_from_text("set the Nova low band to plus two").as_deref(),
            Some("vst:set:eq:low:2")
        );
        assert_eq!(
            command_from_text("set Pancake threshold to minus eighteen").as_deref(),
            Some("vst:set:compressor:threshold:-18")
        );
        assert_eq!(
            command_from_text("set the compressor threshold to -18").as_deref(),
            Some("vst:set:compressor:threshold:-18")
        );
        assert_eq!(
            command_from_text("set Pancake attack to twelve").as_deref(),
            Some("vst:set:compressor:attack:12")
        );
        assert_eq!(
            command_from_text("set Pancake recovery to four hundred").as_deref(),
            Some("vst:set:compressor:release:400")
        );
        assert_eq!(
            command_from_text("set Supermassive length to four").as_deref(),
            Some("vst:set:reverb:time:4")
        );
        assert_eq!(
            command_from_text("set Supermassive tail to three").as_deref(),
            Some("vst:set:reverb:decay:3")
        );
        assert_eq!(
            command_from_text("set Dirt loudness to seventy").as_deref(),
            Some("vst:set:distortion:level:70")
        );
        assert_eq!(
            command_from_text("set Dirt drive to forty").as_deref(),
            Some("vst:set:distortion:amount:40")
        );
        // ARC r11: wet → mix so take fires (not scripture #386).
        assert_eq!(
            command_from_text("set Supermassive wet to forty").as_deref(),
            Some("vst:set:reverb:mix:40")
        );
        // ARC r15: "turn the wet up to sixty on Supermassive" — spoken sixty
        // after "up to", with trailing words after the number.
        assert_eq!(
            command_from_text("turn the wet up to sixty on Supermassive").as_deref(),
            Some("vst:set:reverb:mix:60")
        );
        // ARC r17: named-unit drier is mix, not kit dry.
        assert_eq!(
            command_from_text("make Supermassive drier to ten").as_deref(),
            Some("vst:set:reverb:mix:10")
        );
        // Bare kit "make it drier" stays out of the rack parser.
        assert_eq!(command_from_text("make it drier"), None);
        // ARC r17 / #483: bare length → Supermassive time, clamped.
        assert_eq!(
            command_from_text("set length to one hundred").as_deref(),
            Some("vst:set:reverb:time:8")
        );
        // ARC r19: bare time / mix → Supermassive.
        assert_eq!(
            command_from_text("set time to five").as_deref(),
            Some("vst:set:reverb:time:5")
        );
        assert_eq!(
            command_from_text("set mix to thirty").as_deref(),
            Some("vst:set:reverb:mix:30")
        );
        // Kit-adjective words in a knob ask must still be VST sets, not fall through.
        assert_eq!(
            command_from_text("set reverb decay to 3").as_deref(),
            Some("vst:set:reverb:decay:3")
        );
        // "low" inside "below" must not invent an EQ set.
        assert_eq!(command_from_text("set compressor threshold below"), None);
        // "down to -18" must keep the minus (bare digit after "to" used to drop it).
        assert_eq!(
            command_from_text("bring Pancake threshold down to -18").as_deref(),
            Some("vst:set:compressor:threshold:-18")
        );
        // "drop" + named band/value is a set, not remove (ARC r6).
        assert_eq!(
            command_from_text("drop Nova high to minus one").as_deref(),
            Some("vst:set:eq:high:-1")
        );
        assert_eq!(
            command_from_text("drop Nova low to plus two").as_deref(),
            Some("vst:set:eq:low:2")
        );
        // Bare drop without a knob still removes the unit.
        assert_eq!(
            command_from_text("drop Nova").as_deref(),
            Some("vst:remove:eq")
        );
        assert_eq!(
            command_from_text("drop the compressor").as_deref(),
            Some("vst:remove:compressor")
        );
        // Over-max length clamps in the take command, not only on apply.
        assert_eq!(
            command_from_text("set Supermassive length to thirty").as_deref(),
            Some("vst:set:reverb:time:8")
        );
        assert_eq!(
            command_from_text("set Pancake threshold to minus eighty").as_deref(),
            Some("vst:set:compressor:threshold:-60")
        );
    }

    #[test]
    fn reads_track_voice_knobs_without_stealing_rack_sets() {
        assert_eq!(
            command_from_text("set the kick volume to seventy").as_deref(),
            Some("vst:voice:kick:volume:70")
        );
        assert_eq!(
            command_from_text("set snare tune to forty").as_deref(),
            Some("vst:voice:snare:tune:40")
        );
        assert_eq!(
            command_from_text("set hat decay to twenty-five").as_deref(),
            Some("vst:voice:hat:decay:25")
        );
        assert_eq!(
            command_from_text("set kick tone to fifty-five").as_deref(),
            Some("vst:voice:kick:tone:55")
        );
        assert_eq!(
            command_from_text("set bass drive to thirty").as_deref(),
            Some("vst:voice:bass:drive:30")
        );
        // Dirt drive stays on the rack.
        assert_eq!(
            command_from_text("set Dirt drive to forty").as_deref(),
            Some("vst:set:distortion:amount:40")
        );
        // Talk without a set verb is not a voice write.
        assert_eq!(command_from_text("the kick volume"), None);
    }

    #[test]
    fn applies_track_voice_to_the_saved_song() {
        let (state, said) =
            apply_to_state(empty_state(), "vst:voice:kick:volume:70").unwrap();
        assert!(said.contains("kick volume"), "{said}");
        assert_eq!(state["song"]["tracks"]["kick"]["volume"], 70.0);
        let (state, _) = apply_to_state(state, "vst:voice:snare:tune:40").unwrap();
        assert_eq!(state["song"]["tracks"]["snare"]["tune"], 40.0);
    }

    #[test]
    fn set_replies_use_rack_units_not_hz_or_percent_defaults() {
        // ARC r6 soft fail: length said Hz, threshold said %.
        let (state, _) = apply_to_state(empty_state(), "vst:add:reverb").unwrap();
        let (state, said) = apply_to_state(state, "vst:set:reverb:time:4").unwrap();
        assert!(said.contains("4 s"), "{said}");
        assert!(!said.contains("Hz"), "{said}");
        let (state, said) = apply_to_state(state, "vst:set:reverb:decay:3").unwrap();
        assert!(said.contains("decay is at 3"), "{said}");
        assert!(!said.contains('%'), "{said}");

        let (state, _) = apply_to_state(state, "vst:add:compressor").unwrap();
        let (state, said) = apply_to_state(state, "vst:set:compressor:threshold:-20").unwrap();
        assert!(said.contains("-20 dB"), "{said}");
        assert!(!said.contains("%"), "{said}");
        let (_, said) = apply_to_state(state, "vst:set:compressor:ratio:8").unwrap();
        assert!(said.contains("8:1"), "{said}");
    }

    #[test]
    fn set_clamps_length_to_reverb_time_max() {
        // ARC r8 soft residual: length=30 stored/reported past rack max 8 s.
        let (state, _) = apply_to_state(empty_state(), "vst:add:reverb").unwrap();
        let (state, said) = apply_to_state(state, "vst:set:reverb:time:30").unwrap();
        assert!(said.contains("8 s"), "{said}");
        assert!(!said.contains("30"), "{said}");
        assert_eq!(state["chain"][0]["params"]["time"].as_f64(), Some(8.0));
        let (state, said) = apply_to_state(state, "vst:set:reverb:decay:99").unwrap();
        assert!(said.contains("decay is at 6"), "{said}");
        assert_eq!(state["chain"][0]["params"]["decay"].as_f64(), Some(6.0));
        let (state, _) = apply_to_state(state, "vst:add:delay").unwrap();
        let (state, said) = apply_to_state(state, "vst:set:delay:time:9").unwrap();
        assert!(said.contains("2 s"), "{said}");
        let delay = state["chain"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["effect"] == "delay")
            .unwrap();
        assert_eq!(delay["params"]["time"].as_f64(), Some(2.0));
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

    fn ctx(name: &str) -> RequestContext {
        RequestContext {
            caller: candid::Principal::self_authenticating(name.as_bytes()),
            ..RequestContext::default()
        }
    }

    #[test]
    fn not_ready_opens_refuse_without_parking_the_surface() {
        let c = ctx("test-excel-gated");
        let principal = c.caller.to_text();
        close(&principal);
        let err = open_for(&c, "excel", "open the spreadsheet").expect_err("excel not ready");
        assert!(err.contains("isn't ready"), "{err}");
        assert!(active(&principal).is_none());

        let err = open_for(&c, "image", "open the image editor").expect_err("image not ready");
        assert!(err.contains("isn't ready") || err.contains("capability"), "{err}");
        assert!(active(&principal).is_none());
    }

    #[test]
    fn gated_take_clears_previous_surface_instead_of_leaking_it() {
        let studio = OpenState {
            principal: "p".into(),
            workstation: "music_studio".into(),
            argument: "earlier".into(),
            since: 1,
        };
        // Old bug: any workstation turn with an active surface re-parked it.
        assert_eq!(
            take_command_for("workstations:gated", Some(&studio), "open excel").as_deref(),
            Some("open:software:")
        );
        assert_eq!(
            take_command_for("workstations:opened", Some(&studio), "open music studio").as_deref(),
            Some("open:music_studio:earlier")
        );
        assert_eq!(
            take_command_for("workstations:location", Some(&studio), "where am i"),
            None
        );
    }

    #[test]
    fn gated_open_replaces_active_with_software_center() {
        // Mirrors the Err arm in `handle` without walking beat/VST paths that
        // touch the IC clock off-canister.
        let c = ctx("test-handle-excel-gate");
        let principal = c.caller.to_text();
        close(&principal);
        notice_view(&principal, "music_studio", "earlier").expect("studio");
        assert_eq!(active(&principal).unwrap().workstation, "music_studio");

        let err = open_for(&c, "excel", "open the spreadsheet").expect_err("not ready");
        assert!(err.contains("Excel"), "{err}");
        let _ = notice_view(&principal, "chat", "Software Center");
        let state = active(&principal).expect("software center noticed");
        assert_eq!(state.argument, "Software Center");
        assert_eq!(
            take_command_for("workstations:gated", Some(&state), "open the spreadsheet").as_deref(),
            Some("open:software:")
        );
        close(&principal);
    }

    #[test]
    fn task_questions_answer_without_only_opening() {
        let c = ctx("test-ms-tasks");
        close(&c.caller.to_text());
        let route = super::super::orchestrator::classify("what tasks belong in Music Studio");
        let draft = handle(&c, &route, "what tasks belong in Music Studio");
        assert_eq!(draft.source, "workstations:tasks");
        assert!(draft.text.to_lowercase().contains("kit") || draft.text.contains("voice"), "{}", draft.text);
        assert!(!draft.text.starts_with("Music Studio is open"), "{}", draft.text);
        assert_eq!(
            take_command_for("workstations:tasks", active(&c.caller.to_text()).as_ref(), "what tasks belong in Music Studio"),
            None
        );
    }

    #[test]
    fn software_center_open_parks_open_software_take() {
        let c = ctx("test-sc-open");
        let principal = c.caller.to_text();
        close(&principal);
        notice_view(&principal, "music_studio", "earlier").expect("studio");
        let route = super::super::orchestrator::classify("open the software center");
        let draft = handle(&c, &route, "open the software center");
        assert_eq!(draft.source, "workstations:software_center");
        assert!(draft.text.contains("ten"), "{}", draft.text);
        let state = active(&principal).expect("software center noticed");
        assert_eq!(state.argument, "Software Center");
        assert_eq!(
            take_command_for(
                "workstations:software_center",
                Some(&state),
                "open the software center"
            )
            .as_deref(),
            Some("open:software:")
        );
        close(&principal);
    }
}
