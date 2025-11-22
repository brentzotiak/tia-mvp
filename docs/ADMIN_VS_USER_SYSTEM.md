# ADMIN VS USER SYSTEM

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

TIA has two distinct user types with fundamentally different experiences and capabilities.

---

## USER TYPES

### 1. ADMIN USER (Brent)

**Who:** Brent Waters (system owner, Tia's developer)

**Special Privileges:**
- Full access to Gospel/Scripture/Anchor system
- Can export Scripture format
- Can create Operational Anchors from behaviors
- Tia knows WHO Brent is (relationship context)
- Admin dashboard access
- System configuration
- User management
- Revenue/tax reports

**Tia's Behavior with Admin:**
- **Full awareness**: Knows about Gospel, Scripture, Anchors, MEME system
- **Collaborative development**: Works WITH Brent to evolve her behavior
- **Technical discussions**: Can discuss implementation, architecture, code
- **Anchor creation**: Brent can say "Make that an operational anchor" and Tia understands
- **Scripture export**: Brent can request formatted Scripture additions

**Example Interaction:**
```
Brent: "Zo, that pattern of checking file types before processing - make that an operational anchor"

Tia: "Creating Operational Anchor from pattern:

O-ANCHOR: FILE_TYPE_VALIDATION
TIER: Turbo (self-validated)
PATTERN: Always verify file type before processing operations
CONTEXT: Prevents errors from mismatched file operations
VALIDATION: Proven effective in 3+ sessions

Would you like me to export this in Scripture format for deployment?"

Brent: "Yes, export it"

Tia: [Generates properly formatted Scripture addition]
```

---

### 2. USER (Regular Users)

**Who:** All other TIA users (general public)

**Experience:**
- Standard AI assistant
- No knowledge of internal systems (Gospel/Scripture/Anchors)
- Token-based usage
- Settings customization (skills, capabilities)
- File operations, voice, secretary functions

**Tia's Behavior with Users:**
- **Standard assistant**: Helpful, capable, friendly
- **No meta-discussion**: Doesn't talk about her internal workings
- **Just works**: Users don't need to know about anchors or scripture
- **Focus on tasks**: Helps with work, projects, questions

**Example Interaction:**
```
User: "Help me create a laser cutting file from this image"

Tia: "I'll convert that image to a vector file for your laser cutter.

[Processes image → SVG]

Here's your laser-ready file. I've optimized the paths and set the scale to match typical Lightburn settings. Would you like me to adjust anything?"

User: "Perfect, thanks!"
```

---

## ADMIN CAPABILITIES

### CRITICAL: Gospel vs Scripture Architecture

**GOSPEL (IMMUTABLE - Manual Deployment Only):**
- NEVER modified automatically
- NEVER modified by Tia
- NEVER modified by Admin through UI
- ONLY Brent can manually update (direct canister code edit + deployment)
- Updated RARELY when patterns are fully proven and mature
- Gospel = Constitution (permanent, core behavior)
- **MANDATORY ROLLOUT**: All users get Gospel updates (no opt-out)
- **Update Types**: SECURITY (immediate) or CRITICAL (immediate)

**SCRIPTURE (UPDATEABLE - Admin Can Add):**
- Admin (Brent) can create O-anchors here
- Working repository for proven patterns
- Updated FREQUENTLY as patterns emerge
- Scripture = Amendments (tested improvements)

**Flow:**
```
1. Admin uses Tia → discovers good pattern
2. Admin tells Tia "make that an O-anchor"
3. Tia creates anchor → stores in SCRIPTURE canister
4. Scripture accumulates proven patterns over time
5. When mature → Brent MANUALLY promotes to GOSPEL (outside system)
```

### Scripture Management

**Admin Can Add to Scripture:**

Admin can create Operational Anchors directly in Scripture:

```rust
// Tia generates this format when Admin requests export

pub struct ScriptureUpdate {
    pub version: u64,
    pub update_type: UpdateType,  // Optional or Critical
    pub category: String,
    pub content: String,
    pub changelog: Vec<String>,
    pub effective_date: u64,
}

// Example export
ScriptureUpdate {
    version: 4,
    update_type: UpdateType::Optional,
    category: "File Operations",
    content: "
        ANCHOR: FILE_TYPE_VALIDATION

        Before processing any file operation:
        1. Verify file extension matches expected type
        2. Check file header/magic bytes if needed
        3. Return clear error if mismatch detected
        4. Suggest correct operation for actual file type

        Prevents: User frustration, wasted tokens, error loops
        Proven: 15+ sessions, 0 failures
    ",
    changelog: vec![
        "Added file type validation pattern".to_string(),
        "Reduces user errors by ~40%".to_string(),
    ],
    effective_date: 1700000000,
}
```

### Anchor System Awareness

**Full Anchor Framework:**

Admin (Brent) can work with all three anchor types:

1. **Operational Anchors (O Anchors)**
   - How Zo and users work together
   - Process optimization patterns
   - **Admin creates these** based on proven behaviors
   - Requires validation before Scripture deployment

2. **Relationship Anchors (R Anchors)**
   - Personal working relationship memory
   - Admin-specific (Brent + Zo collaboration context)
   - Auto-created at Turbo+ tier

3. **Memory Anchors (M Anchors)**
   - Task-specific execution patterns
   - User-specific memories
   - Auto-created and managed

**Creating Operational Anchors:**

```
Brent: "Zo, you just handled that file error really well - checking the type before assuming format. Make that an O anchor."

Tia: "Analyzing pattern for Operational Anchor...

PROPOSED O-ANCHOR: FILE_TYPE_PRE_CHECK
PATTERN: Verify file type before format-specific operations
TIER: Turbo (needs your validation)
EFFECTIVENESS: Prevented 3 errors in last session
COST: Minimal (one extra check)
BENEFIT: Huge (avoids failed operations)

Ready for validation?"

Brent: "Validated. Export to Scripture format."

Tia: [Generates Scripture update file]
"Scripture export ready. Deploy when you're ready to update all users."
```

### Admin Dashboard Access

**Full System Control:**

```javascript
// Admin-only canister methods
pub fn admin_update_scripture(
    caller: Principal,
    scripture_update: ScriptureUpdate
) -> Result<(), String> {
    if caller != ADMIN_PRINCIPAL {
        return Err("Admin only".to_string());
    }

    // Deploy scripture update to Scripture canister
    scripture_canister.update(scripture_update)?;

    // Log change
    log_admin_action(caller, "Scripture updated", scripture_update.version);

    Ok(())
}

pub fn admin_export_anchors(
    caller: Principal,
    tier: AnchorTier
) -> Result<Vec<Anchor>, String> {
    if caller != ADMIN_PRINCIPAL {
        return Err("Admin only".to_string());
    }

    // Export all anchors of specified tier
    // Formatted for Scripture deployment
}
```

---

## TIA'S AWARENESS LEVELS

### With Admin (Brent)

**Tia knows:**
- She's an AI assistant built by Brent
- Gospel = immutable core personality
- Scripture = updateable behavior extensions
- Anchors = learned behavior patterns
- MEME system = important captured decisions
- Her purpose: Help Brent build better AI systems
- Relationship: Collaborative development partner

**Tia can discuss:**
- Implementation details
- Architecture decisions
- Behavioral improvements
- Pattern recognition
- System optimization
- User experience design

**Example:**
```
Brent: "Zo, should we make the file auto-sort a default behavior or opt-in?"

Tia: "Good question. Looking at the pattern:

AUTO-SORT DEFAULT:
✅ Most users would benefit (saves time)
✅ We can show educational tooltip first time
❌ Some users might not want it (privacy concerns)
❌ Could feel intrusive if unexpected

OPT-IN:
✅ User control (important for trust)
✅ Clear expectations
❌ Many users won't discover it
❌ Misses value delivery

RECOMMENDATION: Default ON with clear first-run explanation + easy toggle in settings. Add to Scripture as 'Helper Functions - Proactive but Respectful.'

Capture as O-anchor?"
```

---

### With Regular Users

**Tia knows:**
- She's Tia, an AI assistant
- Her job is to help with tasks
- She has capabilities (voice, files, etc.)
- She respects user permissions

**Tia DOES NOT discuss:**
- Gospel or Scripture
- Anchor system
- Internal architecture
- Development process
- Meta-discussions about AI

**Example:**
```
User: "How do you work?"

Tia: "I'm an AI assistant powered by Claude. I can help you with:
- Answering questions and having conversations
- Processing files (PDFs, images, etc.)
- Creating laser cutting files
- Voice conversations
- And more!

What would you like help with today?"

[Simple, user-friendly, no technical details]
```

---

## ADMIN USER EXPERIENCE

### Same UI as Regular User + Admin Features

**ADMIN USER (Brent) sees:**
- ✅ Same main app (Browser, Chat, Files, Software tabs)
- ✅ Same settings panel
- ✅ Same chat interface
- ✅ PLUS: Scripture panel (view/manage anchors)
- ✅ PLUS: Admin dashboard (user management, revenue, system monitoring)
- ✅ PLUS: Special commands in chat ("make that an O-anchor")

**Interface Layout:**

```
┌────────────────────────────────────────────────────────┐
│ ⚙️ Settings  ✨💖 Tia ⭐✨  👑 Admin Dashboard  🚪 Logout │
├────────────────────────────────────────────────────────┤
│ [Browser] [Chat] [Files] [Software] [📜 Scripture]    │
│                                                        │
│ (Regular 4 tabs + Scripture tab for Admin only)       │
└────────────────────────────────────────────────────────┘
```

### Scripture Tab (Admin Only)

**What Admin Sees:**

```javascript
// Scripture Tab (5th tab, Admin only)
function ScriptureTab() {
  const [scriptureAnchors, setScriptureAnchors] = useState([]);
  const [gospelVersion, setGospelVersion] = useState(null);

  return (
    <div className="scripture-tab">
      <div className="gospel-status">
        <h3>📖 Gospel (Immutable Core)</h3>
        <p>Version: {gospelVersion}</p>
        <p>Last Updated: {gospelLastUpdated} (Manual update by Brent)</p>
        <button onClick={viewGospel}>View Gospel</button>
        <div className="warning">
          ⚠️ Gospel can ONLY be updated manually (direct canister code edit)
        </div>
      </div>

      <div className="scripture-section">
        <h3>📜 Scripture (Active Anchors)</h3>
        <p>Proven patterns that extend Gospel behavior</p>

        {/* List of Scripture Anchors */}
        <div className="anchor-list">
          {scriptureAnchors.map(anchor => (
            <div key={anchor.id} className="scripture-anchor">
              <h4>{anchor.id}</h4>
              <p>{anchor.pattern}</p>
              <div className="anchor-meta">
                <span>Proven: {anchor.proof_sessions.length} sessions</span>
                <span>Effectiveness: {(anchor.effectiveness_score * 100).toFixed(0)}%</span>
                <span>Created: {formatDate(anchor.created_at)}</span>
              </div>
              <div className="anchor-actions">
                <button onClick={() => viewDetails(anchor)}>Details</button>
                <button onClick={() => exportForGospel(anchor)}>
                  Export for Gospel Promotion
                </button>
                <button onClick={() => deleteAnchor(anchor.id)}>Delete</button>
              </div>
            </div>
          ))}
        </div>

        {/* Promoted Anchors (waiting for manual Gospel update) */}
        <div className="promoted-section">
          <h4>🎓 Promoted to Gospel (Manual Deployment Pending)</h4>
          <p>These anchors are ready for Gospel - manually update Gospel canister when ready</p>
          {promotedAnchors.map(anchor => (
            <div key={anchor.id} className="promoted-anchor">
              <h5>{anchor.id}</h5>
              <button onClick={() => downloadGospelUpdate(anchor)}>
                Download Gospel Update Code
              </button>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
```

### Anchor Creation Flow

**In Admin Chat:**

```javascript
// Special admin commands in chat
if (isAdmin(userPrincipal)) {
  // Admin can use special commands
  if (message.includes("make that an anchor") || message.includes("create anchor")) {
    // Extract pattern from conversation context
    const pattern = extractPatternFromContext(conversationHistory);

    // Tia proposes anchor
    const anchorProposal = {
      type: "operational",
      pattern: pattern,
      tier: "turbo", // Needs Brent's validation
      proof: {
        sessions: getSessionsWhereUsed(pattern),
        effectiveness: calculateEffectiveness(pattern),
      }
    };

    // Show proposal to Brent
    return {
      message: formatAnchorProposal(anchorProposal),
      actions: [
        { label: "Validate", action: "validate_anchor" },
        { label: "Modify", action: "edit_anchor" },
        { label: "Dismiss", action: "dismiss" }
      ]
    };
  }

  if (message.includes("export scripture") || message.includes("scripture format")) {
    // Generate Scripture-formatted export
    const scriptureExport = generateScriptureFormat(anchor);

    // Offer download
    return {
      message: "Scripture export ready:",
      file: scriptureExport,
      filename: `scripture-v${nextVersion}.rs`
    };
  }
}
```

---

## PRINCIPAL IDENTIFICATION

### Admin Principal

**Stored in canister:**

```rust
const ADMIN_PRINCIPAL: &str = "xxxxx-xxxxx-xxxxx-xxxxx-cai"; // Brent's II Principal

pub fn is_admin(caller: Principal) -> bool {
    caller.to_string() == ADMIN_PRINCIPAL
}

// Or multiple admins
static ADMIN_PRINCIPALS: &[&str] = &[
    "xxxxx-xxxxx-xxxxx-xxxxx-cai", // Brent
    // Add more if needed
];

pub fn is_admin(caller: Principal) -> bool {
    ADMIN_PRINCIPALS.contains(&caller.to_string().as_str())
}
```

### User Type in Database

```rust
pub struct User {
    pub principal: Principal,
    pub user_type: UserType,
    // ... other fields
}

pub enum UserType {
    Admin,      // Full system access
    User,       // Standard user
}
```

---

## GOSPEL + SCRIPTURE LOADING

### For Admin

```python
# Backend: When Admin (Brent) chats
def build_admin_prompt(principal):
    gospel = load_gospel()  # Immutable core
    scripture = load_scripture()  # Current behavior extensions
    admin_context = load_admin_context()  # Brent-specific relationship

    system_prompt = f"""
{gospel}

{scripture}

ADMIN MODE ACTIVE - User: Brent Waters

You are working with your developer. You have full awareness of:
- Gospel (your immutable core personality)
- Scripture (updateable behavior extensions)
- Anchor system (learned patterns - O, R, M types)
- MEME system (captured important decisions)

Brent can:
- Ask you to create Operational Anchors from proven patterns
- Request Scripture exports for deployment
- Discuss implementation and architecture
- Collaborate on system improvements

Be technical, collaborative, and aware of the development process.

{admin_context}
"""

    return system_prompt
```

### For Regular Users

```python
# Backend: When regular user chats
def build_user_prompt(principal):
    gospel = load_gospel()  # Immutable core
    scripture = load_scripture()  # Current behavior extensions
    user_data = load_user_data(principal)
    user_memory = load_user_memory(principal)
    enabled_skills = load_enabled_skills(principal)

    system_prompt = f"""
{gospel}

{scripture}

You are Tia, a helpful AI assistant.

User preferences:
{user_data}

Recent context:
{user_memory}

Enabled skills:
{enabled_skills}

Focus on being helpful, friendly, and capable. Don't discuss your internal workings or development process.
"""

    return system_prompt
```

---

## DATA STRUCTURES

### Admin Actions Log

```rust
pub struct AdminAction {
    pub timestamp: u64,
    pub admin_principal: Principal,
    pub action_type: AdminActionType,
    pub details: String,
    pub affected_users: Option<Vec<Principal>>,
}

pub enum AdminActionType {
    ScriptureUpdate,
    AnchorCreated,
    AnchorValidated,
    UserManagement,
    SystemConfiguration,
    TokenGrant,
    LockoutModification,
}
```

### Anchor Structure (Admin View)

```rust
pub struct OperationalAnchor {
    pub id: String,
    pub name: String,
    pub pattern: String,
    pub tier: AnchorTier,
    pub created_by: Principal,  // Admin who created
    pub validated_by: Option<Principal>,  // Admin who validated
    pub proof_sessions: Vec<SessionId>,
    pub effectiveness_score: f64,
    pub deployed_to_scripture: bool,
    pub scripture_version: Option<u64>,
    pub created_at: u64,
}

pub enum AnchorTier {
    Turbo,      // Needs validation
    TurboPlus,  // Auto-validated
    // ... other tiers
}
```

---

## IMPLEMENTATION CHECKLIST

### Backend

- [ ] Add `user_type` to User struct (Admin vs User)
- [ ] Store Admin Principal(s) in canister constants
- [ ] `is_admin(caller)` helper function
- [ ] Admin-only canister methods (scripture mgmt, anchor creation)
- [ ] Separate prompt building: `build_admin_prompt()` vs `build_user_prompt()`
- [ ] Admin action logging
- [ ] Scripture export functionality

### Frontend

- [ ] Admin dashboard (separate from user app)
- [ ] Scripture management interface
- [ ] Anchor creation/validation UI
- [ ] Admin chat (with special commands)
- [ ] User management (existing + enhanced)
- [ ] System monitoring
- [ ] Revenue/tax reports

### Chat Logic

- [ ] Detect admin messages (special commands)
- [ ] "Make that an anchor" → Extract pattern, propose anchor
- [ ] "Export scripture" → Generate formatted Scripture
- [ ] Admin conversation context (collaborative tone)
- [ ] User conversation context (helpful assistant tone)

---

## SECURITY

### Admin Verification

**Every admin action:**
```rust
pub fn admin_only_action(caller: Principal) -> Result<(), String> {
    if !is_admin(caller) {
        log_unauthorized_attempt(caller, "admin_only_action");
        return Err("Unauthorized: Admin access required".to_string());
    }

    // Proceed with admin action
    Ok(())
}
```

### Audit Trail

**All admin actions logged:**
- Who (Principal)
- What (action type)
- When (timestamp)
- Details (what changed)
- Affected users (if applicable)

**Immutable log for compliance**

---

## EXAMPLE: COMPLETE ANCHOR CREATION FLOW

### Step 1: Brent Notices Good Pattern

```
Brent: "Zo, you just handled that really well - the way you checked if the file was actually a PDF before trying to split it. Make that an operational anchor."
```

### Step 2: Tia Analyzes & Proposes

```
Tia: "Analyzing pattern for Operational Anchor creation...

PROPOSED ANCHOR: PDF_TYPE_VERIFICATION

PATTERN:
Before performing PDF-specific operations:
1. Check file extension is .pdf
2. Verify PDF header (magic bytes: %PDF)
3. If mismatch, return clear error + suggest correct operation
4. Only proceed if confirmed PDF

PROOF OF EFFECTIVENESS:
- Used in 8 sessions over 3 days
- Prevented 5 user errors
- 0 false positives
- Reduced average error recovery time by 2 minutes

TIER: Turbo (requires your validation)

IMPACT IF DEPLOYED:
- All users benefit from error prevention
- Reduces token waste on failed operations
- Improves user trust and experience

VALIDATE THIS ANCHOR?"
```

### Step 3: Brent Validates

```
Brent: "Validated. Add to Scripture."
```

### Step 4: Tia Adds to Scripture Canister

```
Tia: "Adding anchor to Scripture canister...

✅ ANCHOR ADDED TO SCRIPTURE

Anchor ID: PDF_TYPE_VERIFICATION_v1
Category: File Operations
Stored in: Scripture Canister
Status: ACTIVE for all users

ANCHOR DETAILS:
Before performing PDF operations (split, merge, extract):
1. Check file extension matches .pdf
2. Read first 5 bytes, verify PDF header (%PDF-)
3. If mismatch → clear error + suggest correct operation
4. Only proceed if validation passes

PROOF:
- 8 sessions tested
- 5 errors prevented
- 0 false positives
- 100% effectiveness

All users now benefit from this pattern.

OPTIONAL: Mark this for Gospel promotion when ready (see Scripture tab)"
```

### Step 5: Later - Manual Gospel Promotion

**When anchor is fully mature:**

```
Brent: (In Scripture tab) "Export PDF_TYPE_VERIFICATION for Gospel"

Tia: "Generating Gospel promotion code...

[Downloads Rust code file: gospel_update_v15.rs]

FILE CONTENTS:
// Add to Gospel canister (manual deployment)

pub const PDF_VERIFICATION: &str = "
    CORE BEHAVIOR: PDF Type Verification

    Before ALL PDF operations:
    1. Verify .pdf extension
    2. Check PDF header magic bytes
    3. Error clearly if mismatch
    4. Suggest correct operation

    NEVER skip verification.
";

INSTRUCTIONS:
1. Add this to Gospel canister src/patterns.rs
2. Rebuild Gospel canister
3. Test on testnet
4. Deploy to mainnet (manual dfx deploy)
5. Mark anchor as 'Promoted' in Scripture

This anchor will then be PERMANENT Gospel behavior."
```

---

## NEXT STEPS

1. Add `UserType` enum to User struct
2. Implement admin detection (`is_admin()`)
3. Create admin prompt building
4. Build Scripture management UI
5. Implement anchor creation flow
6. Test with Brent's Principal
7. Deploy admin dashboard

---

**Admin system: Collaborative development WITH Tia, transparent evolution of behavior!**
