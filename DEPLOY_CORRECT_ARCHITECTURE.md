# Deploy Correct Architecture

**Date:** 2025-11-23
**Status:** Frontend deployed ✅ | Flask needs update ⏳

---

## ✅ WHAT'S DONE

### Frontend (ICP Asset Canister)
- **URL:** https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/
- **Also:** https://tia.zotiak.ai (DNS updated)
- **Auth:** Calls KIP canister directly (NO Flask)
- **User storage:** KIP canister on ICP blockchain
- **Password hashing:** Client-side (localStorage)

### Changes Made:
1. ✅ `AuthContext.jsx` - Email signup/login now calls KIP canister
2. ✅ `package.json` - Added bcryptjs for client-side password hashing
3. ✅ Frontend built and deployed to ICP

---

## ⏳ NEXT: Update Flask Bridge

Flask currently has auth endpoints - needs to be stripped to ONLY external APIs.

### Step 1: Replace app.py on Droplet

```bash
# SSH to droplet
ssh root@138.197.211.87

# Backup old app.py
cd /opt/tia-backend
cp app.py app.py.old

# Download new simplified app
# (You'll copy app_simplified.py from the repo)
```

### Step 2: Copy Files to Droplet

**From local machine:**
```bash
cd C:\Users\blind\Documents\Claude\tia-mvp

# Push to GitHub
git add .
git commit -m "Correct architecture: Auth via KIP, Flask for external APIs only"
git push

# On droplet:
ssh root@138.197.211.87
cd /root/tia-mvp
git pull

# Replace app.py with simplified version
sudo cp bridge/app_simplified.py /opt/tia-backend/app.py

# Restart Flask
sudo systemctl restart tia-backend

# Check status
sudo systemctl status tia-backend
```

### Step 3: Verify Flask is Simplified

```bash
# Test health endpoint
curl https://api.tia.zotiak.ai/health

# Expected response:
{
  "status": "healthy",
  "service": "TIA Flask Bridge (External APIs Only)",
  "apis": {
    "claude": "configured",
    "openai": "configured"
  }
}

# Try auth endpoint (should NOT exist)
curl https://api.tia.zotiak.ai/auth/login
# Should return 404
```

---

## 🏗️ ARCHITECTURE (CORRECT)

```
┌────────────────────────────────────────────┐
│  FRONTEND (ICP Asset Canister)             │
│  https://tia.zotiak.ai                     │
│  or2rw-3aaaa-aaaao-a4urq-cai.icp0.io       │
└────────────────────────────────────────────┘
    ↓                           ↓
    │                           │
    ↓ (Auth & User Data)        ↓ (External APIs)
    │                           │
┌───────────────────┐    ┌──────────────────────┐
│ KIP Canister (ICP)│    │ Flask Bridge (Droplet│
│ khojj-syaaa-...   │    │ api.tia.zotiak.ai    │
│                   │    │                      │
│ - User profiles   │    │ - /chat → Claude     │
│ - Token balance   │    │ - /embeddings → GPT  │
│ - Skills          │    │ - /browse → Proxy    │
│ - Conversations   │    │                      │
│ - Memory          │    │ NO AUTH ENDPOINTS    │
└───────────────────┘    └──────────────────────┘
```

---

## 📝 FLASK SIMPLIFIED - What Changed

### REMOVED (was in old app.py):
- ❌ `/auth/signup` - NO auth on Flask
- ❌ `/auth/login` - NO auth on Flask
- ❌ `/auth/verify` - NO auth on Flask
- ❌ `users_db` - NO user storage on Flask
- ❌ `bcrypt` dependency - Passwords hashed client-side
- ❌ `jwt` dependency - No JWT tokens
- ❌ SQLite database - No local storage

### KEPT (in app_simplified.py):
- ✅ `/chat` - Claude API
- ✅ `/embeddings` - OpenAI embeddings
- ✅ `/api/browse` - Web proxy (CORS bypass)
- ✅ `/api/browse/extract` - Extract page text
- ✅ `/health` - Health check

---

## 🧪 TESTING

### Test 1: Frontend Loads
Visit: https://tia.zotiak.ai (or https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/)

**Expected:** TIA login page loads

### Test 2: Email Signup (Creates User in KIP)
1. Click "Sign Up"
2. Enter email, password, name
3. Click submit

**Expected:**
- Console log: "✅ User created permanently on ICP blockchain!"
- User redirected to main app
- Principal stored in localStorage

**Verify in KIP:**
```bash
# Check user count increased
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_user_count

# Get your user (replace with your principal from console)
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_user '(principal "YOUR-PRINCIPAL")'
```

### Test 3: Email Login
1. Logout
2. Click "Login"
3. Enter same email/password
4. Click submit

**Expected:** Logs in successfully, loads main app

### Test 4: Internet Identity Login
1. Logout
2. Click "Login with Internet Identity"
3. Complete II flow

**Expected:** Creates/loads user from KIP canister

### Test 5: Chat with Tia
1. After logging in (either method)
2. Type a message to Tia
3. Send

**Expected:**
- Frontend calls KIP for Gospel
- Frontend calls Flask `/chat` with Claude
- Tia responds
- Conversation stored in KIP (if implemented)

### Test 6: Flask Has NO Auth
```bash
# These should all return 404:
curl https://api.tia.zotiak.ai/auth/signup
curl https://api.tia.zotiak.ai/auth/login
curl https://api.tia.zotiak.ai/auth/verify

# This should work:
curl https://api.tia.zotiak.ai/health
```

---

## 🔐 SECURITY NOTES

### Email/Password Flow:
1. User enters email + password
2. Password hashed **client-side** with bcryptjs
3. Hash stored in localStorage (NOT sent to server)
4. User profile created in KIP canister
5. Principal stored in localStorage

**Storage locations:**
- `localStorage['tia_pw_${email}']` - Password hash
- `localStorage['tia_principal_${email}']` - Principal mapping
- `localStorage['tia_principal']` - Current session principal
- **KIP Canister** - Complete user profile

### Internet Identity Flow:
1. User clicks "Login with II"
2. IC redirects to Internet Identity
3. User authenticates (WebAuthn/passkey)
4. Principal returned to frontend
5. User profile fetched/created in KIP canister

---

## 📊 SUCCESS CRITERIA

- [x] Frontend deployed to ICP
- [x] Frontend calls KIP for auth (not Flask)
- [x] Email signup creates user in KIP
- [x] Email login works
- [ ] Flask updated to app_simplified.py
- [ ] Flask auth endpoints removed (404)
- [ ] Chat with Tia works end-to-end
- [ ] User data persists in KIP canister

---

## 🚀 DEPLOY FLASK (Final Step)

```bash
# 1. Commit and push
git add .
git commit -m "Correct architecture: Auth via KIP, Flask for APIs only"
git push

# 2. SSH to droplet
ssh root@138.197.211.87

# 3. Pull updates
cd /root/tia-mvp
git pull

# 4. Replace app.py
sudo cp bridge/app_simplified.py /opt/tia-backend/app.py

# 5. Restart Flask
sudo systemctl restart tia-backend

# 6. Verify
curl https://api.tia.zotiak.ai/health
sudo journalctl -u tia-backend -f

# 7. Test auth removed
curl https://api.tia.zotiak.ai/auth/login
# Should return 404 ✅
```

---

## ✅ DONE!

**Architecture:**
- Frontend (ICP) → KIP (ICP) for auth & user data
- Frontend (ICP) → Flask (Droplet) for Claude/OpenAI APIs
- Zero user data on droplet
- Fully decentralized auth
- Permanent storage on blockchain

**Test your account:**
Visit https://tia.zotiak.ai and sign up!
