// Right: Principal type
let canister = Principal::from_text("gr5eg-hyaaa-aaaao-a4vha-cai").unwrap();
ic_cdk::call(canister, "method", ()).await; // WORKS!

// Right: Tuple format
let result: CallResult<(String,)> = ic_cdk::call(...).await; // WORKS!

// Right: With await
let result = ic_cdk::call(canister, "method", ()).await; // WORKS!
