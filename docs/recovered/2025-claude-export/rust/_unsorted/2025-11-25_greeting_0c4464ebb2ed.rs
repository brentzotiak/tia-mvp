ACCOUNT CREATION FLOW:

1. USER VISITS: https://identity.ic0.app
   └─ This is Internet Identity (NNS-managed)

2. USER CREATES ANCHOR:
   ├─ Choose authentication method:
   │  ├─ Passkey (Face ID, Touch ID)
   │  ├─ Security Key (YubiKey)
   │  └─ WebAuthn device
   └─ Anchor = Your identity number (e.g., 10000)

3. INTERNET IDENTITY GENERATES:
   ├─ Private key (stored in device, never leaves!)
   ├─ Public key (sent to IC)
   └─ Principal (derived from public key)

4. USER LOGS IN TO TIA:
   ├─ Click "Login with Internet Identity"
   ├─ Redirects to identity.ic0.app
   ├─ Authenticate (Face ID, etc.)
   └─ Returns to TIA with Principal

5. TIA KNOWS WHO YOU ARE:
   └─ Every request includes Principal
   └─ Canister reads: ic_cdk::caller()
