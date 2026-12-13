// Canister → Flask: Asymmetric encryption (RSA)
// Flask → Canister: Symmetric encryption (AES-256)

// In Manager Canister
use ic_cdk::api::management_canister::http_request::{
    CanisterHttpRequestArgument, HttpMethod, HttpHeader,
};

// Store Flask public key in canister
thread_local! {
    static FLASK_PUBLIC_KEY: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

#[update]
fn set_flask_public_key(public_key: Vec<u8>) -> Result<(), String> {
    let caller = ic_cdk::caller();
    if !is_admin(caller) {
        return Err("Only admin can set public key".to_string());
    }
    
    FLASK_PUBLIC_KEY.with(|key| {
        *key.borrow_mut() = public_key;
    });
    
    Ok(())
}

async fn call_flask_encrypted(payload: String) -> Result<String, String> {
    // 1. Encrypt payload with Flask's public key (RSA)
    let public_key = FLASK_PUBLIC_KEY.with(|k| k.borrow().clone());
    let encrypted_payload = rsa_encrypt(&payload.into_bytes(), &public_key);
    
    // 2. Generate one-time AES key for response
    let aes_key = generate_random_aes_key();
    
    // 3. Send both encrypted payload + AES key (encrypted with RSA)
    let request_body = serde_json::json!({
        "encrypted_payload": base64_encode(&encrypted_payload),
        "response_key": base64_encode(&rsa_encrypt(&aes_key, &public_key))
    });
    
    // 4. Make HTTPS outcall
    let response = http_request(CanisterHttpRequestArgument {
        url: FLASK_URL.to_string(),
        method: HttpMethod::POST,
        body: Some(request_body.to_string().into_bytes()),
        max_response_bytes: Some(2_000_000),
        transform: None,
        headers: vec![],
    }, 20_000_000_000).await?;
    
    // 5. Decrypt response using AES key
    let encrypted_response = base64_decode(&response.0.body);
    let decrypted = aes_decrypt(&encrypted_response, &aes_key);
    
    Ok(String::from_utf8(decrypted).unwrap())
}
