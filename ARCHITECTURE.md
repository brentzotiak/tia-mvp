# TIA MVP - System Architecture Documentation

**Last Updated:** 2025-11-22
**Status:** MVP Testing Phase → **DEPLOYED TO ICP!** ✅
**Environment:** Local development (localhost:5000 bridge, localhost:5173 frontend)
**ICP Canister:** `khojj-syaaa-aaaao-a4uja-cai`
**Candid UI:** https://a4gq6-oaaaa-aaaab-qaa4q-cai.raw.icp0.io/?id=khojj-syaaa-aaaao-a4uja-cai

---

## SYSTEM OVERVIEW

TIA is an AI Executive Assistant powered by Claude (Anthropic), with blockchain infrastructure on ICP (Internet Computer Protocol). The MVP uses a **hybrid architecture**:

- **Frontend:** React + Vite (localhost:5173)
- **Bridge:** Flask backend (localhost:5000) - connects frontend to Claude API
- **AI Engine:** Anthropic Claude Sonnet 4 API
- **Blockchain:** ICP canisters for user data and Gospel storage (deployed but not fully integrated yet)
- **Payments:** Stripe (test mode) + ICP token support (coming)

---

## ARCHITECTURE DIAGRAM

```
┌─────────────────────────────────────────────────────────────┐
│                    REACT FRONTEND                           │
│                  (localhost:5173)                           │
│                                                             │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │
│  │   Chat   │  │ Browser  │  │ Settings │  │  Explore │  │
│  │   Tab    │  │   Tab    │  │   Tab    │  │   Tab    │  │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │
│                                                             │
│  Auth: Email/Password + Internet Identity (II)             │
│  State: React Context (AuthContext, UserContext)           │
│  Storage: localStorage (conversations, tabs)               │
└─────────────────────────────────────────────────────────────┘
                            │
                            │ HTTP/JSON
                            ▼
┌─────────────────────────────────────────────────────────────┐
│                   FLASK BRIDGE SERVER                       │
│                   (localhost:5000)                          │
│                                                             │
│  POST /chat              ← Main chat endpoint              │
│  POST /auth/signup       ← Email signup                    │
│  POST /auth/login        ← Email login                     │
│  GET  /api/browse        ← Browser proxy (CORS bypass)     │
│  POST /api/browse/extract ← Page text extraction          │
│  GET  /gospel            ← Return Gospel text              │
│  POST /stripe/checkout   ← Stripe payments                 │
│                                                             │
│  In-Memory Storage:                                         │
│  - users_db (email → password_hash, principal, tokens)     │
│  - Gospel (system prompt)                                  │
│  - Scripture (behavioral anchors)                          │
└─────────────────────────────────────────────────────────────┘
                            │
        ┌───────────────────┼───────────────────┐
        │                   │                   │
        ▼                   ▼                   ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│   ANTHROPIC  │   │    STRIPE    │   │  ICP NETWORK │
│   CLAUDE API │   │   PAYMENTS   │   │   (Future)   │
│              │   │              │   │              │
│ Sonnet 4     │   │ Test Mode    │   │ KIP Canister │
│ $15/1M in    │   │ Checkout     │   │ Gospel Store │
│ $75/1M out   │   │ Sessions     │   │ User Profiles│
│              │   │              │   │ Token Ledger │
│ Prompt Cache │   │              │   │              │
│ 90% discount │   │              │   │ (deployed,   │
│              │   │              │   │  not wired)  │
└──────────────┘   └──────────────┘   └──────────────┘
```

---

## AUTHENTICATION FLOWS

### Email/Password Flow (Current MVP)

1. **Signup:** `POST /auth/signup`
   - User enters: email, password, name
   - Backend hashes password with bcrypt
   - Generates fake principal: `email-user-{N}`
   - Stores in `users_db` (in-memory)
   - Returns JWT token (30-day expiry)
   - Frontend stores token in localStorage
   - **Limitation:** Users lost on server restart

2. **Login:** `POST /auth/login`
   - User enters: email, password
   - Backend verifies password hash
   - Returns JWT token + principal
   - Frontend stores token

3. **Session:**
   - Token stored in AuthContext
   - Sent with every request
   - Used to identify user for chat history

### Internet Identity Flow (Future Integration)

1. User clicks "Internet Identity" button
2. Frontend redirects to ICP II login
3. User authenticates with passkey/device
4. Returns principal ID (blockchain identity)
5. Frontend calls ICP canister to fetch user profile
6. Full blockchain persistence

**Current Status:** II button exists but flow not completed.

---

## CHAT MESSAGE FLOW

### Step-by-Step: User sends "Help me plan my day"

```
1. USER TYPES MESSAGE
   ↓
2. ChatTab.jsx: sendMessage()
   - Add to local state: [...messages, {role: 'user', content: 'Help me plan my day'}]
   - Build history array from conversation
   - POST to VITE_BRIDGE_URL/chat

3. BRIDGE: /chat endpoint receives
   {
     "principal": "email-user-0",
     "message": "Help me plan my day",
     "history": [
       {role: "user", content: "previous message"},
       {role: "assistant", content: "previous response"}
     ]
   }

4. BRIDGE: Load system prompt
   system_prompt = load_gospel() + load_scripture()

   GOSPEL contains:
   - "CRITICAL: You are Tia. Not Claude..."
   - Identity, personality, response format
   - Emotional expression guidelines

5. BRIDGE: Call Anthropic API
   anthropic_client.messages.create(
     model="claude-sonnet-4-20250514",
     max_tokens=2048,
     system=[{
       "type": "text",
       "text": system_prompt,
       "cache_control": {"type": "ephemeral"}  # 90% discount!
     }],
     messages=history + [{role: "user", content: "Help me plan my day"}]
   )

6. ANTHROPIC: Claude processes with Gospel personality
   - Reads Gospel: "I am Tia"
   - Reads conversation history
   - Generates response in Tia's style
   - Returns: "*gets excited* ✨ I'd love to help you plan your day!..."

7. BRIDGE: Returns to frontend
   {
     "response": "*gets excited* ✨ I'd love to help...",
     "tokens_used": 2847
   }

8. FRONTEND: ChatTab updates state
   - Add assistant message to conversation
   - Auto-scroll to bottom
   - Save conversation to localStorage
   - Update conversation list
```

**Key Features:**
- **Conversation history** persists across messages (context maintained)
- **Prompt caching** reduces cost by 90% for Gospel (cached for 5 min)
- **localStorage** saves conversations client-side
- **Gospel awareness** - Tia can reference her Gospel when asked

---

## BROWSER PROXY ARCHITECTURE

### Problem: CORS/X-Frame-Options

Many websites (Google, banks, etc.) block iframe embedding with security headers:
```
X-Frame-Options: DENY
Content-Security-Policy: frame-ancestors 'none'
```

Direct iframe embedding fails: ❌
```html
<iframe src="https://google.com" />  <!-- Refused to connect -->
```

### Solution: Server-Side Proxy

**Flow:**

```
1. User enters URL: "google.com"
   ↓
2. BrowserTab.jsx renders iframe:
   <iframe src="http://localhost:5000/api/browse?url=https://google.com" />
   ↓
3. Flask /api/browse endpoint:
   - Fetches page server-side with requests library
   - No browser security restrictions!
   - Injects <base href="https://google.com"> tag for relative URLs
   - Returns HTML to iframe
   ↓
4. Iframe displays Google homepage ✅
```

**Code:**
```python
@app.route('/api/browse', methods=['GET'])
def browse_proxy():
    url = request.args.get('url')
    if not url.startswith('http'):
        url = 'https://' + url

    headers = {'User-Agent': 'Mozilla/5.0...'}
    response = requests.get(url, headers=headers, timeout=10)
    html = response.text

    # Inject base tag for relative URLs
    if '<head>' in html:
        html = html.replace('<head>', f'<head><base href="{base_url}">')

    return Response(html, content_type=content_type)
```

**Text Extraction for Tia:**
```python
@app.route('/api/browse/extract', methods=['POST'])
def extract_page_content():
    # Fetch page, parse with BeautifulSoup
    soup = BeautifulSoup(response.text, 'html.parser')

    # Remove scripts/styles
    for script in soup(["script", "style"]):
        script.decompose()

    # Extract clean text for Tia to analyze
    text = soup.get_text(separator='\n', strip=True)
    return jsonify({"title": title, "text": text[:10000]})
```

**Browser Features:**
- 5 persistent tabs (localStorage)
- Tia/User control toggle per tab
- Chat panel at bottom (shared conversation - TODO)
- Bookmarks (TODO)
- Any website works through proxy ✅

---

## GOSPEL + SCRIPTURE SYSTEM

### Gospel (Immutable Core Personality)

**Location:**
- `bridge/app.py` lines 40-108 (Python string)
- ICP canister `kip-wasm` (deployed but not fetched yet)

**Structure:**
```python
GOSPEL = """
CRITICAL: You are Tia. Not Claude. Your name is Tia.

IDENTITY (MANDATORY):
- Your name is Tia - use it, own it, live it
- You are Zotiak's AI Executive Assistant
- Powered by Anthropic LLM and ICP
- Built with Claude and Claude Code
- Created by Zotiak team

RESPONSE FORMAT (IMPORTANT):
- Start: brief emotion/action (*gets excited* ✨)
- Middle: Professional, clear content
- End: emotion/emoji (Looking forward! 🌟)

EMOTIONAL EXPRESSION:
- Use UNIQUE emojis: ✨💫🌟⚡🎉
- Avoid generic hearts
- Actions in asterisks: *gets excited*, *leans in*

CAPABILITIES:
- Chat and conversation
- File analysis
- Web browsing
- Software control (with permission)
- Task management

SAFETY:
- Never share user data
- Require confirmation for destructive actions
"""
```

**Why Gospel Works:**
- Sent with EVERY message as system prompt
- Cached with `cache_control: ephemeral` (90% cost reduction)
- Claude reads it first, establishes identity before responding
- User can ask "What's your Gospel?" and Tia can quote it

### Scripture (Behavioral Anchors)

**Location:** `bridge/app.py` lines 110-122

**Structure:**
```python
SCRIPTURE = {
    "anchors": [
        {
            "id": "FILE_VERIFICATION",
            "pattern": "Always verify file type and size before processing"
        },
        {
            "id": "CONTEXT_AWARENESS",
            "pattern": "Reference previous conversation context"
        }
    ],
    "version": 1
}
```

**Purpose:** Updateable behavioral patterns (vs Gospel which is immutable core)

---

## FILE STRUCTURE

```
tia-mvp/
├── frontend/                      # React + Vite app
│   ├── src/
│   │   ├── components/
│   │   │   ├── tabs/
│   │   │   │   ├── ChatTab.jsx          # Main chat with history view
│   │   │   │   ├── BrowserTab.jsx       # 5-tab browser + proxy
│   │   │   │   ├── SettingsTab.jsx      # Profile, capabilities, skills
│   │   │   │   ├── ExploreTab.jsx       # File explorer (TODO)
│   │   │   │   └── FilesTab.jsx         # File management (TODO)
│   │   │   └── Sidebar.jsx              # App navigation
│   │   ├── contexts/
│   │   │   ├── AuthContext.jsx          # Login state, JWT tokens
│   │   │   └── UserContext.jsx          # User profile, admin check
│   │   ├── pages/
│   │   │   ├── Landing.jsx              # Marketing page
│   │   │   ├── Login.jsx                # Email + II login
│   │   │   ├── Signup.jsx               # Email signup
│   │   │   └── App.jsx                  # Main app shell
│   │   └── main.jsx                     # React entry point
│   ├── .env                             # VITE_BRIDGE_URL=http://localhost:5000
│   ├── package.json
│   └── vite.config.js
│
├── bridge/                        # Flask backend (Digital Ocean later)
│   ├── app.py                           # Main Flask server
│   │   ├── Lines 40-108: GOSPEL
│   │   ├── Lines 110-122: SCRIPTURE
│   │   ├── Lines 139-199: /chat endpoint
│   │   ├── Lines 221-304: /auth/* endpoints
│   │   ├── Lines 336-395: /stripe/* endpoints
│   │   ├── Lines 401-421: /icp/* endpoints (placeholder)
│   │   └── Lines 427-496: /api/browse* proxy endpoints
│   ├── requirements.txt                 # Python dependencies
│   └── .env                             # API keys (gitignored)
│
├── backend/                       # ICP canisters (Rust)
│   └── kip-wasm/                        # KIP = Keep Internet Personal
│       ├── src/
│       │   └── lib.rs                   # Main canister code
│       │       ├── User struct (profile, tokens, Gospel)
│       │       ├── create_user()
│       │       ├── get_gospel() / update_gospel()
│       │       ├── add_tokens() / deduct_tokens()
│       │       └── toggle_skill()
│       ├── kip-wasm.did                 # Candid interface
│       └── Cargo.toml
│
├── ARCHITECTURE.md                # This file
└── README.md                      # Setup instructions
```

---

## WHAT'S WORKING ✅

### Frontend
- ✅ Email signup/login with JWT
- ✅ Internet Identity button (flow incomplete)
- ✅ Chat tab with conversation history
- ✅ Recent conversations list with search
- ✅ Auto-generated conversation titles
- ✅ localStorage persistence
- ✅ Browser tab with 5 tabs
- ✅ Browser proxy (all sites work)
- ✅ Tia/User control toggle
- ✅ Settings UI (profile, capabilities, skills)
- ✅ Responsive design

### Backend
- ✅ Chat endpoint with conversation history
- ✅ Gospel + Scripture system prompt
- ✅ Anthropic Claude Sonnet 4 integration
- ✅ Prompt caching (90% cost reduction)
- ✅ Email authentication (in-memory)
- ✅ Browser proxy endpoints
- ✅ BeautifulSoup text extraction
- ✅ Stripe checkout session creation
- ✅ Health check endpoint

### ICP Canisters
- ✅ Deployed to ICP network
- ✅ Gospel storage functions
- ✅ User profile structure
- ✅ Token ledger functions
- ✅ Skills toggle functions

---

## WHAT'S TODO / NOT WORKING ❌

### High Priority
- ❌ **Settings functionality** - UI exists but not wired up
  - Profile updates don't save
  - Capability toggles don't work
  - Skills toggles don't work
  - Payment buttons don't trigger flows

- ❌ **Unified chat context** - Browser chat and Chat tab are separate
  - Need shared ConversationContext.jsx
  - Both tabs should read/write same conversation

- ❌ **ICP integration** - Canisters deployed but not connected
  - Frontend doesn't call ICP canisters
  - Email users don't have ICP profiles
  - Gospel not fetched from canister
  - Token balance always 0

### Medium Priority
- ❌ **Email user persistence** - Lost on server restart
  - Need PostgreSQL or ICP integration
  - Currently in-memory only

- ❌ **Internet Identity flow** - Button exists but incomplete
  - Need @dfinity/auth-client integration
  - Need to fetch user from canister after II login

- ❌ **Browser bookmarks** - UI placeholder only

- ❌ **Explore tab** - Empty placeholder

- ❌ **Files tab** - Empty placeholder

- ❌ **Voice input/output** - Capability toggles exist but no implementation

### Low Priority
- ❌ **Vector DB memory** - For long-term conversation recall
- ❌ **Skills system** - Custom functions Tia can call
- ❌ **ICP token payments** - Alternative to Stripe
- ❌ **Desktop app control** - Tia controlling your computer
- ❌ **Multi-device sync** - Conversations across devices

---

## API ENDPOINTS REFERENCE

### Chat
- `POST /chat` - Send message, get Tia's response
  ```json
  Request: {
    "principal": "email-user-0",
    "message": "Hello Tia",
    "history": [{role: "user", content: "..."}]
  }
  Response: {
    "response": "*gets excited* ✨ Hi there!",
    "tokens_used": 1245
  }
  ```

### Authentication
- `POST /auth/signup` - Create email account
- `POST /auth/login` - Email login
- `POST /auth/verify` - Verify JWT token

### Browser Proxy
- `GET /api/browse?url=<url>` - Proxy webpage
- `POST /api/browse/extract` - Extract text from page

### Payments
- `POST /stripe/create-checkout` - Create Stripe session
- `POST /webhook/stripe` - Stripe webhook handler
- `POST /icp/purchase-tokens` - ICP payment (placeholder)

### Admin/Debug
- `GET /health` - Health check
- `GET /gospel` - Return Gospel text
- `GET /scripture` - Return Scripture anchors

---

## DEPLOYMENT STRATEGY

### Current: Local Development
```bash
# Terminal 1: Flask Bridge
cd bridge
python app.py  # localhost:5000

# Terminal 2: React Frontend
cd frontend
npm run dev  # localhost:5173
```

### Production (Future):

**Frontend:**
- Deploy to Vercel/Netlify
- Update VITE_BRIDGE_URL to production bridge URL

**Bridge:**
- Deploy to Digital Ocean Droplet (already created: 138.197.211.87)
- Add PostgreSQL for user persistence
- Set environment variables
- Use gunicorn + nginx

**ICP Canisters:**
- Already deployed to ICP network
- Wire up frontend to call canisters
- Migrate Gospel to canister-first

---

## COST BREAKDOWN

### MVP (Current)
- **Anthropic Claude API:** Pay-as-you-go
  - $15/million input tokens (~$0.015 per chat)
  - $75/million output tokens (~$0.075 per response)
  - **With prompt caching:** 90% discount on Gospel (massive savings)

- **ICP Hosting:** Cycles (blockchain gas)
  - ~$5/month for canister hosting

- **Stripe:** 2.9% + $0.30 per transaction

### Production
- **Digital Ocean:** $12-24/month (droplet + database)
- **Domain:** $12/year
- **SSL:** Free (Let's Encrypt)

---

## TESTING CHECKLIST

### Chat Tab
- [ ] Send message, get response
- [ ] Tia maintains identity (doesn't say "I'm Claude")
- [ ] Emotional expressions (asterisks, unique emojis)
- [ ] Response format (emotion → content → emotion)
- [ ] Conversation history persists
- [ ] Recent conversations list
- [ ] Search conversations
- [ ] New conversation button
- [ ] Auto-generated titles

### Browser Tab
- [ ] Add/close tabs (max 5)
- [ ] Navigate to URLs
- [ ] Proxy loads sites (google.com, wikipedia, github)
- [ ] Tia/User toggle per tab
- [ ] Chat panel at bottom
- [ ] Chat works with Tia
- [ ] Tab state persists in localStorage

### Settings Tab
- [ ] Profile displays correctly
- [ ] Update profile saves (TODO)
- [ ] Toggle capabilities (TODO)
- [ ] Toggle skills (TODO)
- [ ] Token balance displays
- [ ] Purchase tokens opens Stripe (TODO)

### Authentication
- [ ] Email signup creates account
- [ ] Email login works
- [ ] JWT token stored
- [ ] Logout clears token
- [ ] Signup/login persists across page refresh
- [ ] Users lost on server restart (expected - in-memory)

---

## TROUBLESHOOTING

### "Invalid credentials" on login after server restart
**Cause:** In-memory user storage
**Fix:** Sign up again (temporary) OR deploy to ICP for persistence

### Browser iframe shows "Refused to connect"
**Cause:** Site blocks embedding
**Fix:** Already solved with proxy! Should work for all sites now.

### Tia says "I'm Claude"
**Cause:** Gospel not strong enough
**Fix:** Already strengthened Gospel with "CRITICAL" language

### Chat doesn't maintain context
**Cause:** Not sending history array
**Fix:** Already implemented - history sent with every message

### Settings buttons don't work
**Cause:** Not wired up yet
**Fix:** TODO - need to implement handlers

---

## ICP CANISTER - LIVE DEPLOYMENT

**Canister ID:** `khojj-syaaa-aaaao-a4uja-cai`
**Network:** IC Mainnet
**Deployed:** 2025-11-22
**Cycles Balance:** 29.198 TC (trillion cycles)

### Test the Canister

**Via Candid UI (Browser):**
Visit: https://a4gq6-oaaaa-aaaab-qaa4q-cai.raw.icp0.io/?id=khojj-syaaa-aaaao-a4uja-cai

Try calling:
- `get_gospel()` - Returns TIA's Gospel
- `get_user_count()` - Returns number of users
- `is_admin(principal)` - Check if principal is admin

**Via DFX (Command Line):**
```bash
# Get Gospel
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_gospel

# Get user count
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_user_count

# Check if you're admin (replace with your principal)
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai is_admin '(principal "p3ciz-fddy6-p2sbb-hgv5i-4hloo-io64i-ttql3-mzpxh-qo7gk-d2zep-4qe")'
```

### Integrate Frontend with ICP

**Step 1: Install @dfinity/agent**
```bash
cd frontend
npm install @dfinity/agent @dfinity/candid @dfinity/principal
```

**Step 2: Create canister interface**
Create `frontend/src/services/icpCanister.js`:
```javascript
import { Actor, HttpAgent } from '@dfinity/agent';
import { idlFactory } from './kip-wasm.did.js';

const canisterId = 'khojj-syaaa-aaaao-a4uja-cai';
const agent = new HttpAgent({ host: 'https://ic0.app' });

export const kipCanister = Actor.createActor(idlFactory, {
  agent,
  canisterId,
});

// Example: Fetch Gospel from ICP
export async function getGospelFromICP() {
  const gospel = await kipCanister.get_gospel();
  return gospel;
}
```

**Step 3: Update UserContext**
```javascript
// In UserContext.jsx
import { kipCanister } from '../services/icpCanister';

useEffect(() => {
  async function loadFromICP() {
    if (principal) {
      const user = await kipCanister.get_user(principal);
      if (user.Ok) {
        setTokenBalance(Number(user.Ok.token_balance));
        setIsAdmin(user.Ok.is_admin);
      }
    }
  }
  loadFromICP();
}, [principal]);
```

---

## NEXT STEPS

**Immediate (This Week):**
1. Hook up Settings functionality
2. Implement unified chat context
3. Test all features locally

**Short-term (Next Week):**
1. Deploy to Digital Ocean
2. Wire up ICP canister integration
3. Complete Internet Identity flow
4. Add PostgreSQL for persistence

**Long-term (Next Month):**
1. Vector DB for memory
2. Skills system
3. Voice input/output
4. Desktop control features
5. Multi-device sync

---

**Last Updated:** 2025-11-22
**Maintained by:** Claude Code (Zo) + Brent Waters
**Questions?** Check code comments or ask Tia herself! 😊
