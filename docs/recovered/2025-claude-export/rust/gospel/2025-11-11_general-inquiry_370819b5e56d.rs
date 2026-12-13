use candid::{CandidType, Deserialize};
use ic_cdk::{update, init};
use std::cell::RefCell;
use std::collections::HashMap;

// Message structure
#[derive(Clone, Debug, CandidType, Deserialize)]
pub struct Message {
    role: String,
    content: String,
}

// Stable storage
thread_local! {
    static GOSPEL: RefCell<String> = RefCell::new(String::from("You are Tia, a professional executive assistant."));
    static SCRIPTURE: RefCell<String> = RefCell::new(String::from("Be concise and helpful."));
    static USER_SESSIONS: RefCell<HashMap<String, Vec<Message>>> = RefCell::new(HashMap::new());
}

#[init]
fn init() {
    ic_cdk::println!("Tia canister initialized!");
}

#[update]
fn load_gospel(content: String) {
    GOSPEL.with(|gospel| {
        *gospel.borrow_mut() = content;
    });
}

#[update]
fn load_scripture(content: String) {
    SCRIPTURE.with(|scripture| {
        *scripture.borrow_mut() = content;
    });
}

#[update]
fn get_gospel() -> String {
    GOSPEL.with(|gospel| gospel.borrow().clone())
}

#[update]
fn get_scripture() -> String {
    SCRIPTURE.with(|scripture| scripture.borrow().clone())
}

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
    
    // Call ICP's LLM
    ic_llm::chat(Model::Llama3_1_8B, messages).await
}

#[update]
fn reset_chat(user_email: String) {
    USER_SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&user_email);
    });
}

#[update]
fn health_check() -> String {
    "Tia canister is running on ICP with Llama brain!".to_string()
}

ic_cdk::export_candid!();
