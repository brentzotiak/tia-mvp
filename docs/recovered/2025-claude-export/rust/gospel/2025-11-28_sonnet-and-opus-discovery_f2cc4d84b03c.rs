// Add logging everywhere
#[update]
async fn my_method() {
    ic_cdk::println!("📥 Method called");
    
    let result = call_other_canister().await;
    
    ic_cdk::println!("✅ Got result: {:?}", result);
}
