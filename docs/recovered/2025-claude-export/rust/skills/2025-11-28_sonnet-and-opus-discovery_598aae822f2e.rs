// Wrong: String instead of Principal
let canister = "gr5eg-hyaaa-aaaao-a4vha-cai";
ic_cdk::call(canister, "method", ()).await; // FAILS!

// Wrong: Not a tuple
let result: CallResult<String> = ic_cdk::call(...).await; // FAILS!

// Wrong: Missing await
let result = ic_cdk::call(canister, "method", ()); // FAILS!
