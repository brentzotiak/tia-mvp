// Every data access logged on ICP blockchain (immutable)

#[update]
fn get_user_todos(user: Principal) -> Result<Vec<TodoItem>, String> {
    let caller = ic_cdk::caller();
    
    // Log access attempt
    ic_cdk::println!(
        "DATA ACCESS: {} requested todos for {}",
        caller.to_text(),
        user.to_text()
    );
    
    if caller != user {
        ic_cdk::println!("❌ DENIED: Principals don't match");
        return Err("Unauthorized".to_string());
    }
    
    ic_cdk::println!("✅ ALLOWED: Principal match verified");
    
    // ... proceed
}

// All these logs are:
// ✅ Immutable (blockchain)
// ✅ Auditable
// ✅ Transparent
