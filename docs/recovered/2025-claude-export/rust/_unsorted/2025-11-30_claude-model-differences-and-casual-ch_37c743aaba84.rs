pub struct CannedResponses {
    responses: HashMap<String, String>,
}

impl CannedResponses {
    pub fn add(&mut self, trigger: String, response: String) {
        self.responses.insert(trigger, response);
    }
    
    pub fn get(&self, message: &str) -> Option<String> {
        // Check if message matches canned response
        for (trigger, response) in &self.responses {
            if message.to_lowercase().contains(trigger) {
                return Some(response.clone());
            }
        }
        None
    }
}

// Business configures:
// "Thank you" → "You're welcome! Is there anything else?"
// "Thanks" → "You're welcome! Is there anything else?"
