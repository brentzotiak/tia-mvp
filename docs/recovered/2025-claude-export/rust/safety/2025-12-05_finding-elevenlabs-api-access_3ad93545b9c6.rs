#[ic_cdk::update]
async fn send_message(user: Principal, message: String) -> Result<Response> {
    // 1. Safety check (WASM)
    safety_check(&message)?;
    
    // 2. Get session state from memory
    let mut state = get_session_state(user)?;
    
    // 3. Update arousal based on input
    let updated_arousal = calculate_arousal(&state, &message);
    state.arousal = updated_arousal;
    
    // 4. Build Sonnet prompt from state
    let system_prompt = build_system_prompt(&state.character, state.in_pink_room);
    
    // 5. Call Sonnet
    let sonnet_response = call_sonnet_api(&system_prompt, &message).await?;
    
    // 6. Check if photo should be sent
    let should_photo = should_send_photo(&state);
    
    // 7. Return response (+ photo URL if applicable)
    Ok(Response {
        text: sonnet_response,
        photo: if should_photo { Some(generate_photo(&state).await) } else { None },
        arousal: state.arousal,
        icp_remaining: calculate_remaining_icp(user),
    })
}
