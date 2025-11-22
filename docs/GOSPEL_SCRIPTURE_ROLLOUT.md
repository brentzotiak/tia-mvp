# GOSPEL & SCRIPTURE ROLLOUT ARCHITECTURE

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

How Gospel (mandatory) and Scripture (always active) updates are distributed to all users.

---

## GOSPEL ROLLOUT (MANDATORY)

### What Gospel Is

**Gospel = Core immutable personality**
- Ethical guidelines
- Safety boundaries
- Communication style
- Core values
- Critical security patterns

### Update Process

**Manual Only:**
1. Brent edits Gospel canister code (Rust)
2. Brent tests on local replica
3. Brent deploys to IC testnet
4. Brent verifies functionality
5. Brent deploys to IC mainnet (`dfx deploy --network ic gospel`)

**ALL USERS GET UPDATE:**
- No opt-out
- No user choice
- Immediate effect on next session
- Cached for performance (but cache expires)

### Update Types

**SECURITY Updates:**
```rust
pub enum GospelUpdateType {
    Security {
        severity: SecuritySeverity,
        description: String,
        cve_id: Option<String>,
    },
    Critical {
        reason: String,
        breaking_changes: Vec<String>,
    },
    Enhancement {
        features: Vec<String>,
        opt_in: false,  // Gospel enhancements are MANDATORY
    }
}

pub enum SecuritySeverity {
    Critical,  // Exploit fix, immediate deployment
    High,      // Serious vulnerability
    Medium,    // Important security improvement
}
```

**Example Security Update:**
```
Gospel v15 - SECURITY UPDATE (Critical)

CVE-2025-TIA-001: Prompt injection vulnerability fixed

CHANGES:
- Added input sanitization for all user messages
- Strengthened instruction boundary detection
- Improved context isolation between users

DEPLOYMENT: Immediate, all users
TESTING: Verified on testnet, 0 regressions
IMPACT: Prevents potential system manipulation

This update is MANDATORY for all users.
```

### Rollout Mechanism

**Canister Update:**
```bash
# Brent's terminal

# Build new Gospel
cd backend/gospel
cargo build --target wasm32-unknown-unknown --release
wasm-opt target/wasm32-unknown-unknown/release/gospel.wasm -O3 -o gospel_opt.wasm

# Deploy to mainnet
dfx deploy --network ic gospel

# Verify
dfx canister --network ic call gospel get_version
# Returns: 15

# All users now get Gospel v15 on next session
```

**Frontend Loading:**
```javascript
// Every chat session
async function loadGospel() {
  // Call Gospel canister
  const gospel = await gospelActor.get_gospel();
  const version = await gospelActor.get_version();

  console.log(`Gospel v${version} loaded`);

  // Cache for 1 hour (but always check version)
  localStorage.setItem('gospel_cache', JSON.stringify({
    content: gospel,
    version: version,
    cached_at: Date.now()
  }));

  return gospel;
}

// Check for updates
async function checkGospelUpdate() {
  const cached = JSON.parse(localStorage.getItem('gospel_cache') || '{}');
  const currentVersion = await gospelActor.get_version();

  if (currentVersion > cached.version) {
    console.log(`Gospel updated: v${cached.version} → v${currentVersion}`);
    // Force reload
    return await loadGospel();
  }

  return cached.content;
}
```

### User Notification (Optional)

**For CRITICAL/SECURITY updates:**

```javascript
// Frontend shows notification
if (gospelUpdate.type === 'Security' || gospelUpdate.type === 'Critical') {
  showNotification({
    title: `Important Update: Gospel v${newVersion}`,
    message: gospelUpdate.description,
    type: 'info',
    duration: 5000  // 5 seconds
  });
}
```

**Example notification:**
```
ℹ️ Important Update: Gospel v15

Security improvement deployed. Your conversations are now even more secure.

[Dismiss]
```

**No action required from user - update is automatic.**

---

## SCRIPTURE ROLLOUT (ALWAYS ACTIVE)

### What Scripture Is

**Scripture = Active behavioral extensions**
- Operational anchors (proven patterns)
- Feature updates
- Behavior refinements
- Bug fixes
- User experience improvements

### Update Process

**Admin (Brent) Creates:**
1. Admin works with Tia
2. Discovers good pattern
3. Tells Tia "make that an O-anchor"
4. Tia stores in Scripture canister
5. **Immediately active for ALL users**

**No deployment needed:**
- Scripture canister is updateable
- Admin adds anchors via UI
- All users query Scripture canister on each session
- New anchors immediately available

### Rollout Mechanism

**Scripture Canister Methods:**
```rust
// Scripture canister (WASM, updateable)

pub struct ScriptureCanister {
    anchors: Vec<ScriptureAnchor>,
    version: u64,
}

impl ScriptureCanister {
    // Admin adds anchor
    pub fn add_anchor(
        &mut self,
        caller: Principal,
        anchor: ScriptureAnchor
    ) -> Result<(), String> {
        if !is_admin(caller) {
            return Err("Admin only".to_string());
        }

        self.anchors.push(anchor);
        self.version += 1;

        // All users get this on next query
        Ok(())
    }

    // All users query this
    pub fn get_scripture(&self) -> String {
        // Combine all anchors into prompt
        let mut scripture = String::new();

        for anchor in &self.anchors {
            scripture.push_str(&format!(
                "\n\nANCHOR: {}\n{}\n",
                anchor.id,
                anchor.pattern
            ));
        }

        scripture
    }

    pub fn get_version(&self) -> u64 {
        self.version
    }
}
```

**Frontend Loading:**
```javascript
// Every chat session
async function loadScripture() {
  // Query Scripture canister
  const scripture = await scriptureActor.get_scripture();
  const version = await scriptureActor.get_version();

  console.log(`Scripture v${version} loaded (${scripture.anchors.length} anchors)`);

  // Cache for 5 minutes (frequently updated)
  localStorage.setItem('scripture_cache', JSON.stringify({
    content: scripture,
    version: version,
    cached_at: Date.now()
  }));

  return scripture;
}
```

### No User Toggle

**Scripture is ALWAYS active:**
- All users get all Scripture anchors
- No opt-out option
- Different from SKILLS (which have user toggles)

**Why:**
- Scripture = proven behavioral improvements
- All users benefit from these patterns
- Quality of service enhancement
- Not optional features

---

## SKILLS ROLLOUT (USER TOGGLEABLE)

**For comparison:**

### What Skills Are

**Skills = Domain knowledge**
- 3D Printing knowledge
- Construction PM knowledge
- Laser cutting knowledge
- Future: Cooking, gardening, etc.

### User Control

**USERS CHOOSE which skills to enable:**

```javascript
// Settings → Skills tab
function SkillsSettings() {
  const [enabledSkills, setEnabledSkills] = useState([]);
  const [availableSkills, setAvailableSkills] = useState([]);

  return (
    <div>
      <h3>Available Skills</h3>
      {availableSkills.map(skill => (
        <div key={skill.id}>
          <label>
            <input
              type="checkbox"
              checked={enabledSkills.includes(skill.id)}
              onChange={() => toggleSkill(skill.id)}
            />
            {skill.name}
          </label>
          <p>{skill.description}</p>
        </div>
      ))}
    </div>
  );
}
```

**Rollout:**
- Admin adds new skill to Skills Vector DB
- All users see it in Settings → Skills
- Users choose to enable or not
- Only enabled skills queried in prompts

---

## COMPARISON TABLE

| Component | Updated By | User Control | Rollout Type | Example |
|-----------|------------|--------------|--------------|---------|
| **Gospel** | Brent (manual) | None (mandatory) | Immediate, all users | Security fixes, core behavior |
| **Scripture** | Admin (Brent via UI) | None (always active) | Immediate, all users | O-anchors, proven patterns |
| **Skills** | Admin (Brent via UI) | Toggle on/off | User chooses | 3D printing knowledge |

---

## PROMPT BUILDING

### For All Users (Gospel + Scripture)

```python
def build_user_prompt(principal):
    # MANDATORY - All users
    gospel = load_gospel()  # v15 (latest)

    # MANDATORY - All users
    scripture = load_scripture()  # All active anchors

    # USER CHOICE - Only enabled skills
    user_skills = load_user_enabled_skills(principal)
    skills_content = ""
    for skill_id in user_skills:
        skills_content += query_skill_knowledge(skill_id)

    # USER SPECIFIC - Personal memory
    user_memory = load_user_memory(principal)

    system_prompt = f"""
{gospel}

SCRIPTURE (Active Behavioral Extensions):
{scripture}

ENABLED SKILLS:
{skills_content}

USER CONTEXT:
{user_memory}

You are Tia, a helpful AI assistant.
"""

    return system_prompt
```

### For Admin (Gospel + Scripture + Admin Context)

```python
def build_admin_prompt(admin_principal):
    # Same Gospel + Scripture as all users
    gospel = load_gospel()
    scripture = load_scripture()

    # PLUS: Admin awareness
    admin_context = """
ADMIN MODE ACTIVE

You are working with Brent (system admin). You have full awareness of:
- Gospel (your immutable core)
- Scripture (active anchors you and Brent create)
- Anchor system (O, R, M types)

Brent can ask you to create O-anchors from proven patterns.
"""

    system_prompt = f"""
{gospel}

{scripture}

{admin_context}
"""

    return system_prompt
```

---

## VERSIONING

### Gospel Versions

```rust
pub struct GospelVersion {
    pub version: u64,
    pub update_type: GospelUpdateType,
    pub description: String,
    pub deployed_at: u64,
    pub changes: Vec<String>,
}

// Example
GospelVersion {
    version: 15,
    update_type: GospelUpdateType::Security {
        severity: SecuritySeverity::Critical,
        description: "Prompt injection fix".to_string(),
        cve_id: Some("CVE-2025-TIA-001".to_string()),
    },
    deployed_at: 1700000000,
    changes: vec![
        "Added input sanitization".to_string(),
        "Strengthened boundary detection".to_string(),
    ],
}
```

### Scripture Versions

```rust
// Auto-increments on every anchor add/remove
pub struct ScriptureVersion {
    pub version: u64,
    pub anchor_count: usize,
    pub last_updated: u64,
    pub last_updated_by: Principal,
}
```

---

## MONITORING

### Gospel Update Tracking

```rust
// Admin dashboard
pub fn get_gospel_deployment_history() -> Vec<GospelDeployment> {
    // Returns all Gospel deployments
    // For audit trail
}

pub struct GospelDeployment {
    pub version: u64,
    pub deployed_at: u64,
    pub deployed_by: String,  // "Brent Waters (manual)"
    pub update_type: GospelUpdateType,
    pub users_affected: u64,  // All users at time of deployment
}
```

### Scripture Update Tracking

```rust
// Admin dashboard
pub fn get_scripture_changes() -> Vec<ScriptureChange> {
    // Returns all Scripture anchor additions/removals
}

pub struct ScriptureChange {
    pub timestamp: u64,
    pub admin: Principal,
    pub action: String,  // "Added anchor: PDF_VERIFICATION"
    pub anchor_id: String,
    pub version_after: u64,
}
```

---

## CACHE STRATEGY

### Gospel Caching

```javascript
// Cache for 1 hour, but check version on each session start
const GOSPEL_CACHE_DURATION = 60 * 60 * 1000; // 1 hour

async function getGospel() {
  const cached = getCachedGospel();

  if (cached && !cacheExpired(cached, GOSPEL_CACHE_DURATION)) {
    // Check if version changed
    const latestVersion = await gospelActor.get_version();

    if (latestVersion === cached.version) {
      return cached.content;  // Use cache
    }
  }

  // Fetch fresh
  return await loadGospel();
}
```

### Scripture Caching

```javascript
// Cache for 5 minutes (updates more frequently)
const SCRIPTURE_CACHE_DURATION = 5 * 60 * 1000; // 5 minutes

async function getScripture() {
  const cached = getCachedScripture();

  if (cached && !cacheExpired(cached, SCRIPTURE_CACHE_DURATION)) {
    return cached.content;
  }

  return await loadScripture();
}
```

---

## NEXT STEPS

1. Implement Gospel version tracking
2. Implement Scripture anchor storage
3. Build Admin UI for Scripture management
4. Add version checking to frontend
5. Create Gospel deployment script
6. Test rollout on testnet
7. Document Gospel update procedures for Brent

---

**Gospel = Mandatory, Scripture = Always Active, Skills = User Choice**
