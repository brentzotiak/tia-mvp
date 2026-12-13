// manager_canister.rs

use std::collections::HashMap;

// ROUTING TABLES (Manager's Stable Memory)
thread_local! {
    // User → WORK canister (active session)
    static USER_TO_WORK: RefCell<HashMap<Principal, Principal>> = 
        RefCell::new(HashMap::new());
    
    // User → KIP canister (permanent data)
    static USER_TO_KIP: RefCell<StableBTreeMap<Principal, Principal, Memory>> = 
        RefCell::new(StableBTreeMap::init(memory));
    
    // List of WORK canisters (WASM)
    static WORK_CANISTERS: RefCell<Vec<WorkCanisterInfo>> = 
        RefCell::new(vec![]);
    
    // List of KIP canisters (STABLE)
    static KIP_CANISTERS: RefCell<Vec<KipCanisterInfo>> = 
        RefCell::new(vec![]);
}

#[derive(Clone)]
struct WorkCanisterInfo {
    canister_id: Principal,
    active_sessions: u32,
    capacity: u32, // Max 100 concurrent sessions
}

#[derive(Clone)]
struct KipCanisterInfo {
    canister_id: Principal,
    user_count: u32,
    storage_used_gb: u32,
    capacity_gb: u32, // 500GB max
}

// Route user to WORK canister (for active session)
#[update]
async fn route_to_work_canister(user: Principal) -> Principal {
    USER_TO_WORK.with(|map| {
        let mut map = map.borrow_mut();
        
        // Check if user already has active session
        if let Some(work_id) = map.get(&user) {
            return *work_id;
        }
        
        // Find WORK canister with capacity
        WORK_CANISTERS.with(|canisters| {
            let mut canisters = canisters.borrow_mut();
            
            // Find canister with space
            for canister in canisters.iter_mut() {
                if canister.active_sessions < canister.capacity {
                    canister.active_sessions += 1;
                    map.insert(user, canister.canister_id);
                    return canister.canister_id;
                }
            }
            
            // All full - spawn new WORK canister
            let new_work = create_work_canister().await;
            canisters.push(WorkCanisterInfo {
                canister_id: new_work,
                active_sessions: 1,
                capacity: 100,
            });
            map.insert(user, new_work);
            new_work
        })
    })
}

// Route user to KIP canister (for permanent storage)
#[query]
fn route_to_kip_canister(user: Principal) -> Principal {
    USER_TO_KIP.with(|map| {
        let map = map.borrow();
        
        // Check if user already assigned
        if let Some(kip_id) = map.get(&user) {
            return kip_id;
        }
        
        // New user - assign to latest KIP with space
        KIP_CANISTERS.with(|canisters| {
            let canisters = canisters.borrow();
            let latest = canisters.last().unwrap();
            latest.canister_id
        })
    })
}

// Check if need to spawn new KIP canister
#[update]
async fn check_kip_capacity() {
    KIP_CANISTERS.with(|canisters| {
        let mut canisters = canisters.borrow_mut();
        let latest = canisters.last_mut().unwrap();
        
        // If latest KIP is 80% full (400GB), spawn new one
        if latest.storage_used_gb >= 400 {
            let new_kip = create_kip_canister().await;
            canisters.push(KipCanisterInfo {
                canister_id: new_kip,
                user_count: 0,
                storage_used_gb: 0,
                capacity_gb: 500,
            });
            
            ic_cdk::println!("✅ Spawned new KIP canister: {}", new_kip);
        }
    });
}

// Create new WORK canister (WASM)
async fn create_work_canister() -> Principal {
    // Call IC management canister to create new canister
    let canister_id = ic_cdk::api::management_canister::main::create_canister(
        CreateCanisterArgument { settings: None },
        CYCLES_FOR_CANISTER,
    )
    .await
    .unwrap()
    .0
    .canister_id;
    
    // Install WORK canister WASM
    install_code(canister_id, WORK_CANISTER_WASM).await;
    
    canister_id
}

// Create new KIP canister (STABLE)
async fn create_kip_canister() -> Principal {
    let canister_id = ic_cdk::api::management_canister::main::create_canister(
        CreateCanisterArgument { settings: None },
        CYCLES_FOR_CANISTER,
    )
    .await
    .unwrap()
    .0
    .canister_id;
    
    // Install KIP canister WASM (with stable memory)
    install_code(canister_id, KIP_CANISTER_WASM).await;
    
    canister_id
}
