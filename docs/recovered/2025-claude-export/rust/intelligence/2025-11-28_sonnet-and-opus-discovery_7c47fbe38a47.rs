// In Intelligence canister

#[update]
async fn process_query(req: QueryRequest) -> QueryResponse {
    
    // Check user's tier from KIP
    let user_tier = get_user_tier(&req.user_principal).await;
    
    // Check if message contains photo/image
    let has_photo = req.message.contains("analyze this image") 
                 || req.ui_state.contains("photo_uploaded");
    
    if has_photo {
        // Check photo API usage this month
        let photo_count = get_photo_api_count(&req.user_principal).await;
        
        match user_tier {
            Tier::Standard => {
                if photo_count >= 10 {  // Monthly limit for Standard
                    return QueryResponse {
                        text: "You've reached your photo API limit for Standard tier. 
                               Upgrade to Creator for unlimited photo analysis!
                               [Upgrade Now]".to_string(),
                        ui_commands: vec![],
                        cost: 0.0,
                    };
                }
            },
            Tier::Creator => {
                // No limit - proceed normally
            }
        }
        
        // Increment counter
        increment_photo_api_count(&req.user_principal).await;
    }
    
    // Continue with normal processing...
}
