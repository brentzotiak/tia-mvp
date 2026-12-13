use ic_cdk::caller;
use ic_stable_structures::StableBTreeMap;

// Storage: Principal → User Data
type KIPStorage = StableBTreeMap<Principal, KIPData, Memory>;

// When user calls get_profile()
#[query]
fn get_profile() -> Result<UserProfile, String> {
    // IC automatically provides caller Principal
    let caller = ic_cdk::caller();
    
    // Fetch data ONLY for this Principal
    match get_kip_data(&caller) {
        Some(data) => Ok(data.profile),
        None => Err("Profile not found".to_string()),
    }
}

// When user calls get_tasks()
#[query]
fn get_tasks() -> Result<Vec<Task>, String> {
    let caller = ic_cdk::caller();
    
    // Again, ONLY this user's data
    match get_kip_data(&caller) {
        Some(data) => Ok(data.tasks),
        None => Err("Profile not found".to_string()),
    }
}
