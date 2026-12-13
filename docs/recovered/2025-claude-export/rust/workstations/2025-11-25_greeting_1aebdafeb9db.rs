// In Intelligence Canister - THIS IS ALL IT TAKES!

pub fn match_vst_command(query: &str) -> Option<UICommand> {
    let tokens = tokenize(query);
    
    // Pattern: "add [effect]"
    if tokens[0] == "add" {
        return Some(UICommand {
            type: "add_effect",
            effect: tokens[1],  // "Reverb"
            settings: default_settings(),
        });
    }
    
    // That's it! No training!
}
