// Admin-only function
#[update]
fn set_anthropic_api_key(key: String) {
    assert!(is_admin(), "Admin only");
    // Store in stable memory
}
