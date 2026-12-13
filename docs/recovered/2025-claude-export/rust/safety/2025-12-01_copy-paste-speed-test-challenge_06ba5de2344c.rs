// kip/src/lib.rs

// Frontend calls this via ICP JavaScript Agent
#[update]
async fn process_message(
    message: String,
    image_data: Option<Vec<u8>>,
) -> Result<TIAResponse, String> {
    let principal = ic_cdk::caller();  // Browser's identity
    
    // Safety check
    let safety = SafetyWASM::check(&message);
    if let SafetyResult::Block { reason } = safety {
        return Ok(TIAResponse {
            text: reason,
            ui_commands: vec![],
        });
    }
    
    // Load user context
    let user_data = get_user_data(principal)?;
    
    // Route decision
    let route = orchestrator::route_message(&message, &user_data);
    
    match route {
        RouteDecision::GospelCommand(action) => {
            // Execute instantly - NO Anthropic call!
            execute_gospel_command(action, principal)
        }
        
        RouteDecision::AnthropicFull => {
            // Make HTTPS outcall to Anthropic
            let response = call_anthropic_api(
                build_prompt(&user_data, &message)
            ).await?;
            
            // Apply Gospel personality
            let enhanced = Gospel::get().apply_personality(&response);
            
            // Save to Knowledge Graph
            save_to_knowledge_graph(principal, &enhanced)?;
            
            Ok(TIAResponse {
                text: enhanced,
                ui_commands: vec![],
            })
        }
        
        _ => { /* other routes */ }
    }
}

// HTTPS Outcall to Anthropic
async fn call_anthropic_api(prompt: String) -> Result<String, String> {
    let request_body = json!({
        "model": "claude-sonnet-4-20250514",
        "max_tokens": 1000,
        "messages": [
            {
                "role": "user",
                "content": prompt
            }
        ]
    });
    
    let request = CanisterHttpRequestArgument {
        url: "https://api.anthropic.com/v1/messages".to_string(),
        method: HttpMethod::POST,
        headers: vec![
            HttpHeader {
                name: "x-api-key".to_string(),
                value: env!("ANTHROPIC_API_KEY").to_string(),
            },
            HttpHeader {
                name: "anthropic-version".to_string(),
                value: "2023-06-01".to_string(),
            },
            HttpHeader {
                name: "content-type".to_string(),
                value: "application/json".to_string(),
            },
        ],
        body: Some(request_body.to_string().into_bytes()),
        transform: None,
        max_response_bytes: Some(1_000_000),
    };
    
    // Cost: ~230B cycles for HTTPS outcall
    let cycles = 230_949_972_000;
    
    // Management canister handles consensus on response
    let (response,): (CanisterHttpResponsePayload,) = 
        ic_cdk::api::management_canister::http_request::http_request(
            request, 
            cycles
        ).await.map_err(|e| format!("HTTP request failed: {:?}", e))?;
    
    if response.status != 200 {
        return Err(format!("Anthropic API error: {}", response.status));
    }
    
    let body = String::from_utf8(response.body)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;
    
    let parsed: AnthropicResponse = serde_json::from_str(&body)?;
    
    Ok(parsed.content[0].text.clone())
}
