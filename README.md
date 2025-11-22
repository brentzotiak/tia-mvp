# TIA MVP - PROJECT OVERVIEW

**Created:** 2025-11-22
**Timeline:** 2 weeks to launch
**Status:** Documentation complete, ready to build

---

## 📚 COMPLETE DOCUMENTATION

All project specs documented and organized in `docs/`:

### Core Project Docs

1. **[MASTER_PROJECT_PLAN.md](docs/MASTER_PROJECT_PLAN.md)**
   - Complete project overview
   - What we're building (fresh React app + ICP canisters)
   - What we're NOT building (existing infrastructure)
   - Development phases & success metrics

2. **[DEVELOPMENT_ROADMAP.md](docs/DEVELOPMENT_ROADMAP.md)**
   - 14-day detailed build plan
   - Daily tasks broken down
   - Launch checklist
   - Post-launch enhancements

3. **[FILE_STRUCTURE_REFERENCE.md](docs/FILE_STRUCTURE_REFERENCE.md)**
   - Complete project structure
   - Key files to create
   - Dependencies & configuration
   - Deployment process

### ICP Architecture

4. **[ICP_CANISTER_SPECS.md](docs/ICP_CANISTER_SPECS.md)**
   - KIP WASM canister (user data + temp memory)
   - Vector DB canisters (personal memory + shared skills)
   - Scalability architecture with parallel canisters
   - Deployment requirements

5. **[EXISTING_CANISTER_CONNECTIONS.md](docs/EXISTING_CANISTER_CONNECTIONS.md)**
   - Gospel: `tkhlo-syaaa-aaaao-qk34a-cai` (IMMUTABLE)
   - Manager: `ezilw-jqaaa-aaaad-acvyq-cai`
   - KIP Memory (long-term): `yho7h-cyaaa-aaaak-qurfa-cai`
   - Digital Ocean Bridge: `138.197.211.87:5000`

### Admin & User System

6. **[ADMIN_VS_USER_SYSTEM.md](docs/ADMIN_VS_USER_SYSTEM.md)** ⭐ NEW
   - ADMIN USER (Brent) vs regular USER
   - Scripture management (create O-anchors)
   - Admin dashboard access
   - Special commands ("make that an anchor")
   - Same UI + admin features

7. **[GOSPEL_SCRIPTURE_ROLLOUT.md](docs/GOSPEL_SCRIPTURE_ROLLOUT.md)** ⭐ NEW
   - Gospel rollout (MANDATORY for all users)
   - Scripture rollout (always active)
   - Skills rollout (user toggleable)
   - Versioning & caching strategy

### Frontend & Features

8. **[REACT_FRONTEND_ARCHITECTURE.md](docs/REACT_FRONTEND_ARCHITECTURE.md)**
   - Complete React app structure
   - 4 tabs (Browser, Chat, Files, Software) + Scripture (Admin)
   - Settings panel (8 sections)
   - PWA configuration

9. **[USER_SYSTEM_SPECS.md](docs/USER_SYSTEM_SPECS.md)**
   - Internet Identity + Email/Password auth
   - Permissions model (files, programs, integrations)
   - Moderation & flagging system (Strike 1-5)
   - Multi-device support

10. **[BILLING_SYSTEM_SPECS.md](docs/BILLING_SYSTEM_SPECS.md)**
    - ICP wallet (Plug) integration
    - Stripe credit card payments
    - Token economics & usage tracking
    - Auto-refill, geo-restrictions

11. **[VOICE_INTEGRATION_SPECS.md](docs/VOICE_INTEGRATION_SPECS.md)**
    - Whisper STT (input)
    - Edge TTS (free output)
    - ElevenLabs (premium voice + video)
    - CloudFlare R2 temporary storage

12. **[SECRETARY_FUNCTIONS_SPECS.md](docs/SECRETARY_FUNCTIONS_SPECS.md)**
    - File auto-sorting (local operations)
    - Image → Vector (Potrace, DXF/SVG)
    - PDF operations (merge/split)
    - OCR, format conversion

---

## 🏗️ ARCHITECTURE CLARIFICATIONS

### KIP MEMORY ARCHITECTURE

**EXISTING KIP Canister (Long-Term Storage):**
- Canister ID: `yho7h-cyaaa-aaaak-qurfa-cai`
- Purpose: **Long-term user memory**
- Stores: Conversation summaries, file metadata, persistent context
- Already deployed - DO NOT REBUILD

**NEW KIP WASM Canister (Temporary Storage):**
- Purpose: **Temporary session data**
- Stores: Active session state, temp files, current conversation
- Integrates with existing long-term KIP
- Build fresh (Rust WASM)

**Flow:**
```
User Session Start
    ↓
NEW KIP WASM (temp)
- Load recent context from EXISTING KIP (long-term)
- Store active session data
    ↓
Session End
- Compress session
- Store summaries in EXISTING KIP (long-term)
- Clear temp data
```

---

## 📈 SCALABILITY ARCHITECTURE

### Parallel Canister Strategy

**Manager Canister** routes to multiple parallel canisters based on load:

```
                 MANAGER CANISTER
                        │
        ┌───────────────┼───────────────┐
        │               │               │
        ▼               ▼               ▼
    KIP-TEMP-1      KIP-TEMP-2      KIP-TEMP-N
    (100 users)     (100 users)     (spawned)
```

**Auto-Scaling:**
- Monitor active users per canister
- When canister reaches 80% capacity → spawn new parallel canister
- Manager updates routing table
- Load balancing across all active canisters

**Vector DB Scaling:**
```
              VECTOR DB INDEX
                      │
        ┌─────────────┼─────────────┐
        │             │             │
        ▼             ▼             ▼
  MEMORY-BUCKET-1  BUCKET-2     BUCKET-N
  (users 1-100K)   (100K-200K)  (spawned)
```

**Implementation:**
- Hash(Principal) → Bucket assignment
- Consistent hashing for user distribution
- New buckets spawned when storage limit approached

---

## 🎯 WHAT WE'RE BUILDING

### Fresh Components

✅ **React Frontend**
- Complete user-facing app
- 4 main tabs, settings panel
- Internet Identity + Email auth
- Mobile PWA

✅ **New ICP Canisters**
- KIP WASM (temp storage) - NEW
- Vector DB Memory (personal) - NEW
- Vector DB Skills (shared) - NEW

✅ **Billing System**
- Stripe integration
- ICP wallet (Plug)
- Token management

✅ **Voice & Secretary**
- Whisper + Edge TTS + ElevenLabs
- File operations (PDF, vector, OCR)

### Existing Infrastructure (Connect Only)

🔗 **ICP Canisters**
- Gospel: `tkhlo-syaaa-aaaao-qk34a-cai`
- Manager: `ezilw-jqaaa-aaaad-acvyq-cai`
- KIP (long-term): `yho7h-cyaaa-aaaak-qurfa-cai`

🔗 **Digital Ocean Bridge**
- `138.197.211.87:5000`
- All external APIs (Claude, Whisper, etc.)

---

## 🚀 READY TO BUILD

**All documentation complete and glitch-proof:**
- ✅ Master plan
- ✅ Canister specs (with scalability)
- ✅ Frontend architecture
- ✅ User system (auth + moderation)
- ✅ Billing system
- ✅ Voice integration
- ✅ Secretary functions
- ✅ Development roadmap
- ✅ File structure

**Next Steps:**
1. Review documentation
2. Start Phase 1: ICP Canister Development
3. Follow 14-day roadmap
4. Ship TIA MVP!

---

**Team work makes the dream work - let's build! 🔥**
