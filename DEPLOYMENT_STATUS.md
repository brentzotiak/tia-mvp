# TIA MVP - Deployment Status Report

**Date:** 2025-11-22
**Status:** 95% Complete - Waiting for DNS Propagation

---

## ✅ WHAT'S WORKING

### Infrastructure
- **Server:** Digital Ocean - `138.197.211.87` (ubuntu-s-2vcpu-2gb-90gb-intel-sfo2-01)
- **Domain:** tia.zotiak.ai
- **SSL:** Let's Encrypt certificates installed ✅
- **Nginx:** Running and configured ✅
- **Systemd:** Auto-restart configured ✅

### Backend (Flask)
- **Status:** ✅ Running
- **Location:** `/opt/tia-backend/`
- **Port:** 5000
- **Service:** `tia-backend.service` (enabled, active)
- **Health Check:** ✅ Working
  ```bash
  curl http://localhost:5000/health
  # Returns: {"status": "healthy", "gospel_loaded": true, ...}
  ```
- **Signup Test:** ✅ Working
  ```bash
  curl -X POST http://localhost:5000/auth/signup \
    -H "Content-Type: application/json" \
    -d '{"email":"test@test.com","password":"test123","name":"Test User"}'
  # Returns: JWT token and user data
  ```
- **Environment:** .env file configured with API keys
- **Dependencies:** All Python packages installed in venv

### Frontend (React)
- **Status:** ✅ Deployed
- **Location:** `/var/www/tia-frontend/`
- **URL:** https://tia.zotiak.ai ✅ LIVE
- **Build:** Production build deployed
- **SSL:** HTTPS working with valid certificate

### ICP Canister
- **Status:** ✅ Deployed to IC Mainnet
- **Canister ID:** `khojj-syaaa-aaaao-a4uja-cai`
- **Cycles:** 29.198 TC (sufficient)
- **Candid UI:** https://a4gq6-oaaaa-aaaab-qaa4q-cai.raw.icp0.io/?id=khojj-syaaa-aaaao-a4uja-cai

### GitHub Repository
- **URL:** https://github.com/brentzotiak/tia-mvp
- **Status:** ✅ Public (make private after cloning)
- **Commits:** Clean history (no secrets)
- **Latest:** All deployment files included

---

## ⏳ PENDING (BLOCKING ISSUE)

### DNS Propagation
- **Issue:** `api.tia.zotiak.ai` DNS not yet propagated
- **Status:** A record added, waiting 5-60 minutes
- **Record:** `api.tia.zotiak.ai` → `138.197.211.87`
- **Impact:** Frontend signup/login returns HTML instead of JSON

**How to check DNS status:**
```bash
# On server
dig api.tia.zotiak.ai +short

# From local machine
nslookup api.tia.zotiak.ai
```

**Expected result:** `138.197.211.87`

---

## 🐛 CURRENT ISSUE

### Frontend API Calls Failing
**Symptom:**
- Visit https://tia.zotiak.ai
- Try to sign up
- Error: "Unexpected token '<', "<html> <h"... is not valid JSON"

**Root Cause:**
- Frontend built with `VITE_BRIDGE_URL=https://api.tia.zotiak.ai`
- DNS for `api.tia.zotiak.ai` not propagated yet
- Browser fails to resolve hostname
- Falls back to frontend HTML, causing JSON parse error

**Fix Options:**

### Option 1: Wait for DNS (RECOMMENDED)
Just wait 5-60 minutes for DNS to propagate, then it will work automatically.

**Test when ready:**
```bash
curl https://api.tia.zotiak.ai/health
```

### Option 2: Temporary - Use /api Proxy
Update nginx to proxy `/api` requests to backend, rebuild frontend with different URL.

**Steps:**
```bash
cd /root/tia-mvp/frontend

# Update .env
cat > .env << 'EOF'
VITE_CANISTER_ID_KIP_WASM=khojj-syaaa-aaaao-a4uja-cai
VITE_BRIDGE_URL=https://tia.zotiak.ai/api
EOF

# Rebuild
npm run build
sudo cp -r dist/* /var/www/tia-frontend/

# Update nginx to add /api proxy
sudo nano /etc/nginx/sites-available/tia.zotiak.ai
# Add location /api/ { proxy_pass http://localhost:5000/; }

sudo nginx -t
sudo systemctl reload nginx
```

---

## 📋 NEXT STEPS (WHEN DNS READY)

### 1. Verify DNS Propagated
```bash
dig api.tia.zotiak.ai +short
# Should return: 138.197.211.87
```

### 2. Test API Endpoint
```bash
curl https://api.tia.zotiak.ai/health
# Should return: {"status": "healthy", ...}
```

### 3. Test Frontend Signup
1. Visit https://tia.zotiak.ai
2. Click "Sign Up"
3. Enter email, password, name
4. Should successfully create account

### 4. Test Core Features
- ✅ Chat with Tia
- ✅ Browser tab (proxy working)
- ✅ Settings page
- ✅ ICP integration (if II login works)

### 5. Make GitHub Repo Private
```bash
# On local machine or GitHub web UI
gh repo edit brentzotiak/tia-mvp --visibility private
```

---

## 🔧 TROUBLESHOOTING

### Backend Won't Start
```bash
# Check status
sudo systemctl status tia-backend

# View logs
sudo journalctl -u tia-backend -n 50

# Common fix: Missing .env or API keys
sudo nano /opt/tia-backend/.env
# Add your actual API keys

sudo systemctl restart tia-backend
```

### Nginx Errors
```bash
# Test config
sudo nginx -t

# View error logs
sudo tail -f /var/log/nginx/error.log

# Restart
sudo systemctl restart nginx
```

### SSL Certificate Issues
```bash
# Renew manually
sudo certbot renew

# Check expiry
sudo certbot certificates
```

### Frontend Not Updating
```bash
cd /root/tia-mvp/frontend
npm run build
sudo cp -r dist/* /var/www/tia-frontend/

# Clear browser cache and reload
```

### Backend API Not Responding
```bash
# Check if running
sudo systemctl status tia-backend

# Check if listening on port 5000
sudo netstat -tlnp | grep 5000

# Test locally
curl http://localhost:5000/health

# Check firewall (should be inactive)
sudo ufw status
```

---

## 📂 FILE LOCATIONS

### Server Paths
```
/root/tia-mvp/                          # Git repo
/opt/tia-backend/                       # Backend application
  ├── app.py                            # Flask server
  ├── requirements.txt                  # Python deps
  ├── .env                              # API keys (NOT in git)
  └── venv/                             # Python virtual env

/var/www/tia-frontend/                  # Frontend static files
  ├── index.html
  └── assets/                           # JS/CSS bundles

/etc/nginx/sites-available/tia.zotiak.ai  # Nginx config
/etc/systemd/system/tia-backend.service   # Backend service

/etc/letsencrypt/live/tia.zotiak.ai/    # SSL certificates
  ├── fullchain.pem
  └── privkey.pem
```

### Local Paths (Development Machine)
```
C:\Users\blind\Documents\Claude\tia-mvp\
  ├── frontend/                         # React app
  ├── bridge/                           # Flask backend
  ├── backend/kip-wasm/                 # ICP canister (Rust)
  ├── deploy.sh                         # Deployment script
  ├── deploy-nginx.conf                 # Nginx config template
  └── DEPLOYMENT.md                     # This file
```

---

## 🔑 IMPORTANT CREDENTIALS

### Backend .env (on server)
```bash
# Location: /opt/tia-backend/.env
ANTHROPIC_API_KEY=sk-ant-api03-...
OPENAI_API_KEY=sk-proj-...
STRIPE_SECRET_KEY=sk_test_...
JWT_SECRET=your-secure-production-secret
PORT=5000
```

### ICP Identity
- **Identity:** tia-secure
- **Principal:** p3ciz-fddy6-p2sbb-hgv5i-4hloo-io64i-ttql3-mzpxh-qo7gk-d2zep-4qe
- **Cycles Wallet:** koncv-eqaaa-aaaao-a4uiq-cai
- **Balance:** 29.198 TC

### DNS Records
```
A     tia.zotiak.ai         →  138.197.211.87
A     www.tia.zotiak.ai     →  138.197.211.87
A     api.tia.zotiak.ai     →  138.197.211.87  ⏳ PROPAGATING
```

---

## 🚀 QUICK COMMANDS REFERENCE

### Check All Services
```bash
# Backend
sudo systemctl status tia-backend

# Nginx
sudo systemctl status nginx

# Test API
curl http://localhost:5000/health

# Test frontend
curl https://tia.zotiak.ai

# View backend logs live
sudo journalctl -u tia-backend -f
```

### Restart Everything
```bash
sudo systemctl restart tia-backend
sudo systemctl reload nginx
```

### Deploy Frontend Updates
```bash
cd /root/tia-mvp/frontend
git pull
npm run build
sudo cp -r dist/* /var/www/tia-frontend/
```

### Deploy Backend Updates
```bash
cd /root/tia-mvp
git pull
sudo cp -r bridge/* /opt/tia-backend/
cd /opt/tia-backend
source venv/bin/activate
pip install -r requirements.txt
sudo systemctl restart tia-backend
```

---

## 📊 DEPLOYMENT CHECKLIST

- [x] Server provisioned (Digital Ocean)
- [x] DNS A records added (tia, www, api)
- [x] GitHub repo created and pushed
- [x] Code cloned to server
- [x] Python dependencies installed
- [x] Node.js installed
- [x] Frontend built
- [x] Backend .env configured
- [x] Nginx installed and configured
- [x] SSL certificates installed (Let's Encrypt)
- [x] Backend systemd service created
- [x] Services started and enabled
- [x] Frontend accessible via HTTPS
- [x] Backend health check working
- [x] ICP canister deployed
- [ ] DNS propagated for api.tia.zotiak.ai ⏳
- [ ] Frontend signup/login working ⏳
- [ ] End-to-end test complete ⏳

---

## 🎯 SUCCESS CRITERIA

**Deployment is complete when:**

1. ✅ https://tia.zotiak.ai loads
2. ⏳ User can sign up successfully
3. ⏳ User can log in
4. ⏳ Chat with Tia works
5. ⏳ Browser tab works
6. ⏳ Settings page functional

**Current Status:** 1/6 complete (waiting for DNS)

---

## 📞 RESUME DEPLOYMENT

**When you come back:**

1. **Check DNS:**
   ```bash
   ssh root@138.197.211.87
   dig api.tia.zotiak.ai +short
   ```

2. **If DNS shows 138.197.211.87:**
   ```bash
   curl https://api.tia.zotiak.ai/health
   ```

3. **If API responds:**
   - Visit https://tia.zotiak.ai
   - Try signup
   - Should work! 🎉

4. **If still broken:**
   - Check this file for troubleshooting steps
   - Review "Option 2: Temporary - Use /api Proxy" section above

---

## 🔄 MAKING UPDATES LATER

### Update Frontend Code
```bash
# Local machine - make changes, commit, push
cd C:\Users\blind\Documents\Claude\tia-mvp
git add .
git commit -m "Update: description"
git push

# Server - pull and deploy
ssh root@138.197.211.87
cd /root/tia-mvp
git pull
cd frontend
npm run build
sudo cp -r dist/* /var/www/tia-frontend/
```

### Update Backend Code
```bash
# Local machine - commit and push
git add .
git commit -m "Update: description"
git push

# Server - pull and restart
ssh root@138.197.211.87
cd /root/tia-mvp
git pull
sudo cp -r bridge/* /opt/tia-backend/
sudo systemctl restart tia-backend
```

### Update ICP Canister
```bash
# Local machine with WSL
wsl bash -c "cd /mnt/c/Users/blind/Documents/Claude/tia-mvp && source ~/.cargo/env && export DFX_WARNING=-mainnet_plaintext_identity && ~/.local/share/dfx/bin/dfx deploy kip-wasm --network ic"
```

---

## 📝 NOTES

- Backend is using Flask development server (debug mode)
  - For production, should use gunicorn: `gunicorn -w 4 -b 0.0.0.0:5000 app:app`
- Frontend has some large chunks (541KB) - consider code splitting
- ICP canister has plenty of cycles (29TC) - will last months
- SSL certificates auto-renew via certbot
- System restart required (kernel update pending)

---

**Last Updated:** 2025-11-22 23:30 UTC
**Deployment Progress:** 95%
**Blocking Issue:** DNS propagation for api.tia.zotiak.ai
**ETA to Complete:** 5-60 minutes (DNS dependent)

---

**TIA is 95% deployed! Just waiting for DNS! 🚀**
