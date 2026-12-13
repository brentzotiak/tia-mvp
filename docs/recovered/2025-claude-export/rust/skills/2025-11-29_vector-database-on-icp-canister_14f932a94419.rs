QUESTION: What if user references conversation from 5 days ago?

CURRENT DOCS DON'T SPECIFY THIS!

RECOMMENDED FLOW:

User: "What did we talk about last week?"
         │
         ▼
KIP checks heap (last 2 days) → NOT FOUND
         │
         ▼
KIP queries USER_DB → FOUND!
         │
         ▼
KIP loads into context → Response includes old conversation
         │
         ▼
KIP DOES NOT cache in heap (would bloat memory)

IMPLEMENTATION:
async fn get_conversation_context(user: Principal, query: &str) -> Context {
    // 1. Check heap (fast)
    let recent = hot_conversations.get(&user);
    
    // 2. If query references old data, fetch from USER_DB
    if needs_old_context(query) {
        let old_convos = ic_cdk::call(
            USER_DB_CANISTER,
            "get_conversations",
            (user, DateRange::LastWeek)
        ).await;
        
        // DON'T cache - just use for this response
        return Context::merge(recent, old_convos);
    }
    
    Context::from(recent)
}
