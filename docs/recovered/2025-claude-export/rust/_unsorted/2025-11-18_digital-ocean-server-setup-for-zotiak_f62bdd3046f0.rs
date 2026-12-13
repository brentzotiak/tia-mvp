// File organization in KIP

#[update]
async fn organize_file(file_path: String) -> Result<String, String> {
    let caller = ic_cdk::caller();
    
    // Analyze file
    let filename = extract_filename(&file_path);
    let extension = extract_extension(&filename);
    
    // Get user context from KIP
    let user_data = USER_DATA.with(|data| {
        data.borrow().get(&caller).unwrap()
    });
    
    // Check recent conversations for context
    let recent_context = user_data.conversations
        .last_n_summaries(5);
    
    // Match against learned patterns
    let destination = if let Some(dest) = user_data.patterns
        .file_destinations.get(&filename_pattern(&filename)) {
        dest.clone()
    } else {
        // Ask Tia (Claude) to decide
        let prompt = format!(
            "File: {}\nRecent context: {:?}\nWhere should this go?",
            filename, recent_context
        );
        
        let tia_suggestion = call_claude_api(prompt).await?;
        tia_suggestion
    };
    
    // Move file (frontend handles actual file move)
    // KIP just remembers the metadata
    
    let file_meta = FileMetadata {
        filename: filename.clone(),
        original_path: file_path.clone(),
        organized_path: destination.clone(),
        project: extract_project(&destination),
        date: ic_cdk::api::time(),
        context: recent_context,
    };
    
    // Save to stable memory
    USER_DATA.with(|data| {
        let mut data = data.borrow_mut();
        let mut user_data = data.get(&caller).unwrap();
        user_data.file_index.push(file_meta);
        
        // Learn pattern for next time
        user_data.patterns.file_destinations
            .insert(filename_pattern(&filename), destination.clone());
        
        data.insert(caller, user_data);
    });
    
    Ok(destination)
}
