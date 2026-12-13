// src/lib.rs (Main entry point)
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::StableBTreeMap;

#[update]
pub fn create_business(
    business_name: String,
    email: String,
    website_url: String,
) -> String {
    let principal = ic_cdk::caller();
    let widget_key = generate_widget_key();
    
    let business = BusinessData {
        principal: principal.clone(),
        business_name,
        email,
        website_url,
        widget_key: widget_key.clone(),
        // ... rest of fields
    };
    
    BUSINESSES.insert(principal, business);
    widget_key
}

#[update]
pub fn process_message(widget_key: String, message: String) -> ProcessMessageResponse {
    // Find business by widget_key
    let business = find_business_by_widget_key(&widget_key)?;
    let principal = business.principal;
    
    // Route decision
    let response = orchestrator::process(&business, &message).await?;
    
    // Save conversation
    conversations::save(&principal, &message, &response);
    
    // Track analytics
    analytics::track(&principal, &response);
    
    response
}

#[query]
pub fn get_widget_config(widget_key: String) -> Result<WidgetConfig> {
    let business = find_business_by_widget_key(&widget_key)?;
    Ok(business.widget_config)
}

#[query]
pub fn get_conversations() -> Vec<Conversation> {
    let principal = ic_cdk::caller();
    let business = BUSINESSES.get(&principal)?;
    business.conversations
}

#[update]
pub fn update_widget_config(config: WidgetConfig) {
    let principal = ic_cdk::caller();
    if let Some(mut business) = BUSINESSES.get(&principal) {
        business.widget_config = config;
        BUSINESSES.insert(principal, business);
    }
}

#[query]
pub fn get_analytics() -> BusinessMetrics {
    let principal = ic_cdk::caller();
    let business = BUSINESSES.get(&principal)?;
    business.analytics_cache
}

#[update]
pub fn trigger_scrape() -> String {
    let principal = ic_cdk::caller();
    let business = BUSINESSES.get(&principal)?;
    scraper::trigger_scrape(&business).await?;
    "Scrape triggered".to_string()
}

#[update]
pub fn update_subscription(customer_id: String, tier: u8) {
    // Called by Cloudflare Worker webhook
    if !ic_cdk::caller().to_text().starts_with("cloudflare") {
        ic_cdk::trap("Unauthorized");
    }
    
    // Find business by stripe_customer_id
    for (_, mut business) in BUSINESSES.iter() {
        if business.stripe_customer_id == Some(customer_id.clone()) {
            business.subscription_tier = tier;
            business.subscription_status = "active".to_string();
            BUSINESSES.insert(business.principal, business);
            break;
        }
    }
}

#[query]
pub fn get_system_health() -> SystemHealth {
    if !is_admin() {
        ic_cdk::trap("Unauthorized");
    }
    
    SystemHealth {
        canister_cycles: ic_cdk::api::canister_balance(),
        memory_used_mb: 0, // Would calculate real usage
        total_businesses: BUSINESSES.len(),
        total_messages_24h: 0, // Would track
        error_rate_24h: 0.0,
        avg_response_time_ms: 0,
    }
}

// Heartbeat (every few seconds)
#[post_upgrade]
pub fn post_upgrade() {}

#[pre_upgrade]
pub fn pre_upgrade() {}
