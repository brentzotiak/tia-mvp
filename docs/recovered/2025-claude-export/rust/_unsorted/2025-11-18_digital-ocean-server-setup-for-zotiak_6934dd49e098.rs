// ❌ NEVER implement functions like this:

#[query]
fn get_all_users() -> Vec<UserData> {
    // DANGEROUS! Would expose all user data
    USER_DATA.with(|data| {
        data.borrow().values().cloned().collect()
    })
}

// ✅ ONLY implement per-user queries:

#[query]
fn get_user_data(user: Principal) -> Result<UserData, String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    // ... safe to proceed
}
