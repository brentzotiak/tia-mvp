#[update]
async fn chat(user_email: String, message: String) -> String {
    use ic_llm::{Model, ChatMessage};
    
    let system_context = GOSPEL.with(|g| {
        SCRIPTURE.with(|s| {
            format!("{}\n\n{}", g.borrow(), s.borrow())
        })
    });
    
    // Store user message
    USER_SESSIONS.with(|sessions| {
        let mut sessions = sessions.borrow_mut();
        let history = sessions.entry(user_email.clone()).or_insert_with(Vec::new);
        history.push(Message {
            role: "user".to_string(),
            content: message.clone(),
        });
    });
    
    // Build messages for ic-llm v0.2.0 API
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: system_context,
        },
        ChatMessage {
            role: "user".to_string(),
            content: message,
        },
    ];
    
    // Call ICP's LLM with correct v0.2.0 API
    ic_llm::chat(Model::Llama3_1_8B, messages).await
}
