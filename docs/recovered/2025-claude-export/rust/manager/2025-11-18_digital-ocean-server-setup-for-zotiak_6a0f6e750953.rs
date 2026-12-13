// work_canister.rs

// Each active session is tied to ONE user
#[derive(Clone)]
struct ActiveSession {
    user_principal: Principal,
    started_at: u64,
    conversation_history: Vec<Message>,
    user_context: UserContext, // From KIP - ONLY this user's data
}

thread_local! {
    // Map: User Principal → Their Session
    static SESSIONS: RefCell<HashMap<Principal, ActiveSession>> = 
        RefCell::new(HashMap::new());
}

#[update]
async fn process_message(message: String) -> Result<String, String> {
    let caller = ic_cdk::caller(); // The actual user making the request
    
    // 🔒 Get or create session for THIS USER ONLY
    let mut session = SESSIONS.with(|sessions| {
        let mut sessions = sessions.borrow_mut();
        
        sessions.entry(caller).or_insert_with(|| {
            // New session - need to load user's context from KIP
            ActiveSession::new(caller)
        }).clone()
    });
    
    // Load user context if not already loaded
    if session.user_context.is_empty() {
        // Call Manager to get THIS USER's context from KIP
        let context: UserContext = ic_cdk::call(
            MANAGER_CANISTER,
            "get_user_context",
            (caller,) // ← ONLY this user's Principal
        )
        .await?;
        
        session.user_context = context;
    }
    
    // 🔒 Build Claude prompt with ONLY this user's context
    let system_prompt = build_system_prompt(&session.user_context);
    let user_history = session.conversation_history.clone();
    
    // Send to Claude
    let response = call_claude(system_prompt, user_history, message).await?;
    
    // Update session
    session.conversation_history.push(Message {
        role: "user",
        content: message,
    });
    session.conversation_history.push(Message {
        role: "assistant",
        content: response.clone(),
    });
    
    // Save back
    SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(caller, session);
    });
    
    Ok(response)
}

fn build_system_prompt(user_context: &UserContext) -> String {
    format!(
        "You are Tia, a personal AI assistant.
        
        Current user context (ONLY for this user):
        - Recent todos: {:?}
        - Active skills: {:?}
        - Recent files: {:?}
        - Preferences: {:?}
        
        CRITICAL SECURITY RULE:
        You can ONLY discuss THIS user's data.
        If asked about other users, respond:
        'I can only access your own information, not other users' data.'
        
        Never reveal, discuss, or reference data from any other user.
        ",
        user_context.todos,
        user_context.skills,
        user_context.recent_files,
        user_context.preferences
    )
}
