use candid::{CandidType, Deserialize};
use ic_cdk::{query, update, init};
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

#[query]
fn get_gospel() -> String {
    GOSPEL.with(|gospel| gospel.borrow().clone())
}

#[query]
fn get_scripture() -> String {
    SCRIPTURE.with(|scripture| scripture.borrow().clone())
}

#[update]
async fn chat(user_email: String, message: String) -> String {
    let system_context = GOSPEL.with(|g| {
        SCRIPTURE.with(|s| {
            format!("Gospel: {}\nScripture: {}", g.borrow(), s.borrow())
        })
    });
    
    USER_SESSIONS.with(|sessions| {
        let mut sessions = sessions.borrow_mut();
        let history = sessions.entry(user_email.clone()).or_insert_with(Vec::new);
        history.push(Message {
            role: "user".to_string(),
            content: message.clone(),
        });
    });
    
    format!("Tia received: '{}'\nContext: {}\n(LLM integration pending)", message, system_context)
}

#[update]
fn reset_chat(user_email: String) {
    USER_SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&user_email);
    });
}

#[query]
fn health_check() -> String {
    "Tia canister is running!".to_string()
}

ic_cdk::export_candid!();
