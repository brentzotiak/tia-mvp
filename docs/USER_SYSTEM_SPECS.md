# USER SYSTEM SPECIFICATIONS

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

Complete user management system for TIA, including authentication, data storage, permissions, and moderation/flagging.

---

## AUTHENTICATION

### Two Methods

#### 1. Internet Identity (ICP Native)

**Benefits:**
- Pseudonymous (no email required)
- Wallet integration (Plug wallet)
- Native ICP experience
- Secure, decentralized

**Flow:**
```
1. User clicks "Login with Internet Identity"
2. Redirect to Internet Identity service
3. User authenticates (biometric, device auth, etc.)
4. Returns with Principal ID
5. Frontend stores Principal
6. Check if user exists in KIP WASM
7. If new: Create user profile
8. If existing: Load user data
```

**Implementation:**
```javascript
import { AuthClient } from "@dfinity/auth-client";

const authClient = await AuthClient.create();

await authClient.login({
  identityProvider: "https://identity.ic0.app",
  onSuccess: async () => {
    const identity = authClient.getIdentity();
    const principal = identity.getPrincipal().toString();

    // Check user exists
    const userExists = await kipWasmActor.user_exists(principal);
    if (!userExists) {
      await kipWasmActor.create_user(principal, {
        name: "",
        timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
        use_case: "",
      });
    }

    // Load user data
    const userData = await kipWasmActor.get_user(principal);
    setUser(userData);
  }
});
```

#### 2. Email/Password (Traditional)

**Use Cases:**
- Stripe payment flow (requires email for receipt)
- Users unfamiliar with ICP
- Traditional web experience

**Flow:**
```
1. User purchases via Stripe → receives redemption code
2. User creates account with email + password
3. Backend creates Internet Identity for them
4. Links II Principal to email account
5. User can login with email/password OR II
```

**Implementation:**
```javascript
// Sign up after Stripe purchase
async function signUpWithRedemptionCode(email, password, redemptionCode) {
  // Verify redemption code
  const codeValid = await stripeService.verifyRedemptionCode(redemptionCode);
  if (!codeValid) throw new Error("Invalid redemption code");

  // Create Internet Identity (background)
  const ii = await createInternetIdentity();
  const principal = ii.getPrincipal().toString();

  // Create user with email linked
  await kipWasmActor.create_user_with_email(principal, {
    email: email,
    password_hash: hashPassword(password),
    tokens: codeValid.token_amount,
    // ...profile
  });

  // Store credentials
  await authService.storeCredentials(email, password);

  return { principal, email };
}
```

---

## USER DATA STRUCTURE

### Stored in KIP WASM Canister

```rust
pub struct User {
    pub principal: Principal,

    // Profile
    pub profile: UserProfile,

    // Authentication
    pub auth_method: AuthMethod,
    pub email: Option<String>,
    pub password_hash: Option<Vec<u8>>,

    // Tokens
    pub token_balance: u64,
    pub purchase_history: Vec<Purchase>,
    pub usage_history: Vec<UsageLog>,

    // Settings
    pub skills_enabled: Vec<String>,
    pub capabilities: CapabilitySettings,

    // Integrations
    pub integrations: Vec<Integration>,
    pub local_access: LocalAccessSettings,

    // Moderation
    pub violation_log: Vec<Violation>,
    pub lockout_until: Option<u64>,
    pub strike_count: u8,

    // Metadata
    pub created_at: u64,
    pub last_login: u64,
    pub status: UserStatus,
}

pub struct UserProfile {
    pub name: String,
    pub timezone: String,
    pub use_case: String,
}

pub enum AuthMethod {
    InternetIdentity,
    EmailPassword,
    Both,  // Linked account
}

pub enum UserStatus {
    Active,
    Locked,
    Suspended,
    Deleted,
}
```

---

## PERMISSIONS MODEL

### Three Permission Types

#### 1. File Permissions

**Principle:** User grants once, Tia remembers forever

**User Action:**
- User grants folder access via settings
- Stored in `local_access.watch_folders`
- Tia can always read from these folders

**Stored:**
```rust
pub struct LocalAccessSettings {
    pub output_folder: Option<String>,  // Where Tia saves files
    pub input_folder: Option<String>,   // Where user drops files
    pub watch_folders: Vec<String>,     // Additional folders Tia can read
    pub connected_programs: Vec<ProgramConnection>,
}
```

#### 2. Program Permissions

**Principle:** Auto-open if user directs, ask if Tia needs

**Scenarios:**
- **User directs:** "Open Lightburn and load this file" → Auto-open
- **Tia needs:** "I need Lightburn to process this" → Ask first
- **Workflow:** Programs in workflow → Auto-open (user pre-approved)

**Stored:**
```rust
pub struct ProgramConnection {
    pub program_id: String,      // "lightburn", "prusaslicer"
    pub connected: bool,
    pub permissions: Vec<String>, // ["read", "write", "execute"]
    pub auto_launch: bool,       // User pre-approved auto-launch
}
```

#### 3. Integration Permissions

**Principle:** OAuth - user grants, can revoke anytime

**Services:**
- Gmail, Google Drive, Google Calendar
- Dropbox, OneDrive, Outlook
- Dmail, IC Drive (ICP services)

**OAuth Flow:**
```javascript
async function connectGmail() {
  // Step 1: Redirect to Google OAuth
  const authUrl = await bridgeService.getOAuthUrl('gmail');
  window.location.href = authUrl;

  // Step 2: Callback with auth code
  const urlParams = new URLSearchParams(window.location.search);
  const code = urlParams.get('code');

  // Step 3: Exchange code for token
  const tokens = await bridgeService.exchangeOAuthCode('gmail', code);

  // Step 4: Store encrypted in canister
  await kipWasmActor.add_integration(userPrincipal, {
    service_id: 'gmail',
    connected: true,
    oauth_token: encrypt(tokens.access_token),
    permissions: ['read', 'send', 'organize'],
    connected_at: Date.now(),
  });
}
```

---

## MODERATION & FLAGGING SYSTEM

### Strike System (Escalating Timeouts)

**Philosophy:** Educational, not punitive. Clear warnings.

#### Violation Types

```rust
pub enum ViolationType {
    ManipulationAttempt,      // Trying to override Tia's instructions
    ProhibitedResearch,        // Conspiracy theories, etc.
    AccountabilityAvoidance,   // Asking Tia to justify bad behavior
    AbuseHarassment,           // Verbal abuse
}
```

#### Strike Escalation

```
First Violation: ⚠️ WARNING ONLY (no log, no timeout)
- User sees educational message
- No strike recorded
- Clean slate

Strike 1: 1 minute timeout
- Logged to violation_log
- Clear explanation why
- How to avoid

Strike 2: 5 minutes timeout
- Pattern recognized
- Stern warning
- Link to Terms of Service

Strike 3: 30 minutes timeout
- Serious concern
- Encourage reflection
- Offer to contact support

Strike 4: 24 hours timeout + legal review
- Flagged for admin review
- Email sent to user
- Potential account review

Strike 5+: 48 hours timeout + legal action possible
- Admin dashboard notified
- Potential permanent ban
- Legal review if severe
```

#### Reset Policy

**48-hour clean slate:**
- If no violations for 48 hours, next violation → Strike 1 (not 2)
- Encourages improvement
- Fair second chances

#### Implementation

```python
# Backend: flagging_system.py (already exists)
class ViolationDetector:
    def check_for_violations(self, message):
        # Pattern matching for violation types
        # Returns: (is_violation, violation_type)

    def log_violation(self, violation_type, message_verbatim):
        # Determines strike count
        # Calculates timeout
        # Logs to user file
        # Returns: (timeout_minutes, strike_count)
```

**Frontend display:**
```javascript
if (response.locked_out) {
  return (
    <div className="p-8 bg-red-100 border-l-4 border-red-500">
      <h2 className="text-2xl font-bold text-red-700">Account Temporarily Locked</h2>
      <p>Strike {response.strike_count}: {response.violation_type}</p>
      <p>Locked until: {formatTime(response.lockout_until)}</p>
      <p>{response.educational_message}</p>
      <a href="/tos">Review Terms of Service</a>
    </div>
  );
}
```

### Admin Dashboard for Moderation

**Features:**
- View all flagged users
- See violation history (with verbatim messages for legal review)
- Extend lockouts manually
- Permanent ban capability
- Audit trail of all actions

**Access:** Admin Principal only (Brent's account)

---

## USER LIFECYCLE

### 1. Registration

**Internet Identity Path:**
```
1. User → II login
2. Get Principal
3. Check exists → No
4. Create basic profile
5. Grant starter tokens (if promo)
6. Redirect to app
```

**Email/Password Path:**
```
1. User → Stripe purchase
2. Receive redemption code
3. Create account (email + password)
4. Backend creates II for them
5. Link II to email account
6. Grant purchased tokens
7. Redirect to app
```

### 2. Active Use

**Session Management:**
```javascript
// On app load
async function loadUserSession() {
  const principal = await authClient.getIdentity().getPrincipal();

  // Check lockout
  const status = await managerActor.check_user_status(principal);
  if (status.locked_out) {
    showLockoutScreen(status);
    return;
  }

  // Load user data
  const userData = await kipWasmActor.get_user(principal);
  setUser(userData);

  // Load token balance
  const balance = await kipWasmActor.get_balance(principal);
  setTokenBalance(balance);

  // Load KIP memory
  const memories = await vectorDbActor.get_recent_memory(principal, 10);
  setRecentMemories(memories);
}
```

### 3. Token Management

**Balance Tracking:**
- Every request checks balance first
- Token cost calculated before execution
- Deducted after successful completion
- Usage logged for analytics

**Low Balance Handling:**
```javascript
if (tokenBalance < estimatedCost) {
  return (
    <Modal>
      <h2>Insufficient Tokens</h2>
      <p>This action costs ~{estimatedCost} tokens</p>
      <p>Your balance: {tokenBalance}</p>
      <button onClick={() => navigate('/settings/buy-tia')}>
        Buy More Tokens
      </button>
    </Modal>
  );
}
```

### 4. Account Deletion

**GDPR-Compliant:**
```javascript
async function deleteAccount(principal, password) {
  // Step 1: Verify password
  const valid = await authService.verifyPassword(principal, password);
  if (!valid) throw new Error("Invalid password");

  // Step 2: Offer data export
  const exportData = await kipWasmActor.export_user_data(principal);
  downloadFile(exportData, 'tia-data-export.json');

  // Step 3: Delete from all canisters
  await kipWasmActor.delete_user(principal);
  await vectorDbMemory.clear_memory(principal, null); // All time ranges
  await managerActor.remove_user(principal);

  // Step 4: Revoke II delegation
  await authClient.logout();

  // Step 5: Redirect to goodbye page
  navigate('/account-deleted');
}
```

**What Gets Deleted:**
- User profile
- Token balance (forfeited)
- All settings
- All integrations (OAuth revoked)
- All KIP memory
- All conversation history
- All file metadata

**What Remains (Legal Compliance):**
- Purchase records (tax purposes, 7 years)
- Violation logs if legal review (anonymized after 1 year)

---

## MULTI-DEVICE SUPPORT

### Same User, Different Devices

**Synced:**
- Token balance
- Settings (skills, capabilities)
- KIP memory
- Conversation history
- File metadata

**Device-Specific:**
- Local file access (Device A ≠ Device B)
- Program connections (Lightburn on desktop, not laptop)
- Watch folders (local paths)

**Example:**
```javascript
const userData = await kipWasmActor.get_user(principal);

// Synced data
console.log(userData.token_balance);      // Same on all devices
console.log(userData.skills_enabled);     // Same on all devices

// Device-specific data
console.log(userData.local_access.watch_folders); // Might be empty on new device

// User can configure per device
if (userData.local_access.watch_folders.length === 0) {
  promptUserToConfigureLocalFolders();
}
```

---

## ADMIN FUNCTIONS

### Admin Dashboard Features

**User Management:**
```rust
// Admin-only methods in KIP WASM canister
pub fn admin_list_all_users(caller: Principal) -> Result<Vec<UserSummary>, String> {
    if !is_admin(caller) { return Err("Unauthorized"); }
    // Return list of all users
}

pub fn admin_get_user_details(caller: Principal, user_principal: Principal) -> Result<User, String> {
    if !is_admin(caller) { return Err("Unauthorized"); }
    // Return full user details
}

pub fn admin_set_lockout(caller: Principal, user_principal: Principal, until: u64) -> Result<(), String> {
    if !is_admin(caller) { return Err("Unauthorized"); }
    // Manually lock user account
}

pub fn admin_grant_tokens(caller: Principal, user_principal: Principal, amount: u64) -> Result<(), String> {
    if !is_admin(caller) { return Err("Unauthorized"); }
    // Grant tokens (promo, compensation, etc.)
}
```

**Violation Review:**
```javascript
// Admin dashboard
const flaggedUsers = await kipWasmActor.admin_get_flagged_users(adminPrincipal);

flaggedUsers.forEach(user => {
  console.log({
    email: user.email,
    strikes: user.strike_count,
    lastViolation: user.violation_log[user.violation_log.length - 1],
    lockoutUntil: user.lockout_until,
  });

  // Admin actions
  // - View verbatim violation messages
  // - Extend lockout
  // - Permanent ban
  // - Clear violations (false positive)
});
```

---

## SECURITY BEST PRACTICES

### Password Handling
- Never store plaintext
- Bcrypt hashing (backend only)
- Minimum 8 characters, complexity requirements

### OAuth Token Storage
- Encrypted with master.key before storage
- Decryption only in Digital Ocean bridge
- Never returned to frontend
- Revocable anytime

### Principal Verification
- All canister methods verify caller Principal
- Users can only access their own data
- Admin methods check authorized Principal list

### Rate Limiting
- Manager canister enforces per-Principal limits
- Prevent abuse of canister calls
- Token cost naturally rate-limits expensive operations

---

## NEXT STEPS

1. Implement KIP WASM user methods
2. Build authentication flow (II + Email)
3. Implement flagging system integration
4. Create admin dashboard
5. Test multi-device sync
6. Test account deletion flow

---

*User system designed for security, privacy, and scalability*
