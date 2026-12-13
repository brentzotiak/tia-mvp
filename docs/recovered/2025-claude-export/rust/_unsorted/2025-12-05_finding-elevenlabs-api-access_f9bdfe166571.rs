struct PinkRoomNFT {
    girl_name: String,          // "Emma"
    timestamp: u64,             // When you met her
    image_url: String,          // IPFS or ICP storage
    pose: String,               // "bedroom mirror selfie"
    rarity: String,             // "common", "rare", "legendary"
    metadata: String,           // "Met Emma on Dec 6, 2025"
}

#[update]
async fn send_photo_as_nft(
    caller: Principal,
    character: &Character,
    image_url: String,
    pose: String
) -> Result<u64, String> {
    
    // Mint NFT
    let nft_id = nft_canister.mint(PinkRoomNFT {
        girl_name: character.name.clone(),
        timestamp: api::time(),
        image_url,
        pose,
        rarity: calculate_rarity(&pose),
        metadata: format!("Pink Room - {} - {}", character.name, timestamp)
    }).await?;
    
    // Transfer to user's wallet
    nft_canister.transfer(nft_id, caller).await?;
    
    Ok(nft_id)
}
