// Dual-write pattern (KIP + ANDA-DB)

#[update]
async fn save_user_todos(user: Principal, todos: Vec<TodoItem>) -> Result<(), String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    // 1. Write to KIP (primary, fast)
    let mut user_data = kip.get(&user)?;
    user_data.todos = todos.clone();
    kip.put(&user, user_data)?;
    
    // 2. Write to ANDA-DB (secondary, async)
    // This happens in background, doesn't block user
    ic_cdk::spawn(async move {
        let _ = anda_db.execute(
            "UPDATE users SET todos = ? WHERE principal = ?",
            (todos, user)
        ).await;
        // If this fails, no problem! KIP is source of truth
    });
    
    Ok(())
}

// Reads still come from KIP (fast!)
#[query]
fn get_user_todos(user: Principal) -> Result<Vec<TodoItem>, String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    // Read from KIP only (fast, always consistent)
    let user_data = kip.get(&user)?;
    Ok(user_data.todos)
}

// Admin analytics use ANDA-DB
#[query]
async fn admin_get_users_with_many_todos() -> Result<Vec<UserSummary>, String> {
    // This query would be slow on KIP
    // But fast with ANDA-DB indexes!
    let results = anda_db.query(
        "SELECT principal, COUNT(todos) as count 
         FROM users 
         WHERE todo_count > 10
         ORDER BY count DESC
         LIMIT 100"
    ).await?;
    
    Ok(results)
}
