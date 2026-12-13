// In Manager Canister - Dynamic cycle allocation
fn calculate_cycles_needed(payload_size: usize) -> u128 {
    // Base cost: 20B cycles
    let base_cycles: u128 = 20_000_000_000;
    
    // Additional cycles per KB: 100M
    let per_kb_cycles: u128 = 100_000_000;
    let kb_size = (payload_size / 1024) as u128;
    
    // Calculate total with 20% buffer
    let total = base_cycles + (per_kb_cycles * kb_size);
    (total as f64 * 1.2) as u128
}

#[update]
async fn call_flask_with_context(
    user: Principal,
    message: String,
    kip_memory: Vec<MemoryChunk>
) -> Result<String, String> {
    // Serialize payload
    let payload = serde_json::json!({
        "user": user.to_string(),
        "message": message,
        "kip_memory": kip_memory
    });
    
    let payload_bytes = payload.to_string().into_bytes();
    let payload_size = payload_bytes.len();
    
    // Check if payload exceeds 2MB limit
    if payload_size > 2_000_000 {
        // Truncate KIP memory to most relevant chunks
        let truncated_kip = truncate_kip_memory(kip_memory, 1_500_000);
        // Recalculate payload
        let new_payload = serde_json::json!({
            "user": user.to_string(),
            "message": message,
            "kip_memory": truncated_kip,
            "truncated": true
        });
        payload_bytes = new_payload.to_string().into_bytes();
        payload_size = payload_bytes.len();
    }
    
    // Calculate cycles dynamically
    let cycles = calculate_cycles_needed(payload_size);
    
    // Make HTTPS outcall with dynamic cycles
    let request = CanisterHttpRequestArgument {
        url: FLASK_URL.to_string(),
        method: HttpMethod::POST,
        body: Some(payload_bytes),
        max_response_bytes: Some(2_000_000),
        transform: None,
        headers: vec![],
    };
    
    match http_request(request, cycles).await {
        Ok((response,)) => {
            Ok(String::from_utf8(response.body).unwrap())
        }
        Err((code, msg)) => {
            Err(format!("HTTP outcall failed: {:?} - {}", code, msg))
        }
    }
}

// Truncate KIP memory to most relevant chunks
fn truncate_kip_memory(
    chunks: Vec<MemoryChunk>,
    max_bytes: usize
) -> Vec<MemoryChunk> {
    let mut truncated = Vec::new();
    let mut current_size = 0;
    
    // Sort by relevance (most recent + highest semantic score)
    let mut sorted = chunks;
    sorted.sort_by(|a, b| {
        b.relevance_score.partial_cmp(&a.relevance_score).unwrap()
    });
    
    for chunk in sorted {
        let chunk_size = chunk.content.len();
        if current_size + chunk_size <= max_bytes {
            truncated.push(chunk);
            current_size += chunk_size;
        } else {
            break;
        }
    }
    
    truncated
}
