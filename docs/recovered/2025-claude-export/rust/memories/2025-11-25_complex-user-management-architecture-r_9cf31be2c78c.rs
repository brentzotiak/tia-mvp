// ❌ BROKEN (regardless of DB type)
fn search_memories(principal: Principal, ...) 

// ✅ CORRECT (regardless of DB type)  
fn search_memories(...) {
    let caller = ic_cdk::caller();  // Use authenticated identity
}
