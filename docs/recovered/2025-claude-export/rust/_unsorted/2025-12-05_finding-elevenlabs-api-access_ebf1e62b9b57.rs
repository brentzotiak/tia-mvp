#[update]
async fn generate_and_mint_nft(scenario: String) -> Result<String, String> {
    let caller = api::caller();
    
    // Generate image
    let image_url = call_flux_api(prompt).await?;
    
    // Mint as NFT on ICP
    let nft_metadata = NFTMetadata {
        owner: caller,
        character: character.name.clone(),
        timestamp: api::time(),
        image_url: image_url.clone(),
        rarity: calculate_rarity(), // Some poses rarer than others?
    };
    
    let nft_id = mint_nft(nft_metadata).await?;
    
    Ok(format!("Your exclusive NFT: {}", nft_id))
}
