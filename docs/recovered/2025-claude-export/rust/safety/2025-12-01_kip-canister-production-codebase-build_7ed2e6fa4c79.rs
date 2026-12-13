// This is literally it
#[update]
async fn chat(user_message: String) -> String {
    // 1. Safety check (WASM, instant)
    if contains_blocked(&user_message) {
        return "Not allowed".to_string();
    }
    
    // 2. Update state (WASM, instant)
    STATE.with(|s| s.borrow_mut().arousal += 1);
    
    // 3. Call Sonnet (HTTPS outcall)
    let response = http_request(
        "https://api.anthropic.com/v1/messages",
        build_sonnet_request(&user_message)
    ).await;
    
    // 4. Return
    response.body
}
