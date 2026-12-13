1. USER CREATES ACCOUNT:
   ├─ Goes to identity.ic0.app
   ├─ Creates anchor with Face ID/YubiKey
   ├─ Internet Identity generates Principal
   └─ Private key NEVER leaves device!

2. USER LOGS IN TO TIA:
   ├─ Clicks "Login with Internet Identity"
   ├─ Authenticates with device
   ├─ TIA receives Principal (no password!)
   └─ Frontend stores Principal for session

3. USER MAKES REQUEST (e.g., "get my tasks"):
   ├─ Frontend → KIP canister
   ├─ Request signed with user's private key
   ├─ IC verifies signature
   ├─ KIP canister: ic_cdk::caller() → Principal
   └─ Returns ONLY that Principal's data

4. ISOLATION GUARANTEED:
   ├─ User A cannot access User B's data
   ├─ Even if User A guesses User B's Principal
   ├─ Because signature verification fails!
   └─ IC rejects unauthorized calls

5. DATA AT REST:
   ├─ Stored in stable memory
   ├─ Isolated by Principal
   ├─ IC nodes encrypt data (low-level)
   └─ Only YOUR Principal can access YOUR data
