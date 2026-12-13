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
    VstRack,
    Files,
    Todo,
    Calendar,
    Notes,
    CodeEditor,
    TextEditor,
    ImageEditor,
    VideoEditor,
    AudioEditor,
    Browser,
    Settings,
    Chat,
    Research,
    Storage,
}

impl Workstation {
    /// The id the front end routes on.
    pub fn id(&self) -> &'static str {
        match self {
            Workstation::VstRack => "vst_rack",
            Workstation::Files => "files",
            Workstation::Todo => "todo",
            Workstation::Calendar => "calendar",
            Workstation::Notes => "notes",
            Workstation::CodeEditor => "code",
            Workstation::TextEditor => "text",
            Workstation::ImageEditor => "image",
            Workstation::VideoEditor => "video",
            Workstation::AudioEditor => "audio",
            Workstation::Browser => "browser",
            Workstation::Settings => "settings",
            Workstation::Chat => "chat",
            Workstation::Research => "research",
            Workstation::Storage => "storage",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Workstation::VstRack => "VST Rack",
            Workstation::Files => "File Manager",
            Workstation::Todo => "Todo List",
            Workstation::Calendar => "Calendar",
            Workstation::Notes => "Notes / Notepad",
            Workstation::CodeEditor => "Code Editor",
            Workstation::TextEditor => "Text Editor",
            Workstation::ImageEditor => "Image Editor",
            Workstation::VideoEditor => "Video Editor",
            Workstation::AudioEditor => "Audio Editor",
            Workstation::Browser => "Browser / Web",
            Workstation::Settings => "Settings",
            Workstation::Chat => "Chat",
            Workstation::Research => "Search / Research",
            Workstation::Storage => "Storage",
        }
    }

    /// The capability a caller must hold to open this surface. `None` is free.
    pub fn requires(&self) -> Option<&'static str> {
        match self {
            Workstation::ImageEditor => Some("image_generation"),
            Workstation::VideoEditor => Some("video_generation"),
            Workstation::AudioEditor => Some("premium_voice"),
            _ => None,
        }
    }

    pub fn from_id(id: &str) -> Option<Workstation> {
        Self::all().into_iter().find(|w| w.id() == id)
    }

    pub fn all() -> Vec<Workstation> {
        vec![
            Workstation::VstRack,
            Workstation::Files,
            Workstation::Todo,
            Workstation::Calendar,
            Workstation::Notes,
            Workstation::CodeEditor,
            Workstation::TextEditor,
            Workstation::ImageEditor,
            Workstation::VideoEditor,
            Workstation::AudioEditor,
            Workstation::Browser,
            Workstation::Settings,
            Workstation::Chat,
            Workstation::Research,
            Workstation::Storage,
        ]
    }
}

/// Cue table from the spec. Most-specific first: the first cue that matches wins.
const CUES: &[(Workstation, &[&str])] = &[
    (
        Workstation::VstRack,
        &["vst", "reverb", "compressor", "eq ", "delay", "preset", "mix", "vocals", "effects", "beat", "bpm"],
    ),
    (Workstation::Files, &["file", "folder", "rename", "move ", "copy ", "delete "]),
    (Workstation::Todo, &["todo", "to-do", "checklist", "task list"]),
    (Workstation::Calendar, &["calendar", "event", "appointment", "schedule"]),
    (Workstation::Notes, &["note", "notepad", "write down", "jot"]),
    (Workstation::CodeEditor, &["code", "function", "compile", "bug", "script"]),
    (Workstation::TextEditor, &["document", "letter", "resume", "proposal", "edit text"]),
    (Workstation::ImageEditor, &["image", "photo", "crop", "resize", "logo"]),
    (Workstation::VideoEditor, &["video", "clip", "trim", "footage"]),
    (Workstation::AudioEditor, &["audio", "voiceover", "recording", "wav"]),
    (Workstation::Browser, &["browser", "web", "website", "http", "tab "]),
    (Workstation::Settings, &["setting", "preference", "profile", "account"]),
    (Workstation::Chat, &["chat", "conversation", "message history"]),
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

    let Some(id) = id else {
        return Draft {
            text: "I can open any of these: VST Rack, Files, Todo, Calendar, Notes, Code, Text, Image, Video, Audio, Browser, Settings, Chat, Research, Storage. Which one? 💙"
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_plain_commands() {
        assert_eq!(route("add reverb to the vocals").unwrap().id(), "vst_rack");
        assert_eq!(route("open the file manager").unwrap().id(), "files");
        assert_eq!(route("research the new zoning rules").unwrap().id(), "research");
    }

    #[test]
    fn cues_for_tolerates_labels_and_ids() {
        assert_eq!(cues_for("vst rack"), Some("vst_rack".into()));
        assert_eq!(cues_for("browser"), Some("browser".into()));
        assert_eq!(cues_for("the thing with drums"), None);
    }

    #[test]
    fn parses_ui_commands_out_of_prose() {
        let cmds = parse_ui_commands("Sure — opening the notes app so you can write that down.");
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].workstation, "notes");
    }

    #[test]
    fn premium_surfaces_declare_a_capability() {
        assert_eq!(Workstation::VideoEditor.requires(), Some("video_generation"));
        assert_eq!(Workstation::Files.requires(), None);
    }
}
