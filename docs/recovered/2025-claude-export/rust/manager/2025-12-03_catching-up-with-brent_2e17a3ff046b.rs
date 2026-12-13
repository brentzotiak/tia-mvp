// EVERY API CALL INCLUDES THE KEY

#[update]
pub async fn send_message(key: String, message: String) -> Response {
    // 1. Look up session by key
    let mut session = SESSIONS.get(&key)
        .ok_or("Invalid key")?;
    
    // 2. Update THAT user's conversation
    session.conversation.push(Message {
        role: "user",
        content: message,
    });
    
    // 3. Save back to storage
    SESSIONS.insert(key.clone(), session.clone());
    
    // 4. Generate response for THIS user only
    let response = generate_response(&session.conversation).await?;
    
    // 5. Update THAT user's conversation again
    session.conversation.push(Message {
        role: "assistant", 
        content: response.clone(),
    });
    
    SESSIONS.insert(key, session);
    
    Ok(response)
}
