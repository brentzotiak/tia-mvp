// Intelligence canister calls other canisters:

#[update]
async fn build_system_prompt(user_principal: Principal) -> String {
    // Call Gospel canister
    let gospel: String = ic_cdk::call(
        Principal::from_text("phrj5-oqaaa-aaaao-a4u2a-cai"),
        "get_personality",
        ()
    ).await.unwrap();
    
    // Call Scripture canister  
    let scripture: String = ic_cdk::call(
        Principal::from_text("p4uvy-uiaaa-aaaao-a4uzq-cai"),
        "get_admin_behavior",
        ()
    ).await.unwrap();
    
    // Call Zo Reference canister
    let zo_ref: String = ic_cdk::call(
        Principal::from_text("g77jo-4iaaa-aaaao-a4vbq-cai"),
        "get_methodology",
        ()
    ).await.unwrap();
    
    // Call KIP for user context (by Principal)
    let user_context: String = ic_cdk::call(
        Principal::from_text("khojj-syaaa-aaaao-a4uja-cai"),
        "get_user_context",
        (user_principal,)
    ).await.unwrap();
    
    // Combine everything
    format!("{}\n{}\n{}\n{}", gospel, scripture, zo_ref, user_context)
}
