#[update]
async fn process_query(req: QueryRequest) -> QueryResponse {
    // PARALLEL CALLS - THE KEY!
    let (gospel, scripture, zo, skills, kip) = 
        futures::join!(
            call_gospel(),
            call_scripture(),
            call_zo_reference(),
            call_skills(&user),
            call_kip(&user)
        );
    
    // Build prompt from ALL sources
    let prompt = build_system_prompt(gospel, scripture, zo, skills, kip);
    
    // Call Anthropic
    let response = call_anthropic(prompt, &msg).await;
    
    // Store conversation
    store_conversation(&user, &msg, &response).await;
    
    QueryResponse { text: response, ... }
}
