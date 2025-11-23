# Deploy KIP Authentication Integration

**Goal:** Permanent user storage on ICP blockchain via KIP canister

---

## What This Does

### Before (In-Memory):
```python
users_db = {}  # Lost on restart
```

### After (KIP Canister):
```python
# Email/password hashes → SQLite (local)
# User data → KIP Canister (permanent on ICP blockchain)
```

**Benefits:**
- ✅ Accounts survive server restarts
- ✅ User data permanently on ICP blockchain
- ✅ Scalable to millions of users
- ✅ Can migrate to full ICP auth later

---

## Architecture

```
User Signup/Login
    ↓
Flask Backend (Droplet)
    ├─→ SQLite: password hashes (local)
    └─→ KIP Canister: user profiles (ICP blockchain)
```

**Two-layer storage:**
1. **SQLite** (on droplet): Email → password hash mapping
2. **KIP Canister** (on ICP): Complete user profiles, token balances, settings

---

## Deployment Steps

### Step 1: Fix SSL Certificate (Required First)

```bash
ssh root@138.197.211.87

# Renew cert to include api.tia.zotiak.ai
sudo certbot certonly --nginx \
  -d tia.zotiak.ai \
  -d www.tia.zotiak.ai \
  -d api.tia.zotiak.ai \
  --force-renewal \
  --non-interactive \
  --agree-tos \
  -m admin@zotiak.ai

# Reload nginx
sudo systemctl reload nginx

# Test
curl https://api.tia.zotiak.ai/health
```

### Step 2: Update Backend Code

```bash
# On your local machine
cd C:\Users\blind\Documents\Claude\tia-mvp

# Push updates to GitHub
git add bridge/
git commit -m "Add KIP canister integration for permanent user storage"
git push

# On droplet
ssh root@138.197.211.87
cd /root/tia-mvp
git pull

# Copy new files
sudo cp -r bridge/* /opt/tia-backend/
```

### Step 3: Install New Dependencies

```bash
# On droplet
cd /opt/tia-backend
source venv/bin/activate

# Install ic-py for ICP integration
pip install -r requirements.txt

# Verify ic-py installed
python -c "import ic; print('✅ ic-py installed')"
```

### Step 4: Update app.py to Use KIP Auth

Add these imports at the top of app.py:

```python
from auth_kip import signup_with_kip, login_with_kip, verify_token_endpoint
import database  # Initializes SQLite DB
```

Replace the auth endpoints:

```python
# OLD (remove these):
@app.route('/auth/signup', methods=['POST'])
def signup():
    # ... old in-memory code

# NEW (add these):
@app.route('/auth/signup', methods=['POST'])
def signup():
    return signup_with_kip()

@app.route('/auth/login', methods=['POST'])
def login():
    return login_with_kip()

@app.route('/auth/verify', methods=['POST'])
def verify_token():
    return verify_token_endpoint()
```

### Step 5: Restart Backend

```bash
# On droplet
sudo systemctl restart tia-backend

# Check status
sudo systemctl status tia-backend

# Watch logs
sudo journalctl -u tia-backend -f
```

---

## Testing

### 1. Test Health Check

```bash
curl https://api.tia.zotiak.ai/health
```

Expected:
```json
{
  "status": "healthy",
  "gospel_loaded": true,
  "scripture_version": 1
}
```

### 2. Test Signup (Creates User in KIP)

```bash
curl -X POST https://api.tia.zotiak.ai/auth/signup \
  -H "Content-Type: application/json" \
  -d '{
    "email": "brent@zotiak.ai",
    "password": "your-password",
    "name": "Brent"
  }'
```

Expected:
```json
{
  "token": "eyJ...",
  "principal": "p3ciz-fddy6-...",
  "name": "Brent",
  "message": "✅ Account created permanently on ICP!"
}
```

### 3. Test Login

```bash
curl -X POST https://api.tia.zotiak.ai/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "brent@zotiak.ai",
    "password": "your-password"
  }'
```

### 4. Test from Frontend

Visit: https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/

1. Click "Sign Up"
2. Enter email, password, name
3. Should see: "✅ Account created permanently on ICP!"
4. Try logging in
5. Chat with Tia!

---

## Verify Data in KIP Canister

```bash
# Check user count in KIP
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_user_count

# Get specific user (replace with your principal)
dfx canister --network ic call khojj-syaaa-aaaao-a4uja-cai get_user '(principal "p3ciz-fddy6-...")'
```

---

## Database Files

### SQLite (on droplet)
```
/opt/tia-backend/tia_auth.db

Table: auth_users
- email (primary key)
- password_hash
- principal
- created_at
```

### KIP Canister (on ICP)
```
Canister: khojj-syaaa-aaaao-a4uja-cai

Stores:
- User profiles (name, email, timezone)
- Token balances
- Skills enabled
- Gospel customization
- Admin status
```

---

## Troubleshooting

### "Failed to fetch" Error

**Cause:** SSL certificate issue

**Fix:** Run Step 1 (SSL certificate renewal)

### "Failed to create user in KIP canister"

**Cause:** ic-py not installed or KIP canister not accessible

**Fix:**
```bash
# Check ic-py
pip show ic-py

# Test KIP canister connectivity
dfx canister --network ic status khojj-syaaa-aaaao-a4uja-cai
```

### Backend won't start

```bash
# Check logs
sudo journalctl -u tia-backend -n 100

# Common issues:
# - Missing ic-py: pip install ic-py
# - Database permissions: chmod 666 /opt/tia-backend/tia_auth.db
# - Import errors: Check all new files copied correctly
```

---

## Migration Path

### Phase 1 (Now): Email/Password + KIP
- ✅ Email/password signup/login
- ✅ User data permanently stored in KIP
- ✅ Works with existing frontend

### Phase 2 (Future): Add Internet Identity
- Add II login button to frontend
- Pure ICP auth (no passwords)
- Users choose: Email OR Internet Identity

### Phase 3 (Future): Full ICP Backend
- Migrate Flask to Rust canister
- 100% on-chain
- Zero servers

---

## Success Metrics

- [ ] SSL certificate includes api.tia.zotiak.ai
- [ ] New dependencies installed (ic-py)
- [ ] SQLite database created
- [ ] Signup creates user in KIP canister
- [ ] Login retrieves user from KIP
- [ ] Frontend signup/login works end-to-end
- [ ] Chat with Tia works
- [ ] Accounts survive backend restart

---

## Ready to Deploy?

1. **Fix SSL first** (Step 1)
2. **Deploy new code** (Steps 2-5)
3. **Test signup** (create your account!)
4. **Chat with Tia** 🎉

Your account will be **permanently stored on ICP blockchain**. No more losing data on restarts!

---

**Questions? Check logs:**
```bash
sudo journalctl -u tia-backend -f
```
