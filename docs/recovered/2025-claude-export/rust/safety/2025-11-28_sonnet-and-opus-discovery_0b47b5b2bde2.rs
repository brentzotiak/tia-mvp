// gospel.wasm - 20 KB (not 100 KB!)

pub struct Gospel {
    // Text prompts from SKILLS DB
    base_prompt: String,
    safety_rules: String,
    examples: Vec<Example>,
}

impl Gospel {
    // Load from SKILLS DB (text files!)
    pub fn load(version: &str) -> Self {
        let prompt_text = SKILLS_DB.get_gospel_text(version);
        Gospel::parse(prompt_text)
    }
    
    // Build LLM prompt
    pub fn build_prompt(&self, user_msg: &str, user_ctx: &UserContext) -> String {
        format!(
            "{base}

{safety}

User: {name}
Projects: {projects}
Trust: {trust}

Examples:
{examples}

User message: {msg}",
            base = self.base_prompt,
            safety = self.safety_rules,
            name = user_ctx.name,
            projects = user_ctx.projects.join(", "),
            trust = user_ctx.trust_level,
            examples = self.format_examples(),
            msg = user_msg,
        )
    }
}
