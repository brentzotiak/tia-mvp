// In KIP-KBOT lib.rs

// Hardcode admin principal (yours from II)
const ADMIN_PRINCIPAL: &str = "xmpl7-...-your-ii-principal-cai";

// Check if caller is admin
fn is_admin() -> bool {
    ic_cdk::api::caller().to_text() == ADMIN_PRINCIPAL
}

// Check if caller is business owner
fn is_business_owner(business: &BusinessData) -> bool {
    ic_cdk::api::caller() == business.principal
}

// Example usage in create_business
#[update]
fn create_business(
    business_name: String,
    email: String,
    website_url: String,
) -> String {
    let principal = ic_cdk::api::caller();  // From II!
    
    // Create BusinessData
    let widget_key = generate_widget_key();
    let business = BusinessData {
        principal,
        business_name,
        email,
        website_url,
        widget_key: widget_key.clone(),
        // ... rest of fields
    };
    
    // Store in StableBTreeMap
    BUSINESSES.with(|b| {
        b.borrow_mut().insert(principal, business);
    });
    
    // Trigger scrape
    trigger_scrape_internal(&website_url);
    
    widget_key
}

// Example usage in get_business
#[query]
fn get_business() -> Option<BusinessData> {
    let principal = ic_cdk::api::caller();
    
    BUSINESSES.with(|b| {
        b.borrow().get(&principal)
    })
}

// Example usage in admin function
#[query]
fn admin_get_all_businesses() -> Vec<BusinessData> {
    assert!(is_admin(), "Admin only");
    
    BUSINESSES.with(|b| {
        b.borrow().iter().map(|(_, v)| v).collect()
    })
}
