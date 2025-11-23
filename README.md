# TIA MVP - BROWSER-BASED AI ASSISTANT

**Platform:** Browser (Web App)
**Created:** 2025-11-22
**Last Updated:** 2025-11-23
**Status:** VST Rack Deployed - Gospel Live - ICP Native

---

## 🌐 PLATFORM STRATEGY

### **TIA MVP (Browser) - CURRENT**
- **Platform:** Web browser (desktop & mobile web)
- **Software Center:** VST Rack (Web Audio API)
- **Audio Processing:** Browser-native effects & synthesizers
- **Account System:** NNS (Internet Identity)
- **Payment:** Plug Wallet (ICP native)
- **Live URL:** https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/

### **TIA Mobile App - PLANNED**
- **Platform:** iOS & Android native apps
- **Software Center:** Audio Units (iOS) / VST (Android)
- **Same Core:** Gospel, Scripture, Chat, Browser, Files
- **Native Features:** Background processing, offline mode

### **TIA Desktop App - FUTURE**
- **Platform:** Windows, macOS, Linux
- **Software Center:** Full software control
- **Capabilities:** File system access, program control, automation
- **Native Integration:** Local AI processing, system-level permissions

---

## 🎛️ SOFTWARE CENTER - CROSS-PLATFORM VISION

### Browser Version (Current - VST Rack)
**Technology:** Web Audio API
**Features:**
- Professional audio effects (Reverb, Delay, Distortion, EQ, Compressor, Filter)
- Synthesizers (Oscillator, FM, Modular, Bass)
- Drag-and-drop effect chain
- File upload & processing
- Real-time audio visualization
- Tia voice commands for VST control
- Audio export (WebM)

**Planned Additions:**
- Drum machine (TR-808 style)
- Sampler/Sample pads
- MIDI keyboard support
- Virtual piano keyboard
- Step sequencer

### Mobile App Version (Planned - Audio Units)
**Technology:** Audio Units (iOS) / VST (Android native)
**Features:**
- Same VST effects as browser
- Native audio processing (lower latency)
- Background audio support
- MIDI controller integration
- Export to Files app
- Tia voice control (same commands)

**Mobile-Specific:**
- Touch-optimized UI
- Gesture controls for parameters
- Inter-app audio routing
- AUv3 plugin hosting (iOS)

### Desktop App Version (Future - Full Software Control)
**Technology:** Native app (Electron or Tauri)
**Features:**
- **VST/AU hosting** - Load ANY third-party plugins
- **File system access** - Full read/write permissions
- **Program control** - Launch, automate, control other apps
- **System automation** - Scheduled tasks, watchers
- **Local AI processing** - Optional on-device models

**Desktop-Specific:**
- Terminal access (with permission)
- Development environment integration
- Multi-monitor support
- Hardware MIDI/audio interfaces
- Full DAW capabilities

**Why Desktop = Full Control:**
- Browser security sandbox prevents program control
- Desktop apps have OS-level permissions
- Tia can truly be your executive assistant
- Automate workflow across all your software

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
    - NNS account creation (Internet Identity)
    - Plug Wallet payment integration (primary)
    - ICP-native token system (1 token = 1 day unlimited use)
    - Support for popular ICP wallets (Plug, Stoic, etc.)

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

## 🎯 WHAT'S DEPLOYED

### ✅ Live Components

**React Frontend (ICP Asset Canister)**
- Chat with Gospel & Scripture system
- Browser with shared conversation
- Files tab (storage & processing)
- Software tab - VST Rack with Tia chat integration
- Scripture tab (admin only)
- Settings panel
- NNS-only authentication (Internet Identity)
- Demo mode with Tia-guided onboarding

**VST Rack Features:**
- 6 professional audio effects (Reverb, Delay, Distortion, EQ, Compressor, Filter)
- 4 synthesizers (Oscillator, FM, Modular, Bass)
- Drag-and-drop effect reordering
- File upload & playback
- Audio export
- Tia voice command integration
- Real-time visualizer

**ICP Canisters**
- TIA Frontend: `or2rw-3aaaa-aaaao-a4urq-cai`
- KIP WASM (user storage): `khojj-syaaa-aaaao-a4uja-cai`

**Flask Bridge (External APIs)**
- Location: `138.197.211.87:5000` (api.tia.zotiak.ai)
- Gospel & Scripture loading (3,081 chars total)
- Claude API integration
- Whisper, TTS, Vision, Image Gen endpoints

**Account & Payment**
- NNS (Internet Identity) - ONLY authentication method
- Demo mode available (no signup required)
- Tia guides users through NNS setup in demo
- Plug Wallet integration for ICP payments
- Token system: 1 token = 1 day unlimited use
- Email optional in profile (not for auth)

**Admin Identity**
- Admin NNS Anchor: `1250475` (Brent's personal NNS)
- Zotiak Business NNS: `2889590` (separate business canister)
- Deployment Identity: `tia-secure` (dfx)
- See [ADMIN_IDENTITY.md](ADMIN_IDENTITY.md) for details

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
