use ic_cdk_macros::*;
use candid::CandidType;
use serde::Deserialize;

// Simple Gospel structure
#[derive(CandidType, Deserialize, Clone)]
pub struct Gospel {
    pub core_prompt: String,
    pub version: u64,
}

// Store gospel in thread-local storage
use std::cell::RefCell;
thread_local! {
    static GOSPEL: RefCell<Gospel> = RefCell::new(Gospel {
        core_prompt: String::from("You are Tia, an AI assistant."),
        version: 1,
    });
}

// Get gospel (anyone can call)
#[query]
fn get_gospel() -> Gospel {
    GOSPEL.with(|g| g.borrow().clone())
}

// Get version (anyone can call)
#[query]
fn get_version() -> u64 {
    GOSPEL.with(|g| g.borrow().version)
}

// Update gospel (for now, anyone can call - we'll add admin later)
#[update]
fn update_gospel(new_prompt: String) -> String {
    GOSPEL.with(|g| {
        let mut gospel = g.borrow_mut();
        gospel.core_prompt = new_prompt;
        gospel.version += 1;
    });
    "Gospel updated!".to_string()
}
