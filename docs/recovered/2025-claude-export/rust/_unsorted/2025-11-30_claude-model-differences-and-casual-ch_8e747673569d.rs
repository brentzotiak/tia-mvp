pub struct Conversations;

impl Conversations {
    pub fn save_message(&mut self, business_id: Principal, conversation_id: String, message: Message) {
        // Get business data
        let business = self.get_business_mut(business_id);
        
        // Get or create conversation
        let conversation = business.conversations
            .active_conversations
            .entry(conversation_id.clone())
            .or_insert(Conversation::new(conversation_id));
        
        // Add message
        conversation.messages.push(message);
        conversation.last_message_at = ic_cdk::api::time();
        
        // Update index for time-based queries
        business.conversations.conversation_index
            .entry(conversation.last_message_at)
            .or_insert(Vec::new())
            .push(conversation.id.clone());
    }
    
    pub fn get_conversation(&self, business_id: Principal, conversation_id: &str) -> Option<&Conversation> {
        let business = self.get_business(business_id);
        business.conversations.active_conversations.get(conversation_id)
    }
}
