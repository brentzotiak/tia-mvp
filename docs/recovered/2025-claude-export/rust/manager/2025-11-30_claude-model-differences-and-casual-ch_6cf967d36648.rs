pub struct CustomerServiceOS {
    patterns: Vec<Pattern>,
    escalation_triggers: Vec<Trigger>,
    data_query_patterns: Vec<DataQueryPattern>,
}

impl CustomerServiceOS {
    pub fn is_data_query(&self, message: &str) -> bool {
        // Pattern matching for queries that need external data
        self.data_query_patterns.iter().any(|p| p.matches(message))
    }
    
    pub fn determine_query_type(&self, message: &str) -> QueryType {
        // "Where is my order #12345?" → QueryType::OrderStatus
        // "What's my balance?" → QueryType::AccountInfo
        // "Do you have blue shirt in stock?" → QueryType::Inventory
        
        for pattern in &self.data_query_patterns {
            if pattern.matches(message) {
                return pattern.query_type.clone();
            }
        }
        
        QueryType::Unknown
    }
}

enum QueryType {
    OrderStatus,
    AccountInfo,
    Inventory,
    ProductInfo,
    SupportTicket,
    Unknown,
}
