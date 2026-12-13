pub struct Intelligence;

impl Intelligence {
    pub fn build_context(&self, message: &str, session: &Session) -> Context {
        let mut context = Context::new();
        
        // 1. Website content (always available)
        context.website_info = self.search_website(message, &session.business.website);
        
        // 2. Data source results (if Tier 2+)
        if session.business.tier.level >= 2 {
            context.data_results = self.query_data_sources(message, session);
        }
        
        // 3. Previous messages in conversation
        context.conversation_history = session.conversation.recent_messages(5);
        
        // 4. Business metadata
        context.business_name = session.business.business_name.clone();
        context.industry = session.business.industry.clone();
        
        context
    }
    
    fn query_data_sources(&self, message: &str, session: &Session) -> Vec<DataResult> {
        let mut results = Vec::new();
        
        for data_source in &session.business.data_sources {
            if !data_source.enabled {
                continue;
            }
            
            // Determine if this data source is relevant
            if self.is_relevant_source(message, data_source) {
                let result = self.query_source(message, data_source, session);
                results.push(result);
            }
        }
        
        results
    }
}
