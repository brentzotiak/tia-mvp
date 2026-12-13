// Pay-per-use ICP consumption

#[update]
async fn enter_pink_room(caller: Principal) -> Result<String, String> {
    // Cost: 0.05 ICP
    let cost = Nat::from(5_000_000u64); // 0.05 ICP in e8s
    
    // Deduct from balance
    deduct_icp(caller, cost).await?;
    
    // Grant Pink Room access
    VIP_USERS.with(|users| {
        users.borrow_mut().insert(caller, api::time() + 3600); // 1 hour
    });
    
    Ok("Welcome to the Pink Room 😏".to_string())
}

#[update]
async fn send_photo(caller: Principal, scenario: String) -> Result<NFT, String> {
    // Cost: 0.1 ICP per photo
    let cost = Nat::from(10_000_000u64);
    
    // Check Pink Room access
    if !check_pink_room_access(caller) {
        return Err("Enter Pink Room first".to_string());
    }
    
    // Deduct ICP
    deduct_icp(caller, cost).await?;
    
    // Generate image (same character description)
    let character = get_active_character(caller)?;
    let image_url = generate_image(&character, scenario).await?;
    
    // Mint as NFT
    let nft = mint_nft(caller, character.name, image_url, scenario).await?;
    
    // Track: She's sent a photo (paces conversation)
    increment_photo_count(caller);
    
    Ok(nft)
}

fn should_send_photo(conversation_heat: u8, time_since_last: u64) -> bool {
    // Don't spam - pace photos based on conversation
    
    // Must wait at least 3 minutes between photos
    if time_since_last < 180 {
        return false;
    }
    
    // Conversation must be hot enough (dirty talk threshold)
    if conversation_heat < 7 {
        return false;
    }
    
    true
}
