// Intent routing with CS OS

pub struct Orchestrator {
    cs_os: CustomerServiceOS,
}

impl Orchestrator {
    pub fn classify(&self, message: &str, business: &BusinessData) -> Intent {
        // 1. Check CS OS patterns (FREE!)
        if let Some(pattern) = self.cs_os.pattern_match(message) {
            return Intent::CSPattern(pattern);
        }
        
        // 2. Check if needs escalation
        if self.should_escalate(message, business) {
            return Intent::Escalate;
        }
        
        // 3. Check scraped content
        if self.can_answer_from_scrape(message, business) {
            return Intent::ScrapedContent;
        }
        
        // 4. Needs LLM
        Intent::NeedsLLM
    }
    
    fn should_escalate(&self, message: &str, business: &BusinessData) -> bool {
        // From Customer Service OS escalation triggers
        self.cs_os.check_escalation_triggers(message, business)
    }
}
