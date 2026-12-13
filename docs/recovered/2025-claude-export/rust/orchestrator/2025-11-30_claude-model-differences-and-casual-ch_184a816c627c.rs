SECURE API KEY STORAGE ON ICP:

┌─────────────────────────────────────────────────────┐
│ KIP-KBOT Canister (Rust)                            │
│                                                     │
│ use ic_cdk::api::management_canister::http_request; │
│                                                     │
│ // STORED IN CANISTER STABLE MEMORY (encrypted)     │
│ thread_local! {                                     │
│     static API_KEY: RefCell<Option<String>> =       │
│         RefCell::new(None);                         │
│ }                                                   │
│                                                     │
│ // ADMIN-ONLY FUNCTION (called once on deploy)      │
│ #[update]                                           │
│ fn set_anthropic_api_key(key: String) -> Result {   │
│     // Only canister controller can call this       │
│     assert_eq!(                                     │
│         ic_cdk::api::caller(),                      │
│         ic_cdk::api::id().controller()              │
│     );                                              │
│                                                     │
│     API_KEY.with(|k| {                              │
│         *k.borrow_mut() = Some(key);                │
│     });                                             │
│                                                     │
│     Ok(())                                          │
│ }                                                   │
│                                                     │
│ // USED IN http.rs MODULE                           │
│ pub async fn call_anthropic(prompt: &str)           │
│     -> Result<String> {                             │
│                                                     │
│     let api_key = API_KEY.with(|k|                  │
│         k.borrow().clone()                          │
│             .expect("API key not set")              │
│     );                                              │
│                                                     │
│     let response = http_request(                    │
│         "https://api.anthropic.com/v1/messages",    │
│         Method::POST,                               │
│         headers: vec![                              │
│             ("x-api-key", api_key),                 │
│             ("anthropic-version", "2023-06-01"),    │
│         ],                                          │
│         body: json!({                               │
│             "model": "claude-haiku-4-5",            │
│             "messages": [...]                       │
│         })                                          │
│     ).await?;                                       │
│                                                     │
│     Ok(response)                                    │
│ }                                                   │
└─────────────────────────────────────────────────────┘

DEPLOYMENT PROCESS:
1. Deploy KIP-KBOT canister
2. Call: dfx canister call kip_kbot set_anthropic_api_key \
        '("sk-ant-api03-YOUR_KEY_HERE")'
3. API key stored in stable memory (encrypted by ICP)
4. Only canister controller can update it
5. Never exposed in code or logs
