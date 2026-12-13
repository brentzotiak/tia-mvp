NOT A SEPARATE CANISTER!

KIP CANISTER:
├─ ... other modules ...
├─ http.rs (new module)
│  ├─ #[update] call_anthropic(prompt) → Response
│  │  ├─ Build request
│  │  ├─ ICP HTTPS outcall
│  │  └─ Return text
│  │
│  └─ #[update] call_flask(cmd) → Response
│     ├─ Route to external Flask
│     └─ Return processed result
│
└─ ... other modules ...

CANDID INTERFACE:
Only KIP functions exposed:
  process_message()
  open_workstation()
  create_file()
  get_conversations()
  etc.

HTTP module is INTERNAL - not exposed to frontend!
