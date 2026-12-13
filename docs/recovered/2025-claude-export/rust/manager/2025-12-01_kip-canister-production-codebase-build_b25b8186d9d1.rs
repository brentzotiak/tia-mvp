fn should_send_photo(state: &SessionState) -> bool {
    // Must be in Pink Room
    if !matches!(state.phase, SessionPhase::PinkRoom | SessionPhase::Climax) {
        return false;
    }
    
    // First photo always on entry
    if state.photos_sent == 0 {
        return true;
    }
    
    // Minimum 3 messages between photos
    if state.messages_since_photo < 3 {
        return false;
    }
    
    // Minimum 90 seconds between photos
    let now = ic_cdk::api::time();
    if now - state.last_photo_time < 90_000_000_000 { // nanoseconds
        return false;
    }
    
    // Higher arousal = higher chance
    let chance = match state.arousal {
        0..=3 => 0.1,
        4..=6 => 0.3,
        7..=8 => 0.5,
        9..=10 => 0.7,
        _ => 0.1
    };
    
    random() < chance
}

fn get_photo_scenario(state: &SessionState) -> String {
    match state.arousal {
        0..=2 => "topless mirror selfie, bedroom, casual flirty".into(),
        3..=4 => "lingerie selfie, black lace, lying on bed".into(),
        5..=6 => "touching herself, hand on thigh, teasing".into(),
        7..=8 => "shower selfie, steamy glass, sensual".into(),
        9..=10 => "nude tasteful, intimate, passionate".into(),
        _ => "casual selfie".into()
    }
}
