use candid::CandidType;
use ic_cdk::update;

#[update]
async fn chat(message: String) -> String {
    // Just call ICP's LLM and return result
    // Flask will handle Gospel/Scripture
    
    // Placeholder until we get ic-llm working
    format!("ICP Llama received: {}", message)
}

#[update]
fn health_check() -> String {
    "ICP Llama proxy is running!".to_string()
}

ic_cdk::export_candid!();
