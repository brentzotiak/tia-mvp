// Advanced KIP - Index + Buckets

// INDEX CANISTER:
thread_local! {
    // Maps user to bucket canister
    static USER_TO_BUCKET: RefCell<StableBTreeMap<Principal, Principal, Memory>> = 
        RefCell::new(StableBTreeMap::init(memory));
    
    static BUCKETS: RefCell<Vec<Principal>> = 
        RefCell::new(vec![]);
}

#[update]
async fn get_user_data(user: Principal) -> Result<UserData, String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    // Find which bucket has this user's data
    let bucket_canister = USER_TO_BUCKET.with(|map| {
        map.borrow().get(&user)
    });
    
    let bucket = match bucket_canister {
        Some(b) => b,
        None => {
            // Assign to least-full bucket
            assign_user_to_bucket(user).await?
        }
    };
    
    // Call bucket canister
    let data: UserData = ic_cdk::call(
        bucket,
        "get_user_data",
        (user,)
    )
    .await
    .map_err(|e| format!("Bucket call failed: {:?}", e))?;
    
    Ok(data)
}

// BUCKET CANISTER:
thread_local! {
    // Actual data storage
    static USER_DATA: RefCell<StableBTreeMap<Principal, UserData, Memory>> = 
        RefCell::new(StableBTreeMap::init(memory));
}

#[update]
fn put_user_data(user: Principal, data: UserData) -> Result<(), String> {
    // Bucket stores data in stable memory
    USER_DATA.with(|store| {
        store.borrow_mut().insert(user, data);
        Ok(())
    })
}
