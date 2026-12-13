#[update]
async fn chat(user_email: String, message: String) -> String {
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
    
    // For now, return placeholder until we figure out ic-llm API
    format!("Tia on ICP received: '{}'\nGospel: {}\n(LLM integration in progress)", 
            message, system_context)
}
