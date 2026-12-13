pub struct Orchestrator {
    cs_os: CustomerServiceOS,
}

impl Orchestrator {
    pub fn classify(&self, message: &str, session: &Session) -> Intent {
        // 1. Check CS OS patterns (FREE!)
        if let Some(pattern) = self.cs_os.pattern_match(message) {
            return Intent::CSPattern(pattern);
        }
        
        // 2. Escalation check
        if self.should_escalate(message, session) {
            return Intent::Escalate;
        }
        
        // 3. Check website content
        if let Some(answer) = self.search_website(message, &session.business.website) {
            return Intent::WebsiteContent(answer);
        }
        
        // 4. Check if needs data source query (Tier 2+)
        if self.needs_data_query(message, session) {
            return Intent::DataQuery(self.determine_data_source(message, session));
        }
        
        // 5. Needs LLM
        Intent::NeedsLLM
    }
    
    fn needs_data_query(&self, message: &str, session: &Session) -> bool {
        // "Where is my order?" → Query orders_db
        // "What's my account balance?" → Query customers_db
        // "Do you have X in stock?" → Query inventory_db
        
        // Check tier first
        if session.business.tier.level < 2 {
            return false;
        }
        
        // Pattern match for data queries
        self.cs_os.is_data_query(message)
    }
}
