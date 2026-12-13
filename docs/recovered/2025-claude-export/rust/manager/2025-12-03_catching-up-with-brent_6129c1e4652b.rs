#[update]
async fn handle_stripe_webhook(payment_intent_id: String, amount: u64) -> Vec<String> {
    // Verify this is a valid Stripe webhook (signature check)
    
    // Determine how many sessions based on amount
    let session_count = match amount {
        2000 => 5,   // $20.00 = 5 sessions
        1500 => 3,   // $15.00 = 3 sessions (if we offer this)
        3500 => 10,  // $35.00 = 10 sessions (if we offer this)
        _ => return vec![],
    };
    
    let timestamp = ic_cdk::api::time();
    let mut keys = vec![];
    
    for i in 0..session_count {
        let key = generate_crypto_key(&payment_intent_id, timestamp, i);
        keys.push(key);
    }
    
    // Email keys to user
    send_email_with_keys(&keys).await;
    
    keys
}

fn generate_crypto_key(payment_id: &str, timestamp: u64, index: u8) -> String {
    let data = format!("{}-{}-{}", payment_id, timestamp, index);
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    hasher.update(CANISTER_SECRET.as_bytes());
    let hash = hasher.finalize();
    
    // Format: zenmaster_[16-char-hash]_[timestamp]_[index]
    format!("zenmaster_{:x}_{}_{}", 
        &hash[..8],  // First 8 bytes as hex = 16 chars
        timestamp, 
        index
    )
}
