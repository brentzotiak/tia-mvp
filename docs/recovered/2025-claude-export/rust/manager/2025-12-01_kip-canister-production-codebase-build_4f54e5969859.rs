React:
├─ User logs in with Internet Identity
├─ Gets Principal
├─ Stores Principal in React state
└─ Passes Principal with every canister call

KIP-KBOT:
├─ Receives Principal from caller
├─ Uses Principal as business_id
├─ No session tokens needed
└─ ic_cdk::api::caller() gives you the Principal
