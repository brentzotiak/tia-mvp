//! Module 9 — `workstations.rs`: the 15 workstations and command routing.
//!
//! Tia's "software center": each workstation is a full surface (VST rack, file
//! manager, calendar, browser, …) and a plain-language command has to land on the
//! right one. The spec enumerates all 15 with the commands each accepts
//! (`docs/archive/2025-specs/gospel-intelligence-and-ui-flows.txt`, "ALL
//! WORKSTATIONS IN SOFTWARE CENTER"); the tables below are that list.
//!
//! Status: seam — the routing table is real and testable; opening a workstation
//! needs the front end's `executeUICommand` handler, which is not built yet.
//!
//! Design entry point: `open_workstation` (§12 "Entry points").

use candid::{CandidType, Deserialize};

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

/// Cue table from the spec: the words that put a command in a workstation.
const CUES: &[(Workstation, &[&str])] = &[
    (
        Workstation::VstRack,
        &["reverb", "compressor", "eq ", "delay", "preset", "mix", "vocals", "effects"],
    ),
    (
        Workstation::Files,
        &["file", "folder", "rename", "move ", "copy ", "delete "],
    ),
    (Workstation::Todo, &["todo", "task", "to-do", "checklist"]),
    (Workstation::Calendar, &["calendar", "event", "appointment", "schedule"]),
    (Workstation::Notes, &["note", "notepad", "write down", "jot"]),
    (Workstation::CodeEditor, &["code", "function", "compile", "bug", "script"]),
    (Workstation::TextEditor, &["document", "letter", "resume", "proposal", "edit text"]),
    (Workstation::ImageEditor, &["image", "photo", "crop", "resize", "logo"]),
    (Workstation::VideoEditor, &["video", "clip", "trim", "footage"]),
    (Workstation::AudioEditor, &["audio", "voiceover", "recording", "wav"]),
    (
        Workstation::Browser,
        &["browser", "open the web", "go to http", "website", "tab "],
    ),
    (Workstation::Settings, &["setting", "preference", "profile", "account"]),
    (Workstation::Chat, &["chat", "conversation", "message history"]),
    (
        Workstation::Research,
        &["search for", "research", "look up", "find out about"],
    ),
    (Workstation::Storage, &["storage", "quota", "space left", "backup"] ),
];

/// Which workstation a plain-language command belongs to. The first cue that
/// matches wins; the spec's tables are written most-specific-first for that
/// reason.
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
