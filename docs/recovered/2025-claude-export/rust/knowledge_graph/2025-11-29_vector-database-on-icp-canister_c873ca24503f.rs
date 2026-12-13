// In KIP

async fn handle_file_upload(user: Principal, file: FileUpload) -> Result<String> {
    // DECISION POINT: Size threshold
    if file.size > 10_000_000 {  // 10 MB
        // INSTANT transfer to USER_DB (inter-canister call)
        let result = ic_cdk::call(
            USER_DB_CANISTER,
            "store_file",
            (user, file.name, file.data)
        ).await;
        
        // Store metadata in Knowledge Graph
        kg_upsert(FileMetadata {
            name: file.name,
            size: file.size,
            location: "USER_DB",
            uploaded_at: now(),
        });
        
        result
    } else {
        // Store in HEAP temporarily
        temp_files.insert(file.id, file.data);
        
        // Store metadata in Knowledge Graph
        kg_upsert(FileMetadata {
            name: file.name,
            size: file.size,
            location: "HEAP",  // Will sync later
            uploaded_at: now(),
        });
        
        Ok(file.id)
    }
}
