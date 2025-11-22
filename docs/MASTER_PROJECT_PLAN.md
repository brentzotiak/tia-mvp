# TIA MVP - MASTER PROJECT PLAN

**Version:** 1.0
**Created:** 2025-11-22
**Target Launch:** 2 weeks from start
**Geo Restriction:** Switzerland + USA only

---

## PROJECT OVERVIEW

**What We're Building:**
Fresh build of TIA (AI Executive Assistant) with full user-facing application connecting to existing deployed ICP infrastructure.

**NOT Building:**
- Gospel Canister (tkhlo-syaaa-aaaao-qk34a-cai) - IMMUTABLE
- Scripture Canister - Existing
- Manager Canister (ezilw-jqaaa-aaaad-acvyq-cai) - Existing
- Digital Ocean Bridge (already deployed at 138.197.211.87:5000)

**Building Fresh:**
1. **ICP Components (New WASM Canisters):**
   - KIP WASM canister (Rust) - memory operations
   - Vector DB canisters - embeddings/semantic search
   - Integration with existing Manager canister

2. **React Frontend** (complete user application)
3. **User Authentication System**
4. **Billing & Token Management** (Stripe + ICP)
5. **Voice Integration** (Whisper + Edge TTS + ElevenLabs)
6. **Secretary Functions** (file operations, vectorization, PDF tools, OCR)

---

## EXISTING INFRASTRUCTURE (DO NOT TOUCH)

### ICP Canisters (Already Deployed)

**Gospel Canister:**
- ID: `tkhlo-syaaa-aaaao-qk34a-cai`
- Status: IMMUTABLE - Do not modify
- Purpose: Core Tia personality and behavior

**Scripture Canister:**
- Status: Existing - Do not rebuild
- Purpose: Updateable behavior extensions

**KIP Memory Canister:**
- ID: `yho7h-cyaaa-aaaak-qurfa-cai`
- Status: Existing - Do not rebuild
- Purpose: User personal memory (vector database)

**Manager Canister:**
- ID: `ezilw-jqaaa-aaaad-acvyq-cai`
- Status: Existing - Do not rebuild
- Purpose: Request routing and load balancing

### Digital Ocean Bridge

**Server:** 138.197.211.87:5000
**Status:** Already deployed
**Purpose:** External API integrations (Claude, Whisper, ElevenLabs, etc.)

---

## BUILD COMPONENTS

### 1. REACT FRONTEND

**Purpose:** Complete user-facing web application

**Features:**
- Internet Identity authentication
- Email/Password authentication (Stripe purchase flow)
- 4 main tabs: Browser, Chat, Files, Software Center
- Settings panel (8 sections)
- Token balance display
- Mobile-friendly PWA
- Video message capability
- Workflow management

**Tech Stack:**
- React 18+
- React Router for navigation
- Context API for state management
- Tailwind CSS for styling
- Internet Identity integration
- PWA configuration

**Key Pages/Views:**
- `/` - Landing page
- `/login` - Authentication
- `/app` - Main application (4 tabs)
- `/settings` - Settings panel

### 2. USER SYSTEM

**Authentication:**
- Internet Identity (ICP native, pseudonymous)
- Email/Password (traditional, for Stripe purchasers)
- Principal ID management
- Session handling

**User Data:**
- Profile (name, timezone, use case)
- Token balance
- Skills enabled
- Capabilities enabled (premium features)
- Integrations (OAuth connections)
- Local access permissions
- Violation/moderation status

**Permissions Model:**
- Files: User grants folder access (persistent)
- Programs: Auto-open on user direction, ask if Tia needs
- Workflows: Programs open automatically

### 3. BILLING SYSTEM

**Payment Methods:**

**Option A: ICP Wallet**
- Connect Plug wallet
- Buy TIA tokens with ICP
- Direct token canister integration
- Manual top-up (OAuth approval per transaction)

**Option B: Credit Card (Stripe)**
- USD → TIA tokens conversion
- Auto-refill option
- Stripe checkout integration
- Redemption code generation

**Token Management:**
- Real-time balance display
- Usage tracking (breakdown by feature)
- Purchase history
- Cost calculator per action
- Premium feature multipliers

**Geo Restrictions:**
- Switzerland + USA only
- Block all other countries at checkout

### 4. VOICE INTEGRATION

**Speech-to-Text (Input):**
- Primary: OpenAI Whisper API
- Fallback: Browser Web Speech API
- Cost: ~$0.006/minute

**Text-to-Speech (Output):**

**Standard Tier (Included):**
- Edge TTS (Microsoft)
- Cost: FREE
- Quality: Good, robotic

**Premium Tier (Extra Tokens):**
- ElevenLabs API
- Cost: ~$0.30/1K characters
- Quality: Realistic, human-like
- Warning: "Higher cost, same productivity"

**Video Mode (Premium):**
- ElevenLabs video generation
- Tia's face speaks response
- Stored in CloudFlare R2 (24hr temp)
- Significant token cost
- Warning: "Much higher cost, incredible experience"

### 5. SECRETARY FUNCTIONS

**File Operations:**
- Auto-sort output folder by reading content
- Smart file renaming
- Watch folders for new files
- File organization by date/project/type

**Image Processing:**
- Image → Vector (SVG/DXF) via Potrace
- Image splitting for large format printing
- OCR via Tesseract
- Format conversion (PNG→JPG, etc.)

**PDF Operations:**
- Merge PDFs
- Split PDFs
- Extract pages
- Combine documents into packets

**Vector Generation:**
- Design → laser-ready vectors
- For Lightburn, laser cutters
- Clean paths, proper scaling

**All FREE (local operations):**
- Potrace (vectorization)
- PyPDF2/pikepdf (PDF ops)
- PIL/Pillow (image manipulation)
- Tesseract (OCR)
- Python os/shutil (file management)

**API cost only when:**
- Tia needs to understand file content (Claude Vision)
- Generating new designs (DALL-E, if enabled)

---

## ARCHITECTURE OVERVIEW

### Frontend → Backend Flow

```
┌─────────────────────────────────────────────────────┐
│ REACT FRONTEND (User Browser)                       │
│ ├─ Authentication (II or Email/Password)           │
│ ├─ Main App (Browser, Chat, Files, Software)       │
│ ├─ Settings Panel                                   │
│ └─ Token Balance Display                            │
└─────────────────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────────────────┐
│ MANAGER CANISTER (ICP)                              │
│ ID: ezilw-jqaaa-aaaad-acvyq-cai                     │
│ ├─ Route requests to correct canisters             │
│ ├─ Check lockout/moderation status                 │
│ └─ Load balancing                                   │
└─────────────────────────────────────────────────────┘
                    │
        ┌───────────┴───────────┐
        ▼                       ▼
┌──────────────────┐   ┌──────────────────┐
│ GOSPEL CANISTER  │   │ KIP MEMORY       │
│ (Personality)    │   │ (User Memory)    │
└──────────────────┘   └──────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────────────────┐
│ DIGITAL OCEAN BRIDGE (Flask)                        │
│ 138.197.211.87:5000                                 │
│ ├─ /chat → Claude API                              │
│ ├─ /transcribe → Whisper API                       │
│ ├─ /tts/standard → Edge TTS (free)                 │
│ ├─ /tts/premium → ElevenLabs                       │
│ ├─ /vision → Claude Vision                         │
│ ├─ /generate-video → ElevenLabs Video              │
│ └─ /embed → OpenAI Embeddings                      │
└─────────────────────────────────────────────────────┘
```

### Data Flow Example: User Sends Message

1. User types message in React frontend
2. Frontend calls Manager canister with Principal ID
3. Manager checks user status (lockout, balance)
4. Manager routes to Gospel (personality) + KIP Memory (context)
5. Manager calls Digital Ocean bridge `/chat` endpoint
6. Bridge loads Gospel + user memory + builds prompt
7. Bridge calls Claude API
8. If voice enabled: Bridge calls TTS endpoint
9. Response returned through Manager to Frontend
10. Token cost calculated and deducted
11. New memory stored in KIP canister

---

## REFERENCE ARCHITECTURE DOCUMENTS

Use these uploaded docs as source of truth:

1. **Tia_full_architecture_best.txt** - Complete system architecture
2. **Tia_ux_final_flow_.txt** - UI/UX design and tab structure
3. **API_breakdown_and_what_they_are_used_for.txt** - Required APIs and costs
4. **Settings_design_for_Tia_.txt** - Settings panel specifications
5. **secretary_functions.txt** - File operation specifications

---

## DEVELOPMENT PHASES

### Phase 1: Foundation (Week 1, Days 1-3)
- [ ] KIP WASM canister (Rust) - memory operations
- [ ] Vector DB canisters - embeddings/semantic search
- [ ] Integration with Manager canister
- [ ] React app scaffolding
- [ ] Basic routing (landing, login, app)
- [ ] Internet Identity integration
- [ ] Connection to Manager canister
- [ ] Basic chat interface

### Phase 2: Core Features (Week 1, Days 4-7)
- [ ] 4 main tabs (Browser, Chat, Files, Software)
- [ ] Settings panel (8 sections)
- [ ] User data integration with KIP
- [ ] Token balance display
- [ ] Basic file upload/download

### Phase 3: Advanced Features (Week 2, Days 1-4)
- [ ] Voice integration (Whisper + Edge TTS)
- [ ] Premium voice (ElevenLabs)
- [ ] Video mode
- [ ] Secretary functions (file ops, PDF, vectorization)
- [ ] Stripe integration

### Phase 4: Polish & Launch (Week 2, Days 5-7)
- [ ] Mobile PWA configuration
- [ ] Geo-restriction implementation
- [ ] Error handling and edge cases
- [ ] Performance optimization
- [ ] Launch checklist completion

---

## API REQUIREMENTS

### Must Have (MVP Launch)

**Anthropic API:**
- Purpose: Core AI brain
- Cost: Pay per token
- Model: claude-sonnet-4-20250514

**OpenAI API:**
- Whisper: Speech-to-text (~$0.006/min)
- Embeddings: Vector generation (~$0.0001/1K tokens)

**Edge TTS:**
- Purpose: Free voice output
- Cost: FREE
- Quality: Standard

**ElevenLabs API:**
- Purpose: Premium voice + video
- Cost: ~$0.30/1K chars (voice), extra for video
- Quality: Realistic

**Stripe:**
- Purpose: Credit card payments
- Cost: 2.9% + $0.30 per transaction
- Geo: Switzerland + USA only

### Can Add Later

- DALL-E 3 (image generation)
- Remove.bg (background removal)
- Stability AI (image editing)

---

## GEO RESTRICTIONS

**Allowed Countries:**
- Switzerland
- United States

**Restriction Points:**
- Stripe checkout (block non-US/CH cards)
- Frontend geo-detection (CloudFlare or IP check)
- Redemption code validation (country check)

**Compliance:**
- Avoids EU GDPR complexity for MVP
- Clear payment rails
- Focused market for launch
- Can expand post-launch

---

## SUCCESS METRICS

**MVP is successful when:**
- [ ] User can sign up with Internet Identity
- [ ] User can purchase tokens (ICP or Stripe)
- [ ] User can chat with Tia (with personality from Gospel)
- [ ] User can use voice input/output
- [ ] User can upload files and get responses
- [ ] Settings panel allows configuration
- [ ] Token balance tracked accurately
- [ ] Geo-restriction enforced
- [ ] Mobile-friendly (PWA)
- [ ] Secretary functions work (PDF, vector, OCR)

**Launch blockers:**
- Authentication broken
- Cannot purchase tokens
- Chat doesn't work
- Canister connections fail
- Token deduction wrong

**Nice to have (post-MVP):**
- Software Center integration
- Advanced browser tab features
- Workflow system
- Video message capabilities
- Analytics dashboard

---

## TEAM & RESOURCES

**Developer:** Brent Waters + Zo (Claude Code)
**Timeline:** 2 weeks to MVP
**Infrastructure:** ICP + Digital Ocean (already deployed)
**Budget:** API costs only (no canister deployment)

---

## NOTES

- **DO NOT** modify existing canisters
- **DO NOT** redeploy Digital Ocean bridge (connect to existing)
- **BUILD** fresh React frontend
- **BUILD** user system and billing
- **TEST** canister connections before building features
- **DOCUMENT** as we build (prevent glitch loss)
- **ITERATE** fast - working MVP > perfect design

---

**Next Steps:**
1. Review and approve this master plan
2. Create detailed component specifications
3. Set up React project structure
4. Begin Phase 1 development

---

*Created with Zo + Brent - Team work makes the dream work*
