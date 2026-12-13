YOU DON'T CREATE ENCRYPTION KEYS!

IC DOES IT FOR YOU:
├─ User authenticates with Internet Identity
├─ Private key generated in device
├─ Principal derived from public key
├─ Every canister call signed
└─ IC verifies signature

YOUR CODE:
let caller = ic_cdk::caller(); // ← That's it!
