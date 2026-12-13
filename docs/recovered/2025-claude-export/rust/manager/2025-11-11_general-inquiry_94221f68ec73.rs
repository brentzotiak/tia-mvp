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
    
    // Call ICP's LLM
    match ic_llm::chat(Model::Llama3_1_8B)
        .with_messages(vec![
            ChatMessage::System { content: system_context },
            ChatMessage::User { content: message },
        ])
        .send()
        .await
    {
        Ok(response) => response.content,
        Err(e) => format!("LLM Error: {:?}", e)
    }
}
