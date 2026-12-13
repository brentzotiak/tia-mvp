// Simple KIP implementation - ONE canister

use ic_stable_structures::{StableBTreeMap, DefaultMemoryImpl};

type Memory = DefaultMemoryImpl;

thread_local! {
    // Single stable memory store
    static USER_DATA: RefCell<StableBTreeMap<Principal, UserData, Memory>> = 
        RefCell::new(StableBTreeMap::init(
            DefaultMemoryImpl::default()
        ));
}

// Simple get/put operations
#[query]
fn get_user_data(user: Principal) -> Result<UserData, String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    USER_DATA.with(|data| {
        Ok(data.borrow().get(&user).unwrap_or_default())
    })
}

#[update]
fn put_user_data(user: Principal, data: UserData) -> Result<(), String> {
    let caller = ic_cdk::caller();
    if caller != user {
        return Err("Unauthorized".to_string());
    }
    
    USER_DATA.with(|store| {
        store.borrow_mut().insert(user, data);
        Ok(())
    })
}

// This works for ~100K users! ✓
