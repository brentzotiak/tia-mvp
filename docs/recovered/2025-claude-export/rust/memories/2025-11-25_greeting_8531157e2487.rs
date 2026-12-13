KIP STORAGE (StableBTreeMap):

┌────────────────────────────────────────────────────────┐
│ Principal → KIPData                                     │
├────────────────────────────────────────────────────────┤
│                                                         │
│ "r7inp-6aaaa..." → {                                   │
│   profile: { name: "Brent", ... },                     │
│   memories: [...],                                     │
│   tasks: [...]                                         │
│ }                                                       │
│                                                         │
│ "2vxsx-fae..." → {                                     │
│   profile: { name: "Alice", ... },                     │
│   memories: [...],                                     │
│   tasks: [...]                                         │
│ }                                                       │
│                                                         │
│ "3ggw4-aqa..." → {                                     │
│   profile: { name: "Bob", ... },                       │
│   memories: [...],                                     │
│   tasks: [...]                                         │
│ }                                                       │
│                                                         │
└────────────────────────────────────────────────────────┘

WHEN BRENT CALLS get_tasks():
├─ ic_cdk::caller() returns "r7inp-6aaaa..."
├─ KIP fetches ONLY "r7inp-6aaaa..." data
└─ Brent can NEVER access Alice's or Bob's data!

WHEN ALICE CALLS get_tasks():
├─ ic_cdk::caller() returns "2vxsx-fae..."
├─ KIP fetches ONLY "2vxsx-fae..." data
└─ Alice can NEVER access Brent's or Bob's data!

AUTOMATIC ISOLATION! 🔒
