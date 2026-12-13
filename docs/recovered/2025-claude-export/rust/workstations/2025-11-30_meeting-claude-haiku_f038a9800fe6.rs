#[derive(CandidType, Deserialize, Clone, Debug)]
pub enum UICommand {
    // ROUTING COMMANDS
    OpenWorkstation { 
        name: String,  // "music_studio", "code_editor", etc
        params: WorkstationParams,  // What to load?
    },
    NavigateTo { page: String },  // "chat", "files", "browser", etc
    CreateFile { name: String, content: Vec<u8>, file_type: FileType },
    
    // LOCAL EXECUTION (Gospel-based)
    ExecuteGospelCommand { 
        workstation: String,
        command: String,  // "add_reverb", "set_mix_50", etc
        params: Option<String>,
    },
    
    // CELEBRATION/FEEDBACK
    ShowConfetti,
    ShowNotification { title: String, message: String },
    PlayAudio { audio_data: Vec<u8> },
    
    // etc
}
