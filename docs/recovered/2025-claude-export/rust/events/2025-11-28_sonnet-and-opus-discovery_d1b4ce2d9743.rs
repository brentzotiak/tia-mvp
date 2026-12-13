// In Storage canister

#[update]
async fn upload_file(
    user: Principal,
    filename: String,
    file_data: Vec<u8>
) -> Result<String, String> {
    
    // Get user's tier
    let tier = get_user_tier(user).await;
    let storage_limit = match tier {
        Tier::Standard => 5_000_000_000, // 5GB
        Tier::Creator => 10_000_000_000,  // 10GB
    };
    
    // Check current usage
    let current_usage = get_storage_usage(user).await;
    let file_size = file_data.len() as u64;
    
    if current_usage + file_size > storage_limit {
        // OVER QUOTA!
        
        // Soft limit: Allow 10% overage
        if current_usage + file_size > storage_limit * 1.1 {
            return Err(format!(
                "Storage limit reached! You're using {}GB of {}GB. 
                 Delete files or upgrade to Creator for 10GB.",
                current_usage / 1_000_000_000,
                storage_limit / 1_000_000_000
            ));
        } else {
            // Allow upload but warn
            store_file(user, filename, file_data).await?;
            return Ok(format!(
                "⚠️ File uploaded but you're at {}% capacity. 
                 Consider upgrading or deleting old files.",
                (current_usage * 100) / storage_limit
            ));
        }
    }
    
    // Normal upload
    store_file(user, filename, file_data).await?;
    Ok("File uploaded successfully!".to_string())
}
