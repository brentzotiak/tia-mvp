# TIA ADMIN IDENTITY & CANISTER STRUCTURE

**Last Updated:** 2025-11-23

---

## 🔑 ADMIN IDENTITY

**Brent's Personal NNS (TIA Admin):**
- **Identity Anchor:** `1250475`
- **Purpose:** TIA platform administration
- **Access:** All admin features, Scripture tab, user management
- **Canister:** TIA platform canisters

---

## 🏢 BUSINESS STRUCTURE

**Zotiak Business NNS:**
- **Identity Anchor:** `2889590`
- **Purpose:** Zotiak business operations (separate from TIA)
- **Canister:** Zotiak business canister (to be created)

---

## 📊 CANISTER ORGANIZATION

### TIA Platform (Admin: 1250475)
```
TIA Ecosystem:
├── Frontend: or2rw-3aaaa-aaaao-a4urq-cai
├── KIP (User Storage): khojj-syaaa-aaaao-a4uja-cai
└── Admin: Brent (NNS 1250475)
```

### Zotiak Business (Admin: 2889590)
```
Zotiak Ecosystem:
├── Zotiak Canister: [TO BE CREATED]
├── Business Operations
└── Admin: Zotiak (NNS 2889590)
```

---

## 🔐 ADMIN DETECTION

**Frontend Admin Check:**
```javascript
// Check if user is admin by Internet Identity anchor
const isAdmin = (identityAnchor) => {
  return identityAnchor === '1250475'; // Brent's personal NNS
};
```

**Backend Admin Check (KIP Canister):**
```rust
// Check if principal is admin
pub fn is_admin(principal: Principal) -> bool {
    // Map NNS anchor 1250475 to principal
    // Or store admin principals in canister state
    ADMIN_PRINCIPALS.contains(&principal)
}
```

---

## 📝 ADMIN FEATURES

**Features Available to NNS 1250475:**
- ✅ Scripture tab (view & edit operational anchors)
- ✅ User management panel
- ✅ Upgrade users to admin
- ✅ View all users list
- ✅ System settings access
- ✅ Canister management
- ✅ Gospel updates (manual deployment)

---

## 🚀 DEPLOYMENT IDENTITY

**DFX Identity for TIA Deployments:**
- **Identity:** `tia-secure`
- **Purpose:** Deploy TIA platform canisters
- **Separate from:** Zotiak business operations

**Usage:**
```bash
# Set identity for TIA deployments
dfx identity use tia-secure

# Deploy TIA canisters
dfx deploy --network ic

# Warning suppression
export DFX_WARNING=-mainnet_plaintext_identity
```

---

## 🔄 IDENTITY MAPPING

**Internet Identity → Principal:**
- NNS Anchor `1250475` → Principal (derived from II)
- When user logs in with II, anchor is converted to principal
- KIP canister checks principal against admin list
- Frontend shows admin UI if match

**Email Auth → Principal:**
- Email signup creates user in KIP canister
- KIP returns principal for that user
- Admin status stored in KIP canister
- First email user can be set as admin

---

## 📌 IMPORTANT NOTES

1. **Admin Identity:** Use `1250475` for all TIA admin operations
2. **Business Identity:** Use `2889590` for Zotiak business canister
3. **Deployment Identity:** Use `tia-secure` dfx identity for deployments
4. **Separation:** Keep TIA platform and Zotiak business separate

---

**Admin Access:** Login with Internet Identity anchor `1250475` to access all admin features.
