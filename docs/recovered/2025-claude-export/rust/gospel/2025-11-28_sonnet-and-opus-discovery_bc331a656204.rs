// gospel.wasm is TINY - just loads prompts!

pub struct Gospel {
    // NOT Rust logic - just TEXT!
    base_personality_prompt: String,
    safety_rules_prompt: String,
    zo_anchors_prompt: String,
    tia_traits_prompt: String,
}

impl Gospel {
    // Load from SKILLS DB (text file, not compiled code!)
    pub fn load() -> Self {
        let base_prompt = SKILLS_DB.get_gospel_prompt("v5.0");
        
        Gospel {
            base_personality_prompt: base_prompt,
            ...
        }
    }
    
    // Build prompt for LLM (no Rust logic!)
    pub fn build_prompt(&self, user_context: &UserContext) -> String {
        format!(
            "{}

User Context: {}

Now respond as Tia.",
            self.base_personality_prompt,
            user_context
        )
    }
}
