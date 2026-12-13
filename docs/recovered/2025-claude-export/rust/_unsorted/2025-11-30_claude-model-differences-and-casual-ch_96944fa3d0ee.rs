CANISTER CONTROLLER = ADMIN

When you deploy a canister, YOU are the controller.
Controller Principal has special privileges:

┌─────────────────────────────────────────────────────────────┐
│ KIP-KBOT Canister (Rust)                                    │
│                                                             │
│ // Check if caller is controller (admin)                   │
│ fn is_admin() -> bool {                                     │
│     ic_cdk::api::caller() ==                                │
│     ic_cdk::api::id().controller()                          │
│ }                                                           │
│                                                             │
│ // Admin-only functions                                     │
│ #[update]                                                   │
│ fn set_anthropic_api_key(key: String) -> Result {           │
│     assert!(is_admin(), "Admin only");                      │
│     // Set key...                                           │
│ }                                                           │
│                                                             │
│ #[update]                                                   │
│ fn test_bot_as_business(                                    │
│     business_principal: Principal,                          │
│     message: String                                         │
│ ) -> ProcessMessageResponse {                               │
│     assert!(is_admin(), "Admin only");                      │
│     // Process message as if from that business             │
│     self.process_message_internal(business_principal, msg)  │
│ }                                                           │
│                                                             │
│ #[query]                                                    │
│ fn get_all_business_stats() -> Vec<BusinessStats> {         │
│     assert!(is_admin(), "Admin only");                      │
│     // Return all businesses' metrics                       │
│ }                                                           │
└─────────────────────────────────────────────────────────────┘
