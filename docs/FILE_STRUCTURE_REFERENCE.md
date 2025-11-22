# TIA MVP - FILE STRUCTURE REFERENCE

**Version:** 1.0
**Created:** 2025-11-22

---

## COMPLETE PROJECT STRUCTURE

```
C:\Users\blind\Documents\Claude\tia-mvp\
│
├── docs/                                    # All project documentation
│   ├── MASTER_PROJECT_PLAN.md              # Complete project overview
│   ├── ICP_CANISTER_SPECS.md               # Canister specifications (KIP WASM + Vector DB)
│   ├── EXISTING_CANISTER_CONNECTIONS.md    # How to connect to existing canisters
│   ├── REACT_FRONTEND_ARCHITECTURE.md      # Frontend structure and components
│   ├── USER_SYSTEM_SPECS.md                # Auth, permissions, moderation
│   ├── BILLING_SYSTEM_SPECS.md             # Payment, tokens, Stripe integration
│   ├── VOICE_INTEGRATION_SPECS.md          # Voice input/output, premium tiers
│   ├── SECRETARY_FUNCTIONS_SPECS.md        # File operations, PDF, vectorization
│   ├── DEVELOPMENT_ROADMAP.md              # 2-week build plan
│   └── FILE_STRUCTURE_REFERENCE.md         # This file
│
├── frontend/                                # React web application
│   ├── public/
│   │   ├── manifest.json                    # PWA manifest
│   │   ├── service-worker.js                # PWA offline support
│   │   └── icons/                           # App icons (192x192, 512x512)
│   │
│   ├── src/
│   │   ├── components/                      # Reusable UI components
│   │   │   ├── common/
│   │   │   │   ├── Button.jsx
│   │   │   │   ├── Input.jsx
│   │   │   │   ├── Modal.jsx
│   │   │   │   └── LoadingSpinner.jsx
│   │   │   │
│   │   │   ├── auth/
│   │   │   │   ├── InternetIdentityLogin.jsx
│   │   │   │   ├── EmailPasswordLogin.jsx
│   │   │   │   └── AuthProvider.jsx
│   │   │   │
│   │   │   ├── settings/
│   │   │   │   ├── SettingsPanel.jsx
│   │   │   │   ├── ProfileSettings.jsx
│   │   │   │   ├── TokenSettings.jsx
│   │   │   │   ├── SkillsSettings.jsx
│   │   │   │   ├── CapabilitiesSettings.jsx
│   │   │   │   ├── IntegrationsSettings.jsx
│   │   │   │   ├── LocalAccessSettings.jsx
│   │   │   │   ├── MemorySettings.jsx
│   │   │   │   └── AccountSettings.jsx
│   │   │   │
│   │   │   ├── tabs/
│   │   │   │   ├── BrowserTab.jsx
│   │   │   │   ├── ChatTab.jsx
│   │   │   │   ├── FilesTab.jsx
│   │   │   │   └── SoftwareTab.jsx
│   │   │   │
│   │   │   └── ui/
│   │   │       ├── TokenBalance.jsx
│   │   │       ├── StatusIndicator.jsx
│   │   │       ├── WorkflowProgress.jsx
│   │   │       └── VoiceControls.jsx
│   │   │
│   │   ├── contexts/                        # React contexts for state
│   │   │   ├── AuthContext.jsx              # User authentication state
│   │   │   ├── UserContext.jsx              # User data, settings, balance
│   │   │   ├── ChatContext.jsx              # Chat history, active conversation
│   │   │   └── CanisterContext.jsx          # ICP canister connections
│   │   │
│   │   ├── hooks/                           # Custom React hooks
│   │   │   ├── useAuth.js
│   │   │   ├── useCanister.js
│   │   │   ├── useTokenBalance.js
│   │   │   ├── useVoice.js
│   │   │   └── useFileUpload.js
│   │   │
│   │   ├── pages/                           # Route pages
│   │   │   ├── Landing.jsx                  # Public landing page
│   │   │   ├── Login.jsx                    # Auth page
│   │   │   ├── App.jsx                      # Main app (4 tabs)
│   │   │   ├── Settings.jsx                 # Settings panel
│   │   │   └── NotFound.jsx                 # 404 page
│   │   │
│   │   ├── services/                        # API/canister communication
│   │   │   ├── canisterService.js           # ICP canister calls
│   │   │   ├── bridgeService.js             # Digital Ocean bridge calls
│   │   │   ├── authService.js               # Authentication logic
│   │   │   ├── stripeService.js             # Payment integration
│   │   │   └── storageService.js            # Local/cloud storage
│   │   │
│   │   ├── utils/                           # Utility functions
│   │   │   ├── encryption.js
│   │   │   ├── validation.js
│   │   │   ├── formatting.js
│   │   │   └── constants.js
│   │   │
│   │   ├── styles/
│   │   │   ├── tailwind.css                 # Tailwind imports
│   │   │   └── custom.css                   # Custom styles
│   │   │
│   │   ├── App.jsx                          # Root component
│   │   ├── main.jsx                         # Entry point
│   │   └── router.jsx                       # Route configuration
│   │
│   ├── package.json
│   ├── vite.config.js
│   ├── tailwind.config.js
│   └── postcss.config.js
│
├── backend/                                 # ICP canisters (Rust)
│   ├── kip-wasm/                            # User data canister
│   │   ├── src/
│   │   │   ├── lib.rs                       # Main canister code
│   │   │   ├── types.rs                     # Data structures
│   │   │   ├── storage.rs                   # Stable memory operations
│   │   │   └── utils.rs                     # Helper functions
│   │   ├── Cargo.toml
│   │   └── kip_wasm.did                     # Candid interface
│   │
│   ├── vector-db-memory/                   # Personal memory vector DB
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── types.rs
│   │   │   └── lancedb.rs                   # ANDA LanceDB integration
│   │   ├── Cargo.toml
│   │   └── vector_db_memory.did
│   │
│   ├── vector-db-skills/                   # Shared skills vector DB
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── types.rs
│   │   │   └── lancedb.rs
│   │   ├── Cargo.toml
│   │   └── vector_db_skills.did
│   │
│   └── admin-panel/                         # Admin dashboard canister (optional)
│       ├── src/
│       │   └── lib.rs
│       ├── Cargo.toml
│       └── admin_panel.did
│
├── scripts/                                 # Deployment and utility scripts
│   ├── deploy-canisters.sh                  # Deploy all canisters to IC
│   ├── deploy-frontend.sh                   # Deploy React app
│   ├── setup-stripe.sh                      # Stripe account setup
│   ├── setup-r2.sh                          # CloudFlare R2 bucket setup
│   ├── test-canisters.sh                    # Test canister calls
│   ├── backup-data.sh                       # Backup canister data
│   └── monitor-cycles.sh                    # Check canister cycle balance
│
├── tests/                                   # Integration tests
│   ├── canister-tests/
│   │   ├── kip-wasm.test.js
│   │   ├── vector-db.test.js
│   │   └── manager-integration.test.js
│   │
│   ├── frontend-tests/
│   │   ├── auth.test.js
│   │   ├── chat.test.js
│   │   └── settings.test.js
│   │
│   └── e2e/                                 # End-to-end tests
│       ├── user-flow.test.js
│       └── payment-flow.test.js
│
├── .env.example                             # Environment variables template
├── .gitignore
├── dfx.json                                 # DFINITY canister configuration
├── README.md                                # Project README
└── LICENSE
```

---

## EXISTING INFRASTRUCTURE (DO NOT BUILD)

### Digital Ocean Bridge

**Location:** 138.197.211.87:5000

**Endpoints:**
- `/chat` - Claude API
- `/transcribe` - Whisper STT
- `/tts/standard` - Edge TTS
- `/tts/premium` - ElevenLabs
- `/vision` - Claude Vision
- `/generate-video` - ElevenLabs Video
- `/vectorize` - Image → Vector
- `/pdf/merge` - PDF operations
- `/ocr` - Optical Character Recognition
- `/stripe/*` - Payment processing
- `/oauth/*` - Integration auth flows
- `/embed` - OpenAI embeddings

**Already deployed - just connect to it**

### ICP Canisters (Existing)

**Gospel Canister:**
- ID: `tkhlo-syaaa-aaaao-qk34a-cai`
- Status: IMMUTABLE
- Do not modify

**Scripture Canister:**
- Status: Existing
- Do not rebuild

**Manager Canister:**
- ID: `ezilw-jqaaa-aaaad-acvyq-cai`
- Status: Existing
- Do not rebuild

**KIP Memory Canister:**
- ID: `yho7h-cyaaa-aaaak-qurfa-cai`
- Status: Existing (may integrate with new WASM canister)

---

## KEY FILES TO CREATE

### Frontend

**High Priority:**
1. `frontend/src/contexts/AuthContext.jsx` - Authentication state
2. `frontend/src/contexts/UserContext.jsx` - User data state
3. `frontend/src/contexts/ChatContext.jsx` - Chat state
4. `frontend/src/pages/Login.jsx` - Auth page
5. `frontend/src/pages/App.jsx` - Main app
6. `frontend/src/components/tabs/ChatTab.jsx` - Chat interface
7. `frontend/src/components/settings/SettingsPanel.jsx` - Settings
8. `frontend/src/services/canisterService.js` - ICP calls

**Medium Priority:**
9. `frontend/src/components/tabs/BrowserTab.jsx`
10. `frontend/src/components/tabs/FilesTab.jsx`
11. `frontend/src/components/tabs/SoftwareTab.jsx`
12. `frontend/src/components/ui/TokenBalance.jsx`
13. `frontend/src/components/ui/VoiceControls.jsx`
14. `frontend/src/hooks/useVoice.js`

### Backend (Canisters)

**Critical:**
1. `backend/kip-wasm/src/lib.rs` - User data canister
2. `backend/kip-wasm/src/types.rs` - Data structures
3. `backend/vector-db-memory/src/lib.rs` - Personal memory
4. `backend/vector-db-skills/src/lib.rs` - Skills DB

**Candid Interfaces:**
5. `backend/kip-wasm/kip_wasm.did`
6. `backend/vector-db-memory/vector_db_memory.did`
7. `backend/vector-db-skills/vector_db_skills.did`

### Scripts

**Deploy:**
1. `scripts/deploy-canisters.sh`
2. `scripts/deploy-frontend.sh`

**Setup:**
3. `scripts/setup-stripe.sh`
4. `scripts/setup-r2.sh`

**Monitoring:**
5. `scripts/monitor-cycles.sh`
6. `scripts/backup-data.sh`

### Configuration

**Essential:**
1. `dfx.json` - Canister configuration
2. `frontend/package.json` - Dependencies
3. `frontend/vite.config.js` - Build config
4. `frontend/tailwind.config.js` - Styling config
5. `.env.example` - Environment variables template
6. `README.md` - Setup instructions

---

## DEPENDENCIES

### Frontend (package.json)

```json
{
  "dependencies": {
    "@dfinity/agent": "^0.20.0",
    "@dfinity/auth-client": "^0.20.0",
    "@dfinity/candid": "^0.20.0",
    "@dfinity/principal": "^0.20.0",
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.0",
    "@stripe/stripe-js": "^2.2.0"
  },
  "devDependencies": {
    "vite": "^5.0.0",
    "tailwindcss": "^3.3.0",
    "postcss": "^8.4.0",
    "autoprefixer": "^10.4.0"
  }
}
```

### Backend (Cargo.toml)

```toml
[dependencies]
candid = "0.10"
ic-cdk = "0.12"
ic-cdk-macros = "0.8"
ic-stable-structures = "0.6"
serde = "1.0"
serde_json = "1.0"
```

### Digital Ocean Bridge (Python)

**Already installed on 138.197.211.87:**
- anthropic (Claude API)
- openai (Whisper, embeddings)
- edge-tts (free TTS)
- stripe (payments)
- flask (web server)
- potrace (vectorization)
- pypdf (PDF operations)
- pytesseract (OCR)
- PIL/Pillow (image processing)
- boto3 (CloudFlare R2)

---

## ENVIRONMENT VARIABLES

### Frontend (.env)

```
VITE_GOSPEL_CANISTER_ID=tkhlo-syaaa-aaaao-qk34a-cai
VITE_SCRIPTURE_CANISTER_ID=<scripture-id>
VITE_MANAGER_CANISTER_ID=ezilw-jqaaa-aaaad-acvyq-cai
VITE_KIP_WASM_CANISTER_ID=<new-kip-wasm-id>
VITE_VECTOR_DB_MEMORY_CANISTER_ID=<new-vector-db-memory-id>
VITE_VECTOR_DB_SKILLS_CANISTER_ID=<new-vector-db-skills-id>
VITE_BRIDGE_URL=https://138.197.211.87:5000
VITE_STRIPE_PUBLISHABLE_KEY=pk_live_...
VITE_IC_HOST=https://ic0.app
```

### Backend (Digital Ocean Bridge .env)

**Already configured on 138.197.211.87:**
```
ANTHROPIC_API_KEY=sk-ant-...
OPENAI_API_KEY=sk-...
ELEVENLABS_API_KEY=...
STRIPE_SECRET_KEY=sk_live_...
STRIPE_WEBHOOK_SECRET=whsec_...
CLOUDFLARE_R2_ENDPOINT=...
CLOUDFLARE_ACCESS_KEY=...
CLOUDFLARE_SECRET_KEY=...
MASTER_KEY=... (for encryption)
```

---

## GIT WORKFLOW

### .gitignore

```
# Dependencies
node_modules/
target/
.dfx/

# Environment
.env
.env.local

# Build outputs
dist/
build/
.cache/

# IDE
.vscode/
.idea/
*.swp

# OS
.DS_Store
Thumbs.db

# Logs
*.log
logs/

# Sensitive
master.key
*.pem
```

### Commit Strategy

**Branch Structure:**
- `main` - Production-ready code
- `develop` - Integration branch
- `feature/*` - Feature branches
- `fix/*` - Bug fixes

**Example:**
```bash
git checkout -b feature/auth-system
# Build authentication
git add .
git commit -m "feat: Add Internet Identity authentication"
git push origin feature/auth-system
# Create PR to develop
```

---

## DEPLOYMENT PROCESS

### Canister Deployment

```bash
# Build canisters
cd backend/kip-wasm
cargo build --target wasm32-unknown-unknown --release

# Deploy to IC
dfx deploy --network ic kip-wasm

# Verify
dfx canister --network ic call kip-wasm get_version
```

### Frontend Deployment

```bash
# Build
cd frontend
npm run build

# Deploy to IC (as asset canister)
dfx deploy --network ic frontend

# Or deploy to Vercel/Netlify
vercel deploy --prod
```

---

## MONITORING & MAINTENANCE

### Daily Checks

- [ ] Canister cycle balance (auto-top-up if low)
- [ ] Digital Ocean bridge status (health check)
- [ ] Error logs review
- [ ] Token purchase volume
- [ ] User signup count

### Weekly Checks

- [ ] Backup canister data
- [ ] Review flagged users
- [ ] API cost analysis
- [ ] Performance metrics
- [ ] User feedback review

---

## NEXT STEPS

1. **Review all documentation** - Ensure clarity
2. **Set up development environment** - Install tools
3. **Start Phase 1** - Build canisters
4. **Follow roadmap** - Ship in 2 weeks!

---

**Complete file structure and reference guide ready. Let's build TIA! 🚀**
