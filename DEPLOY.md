# TIA MVP - Deployment Guide

**Last Updated:** 2025-11-23

---

## 📦 WHAT'S READY TO DEPLOY

### ✅ Completed Changes
- **Email/Password Auth Removed** - NNS-only authentication
- **Demo Mode Added** - Try Tia without signup
- **Gospel Updated** - Demo mode onboarding instructions
- **Frontend Simplified** - Login.jsx and Signup.jsx streamlined

### 📋 Files Changed
- `frontend/src/contexts/AuthContext.jsx` - Removed email auth, added demo mode
- `frontend/src/pages/Login.jsx` - NNS + demo only
- `frontend/src/pages/Signup.jsx` - NNS + demo only
- `bridge/gospel.txt` - Added demo mode onboarding section

---

## 🚀 DEPLOYMENT STEPS

### 1. Deploy Backend (Gospel Update)

**Option A: SSH to Digital Ocean Droplet**
```bash
ssh root@138.197.211.87
cd /root/tia-mvp
git pull
cp bridge/gospel.txt /root/tia-backend/gospel.txt
systemctl restart tia-backend
systemctl status tia-backend
exit
```

**Option B: Automated Deployment**
```bash
ssh root@138.197.211.87 "cd /root/tia-mvp && git pull && cp bridge/gospel.txt /root/tia-backend/gospel.txt && systemctl restart tia-backend && sleep 3 && systemctl status tia-backend"
```

**Verify Gospel Loading:**
```bash
ssh root@138.197.211.87 "journalctl -u tia-backend -n 50 | grep Gospel"
```
Should see:
```
✅ Gospel loaded (XXXX chars)
✅ Scripture loaded (505 chars)
📖 TIA System Prompt: XXXX chars total
```

### 2. Deploy Frontend (ICP Canister)

**Build Frontend:**
```bash
cd C:\Users\blind\Documents\Claude\tia-mvp\frontend
npm run build
```

**Deploy to ICP (in WSL or where dfx is installed):**
```bash
cd /mnt/c/Users/blind/Documents/Claude/tia-mvp
export DFX_WARNING=-mainnet_plaintext_identity
dfx identity use tia-secure
dfx deploy --network ic tia_frontend
```

**Canister ID:** `or2rw-3aaaa-aaaao-a4urq-cai`

---

## ✨ NEW FEATURES

### Demo Mode
**What Users See:**
- "Try Demo (No Signup Required)" button on Login/Signup
- Full access to Tia features without authentication
- Tia guides them through NNS setup when ready
- Data not permanently saved (demo only)

**Tia's Demo Onboarding:**
- Welcomes users warmly
- Explains Internet Identity (NNS)
- Shows key features: Chat, Browser, Files, Software
- Guides through ICP benefits
- Encourages signing up with NNS

### NNS-Only Authentication
- Single "Login with Internet Identity" button
- No email/password forms
- Simplified user experience
- Email can be added in profile (optional)

---

## 📝 POST-DEPLOYMENT VERIFICATION

### Backend Checks
```bash
# Check Gospel loaded
curl http://138.197.211.87:5000/health

# Test chat with demo mode context
curl -X POST http://138.197.211.87:5000/api/chat \
  -H "Content-Type: application/json" \
  -d '{"principal":"demo-user","message":"Hi Tia! I am in demo mode","history":[]}'
```

### Frontend Checks
1. Visit: `https://or2rw-3aaaa-aaaao-a4urq-cai.icp0.io/`
2. Verify "Try Demo" button appears on Login
3. Click "Try Demo" → should enter app with demo principal
4. Ask Tia: "Am I in demo mode?" → should explain demo mode
5. Verify NNS login still works

---

## 🔧 TROUBLESHOOTING

**Gospel Not Loading:**
```bash
ssh root@138.197.211.87 "cat /root/tia-backend/gospel.txt | wc -c"
```
Should show character count matching bridge/gospel.txt

**Frontend Not Updated:**
- Clear browser cache
- Check canister deployment timestamp
- Verify `npm run build` completed successfully

**Demo Mode Not Working:**
- Check AuthContext.jsx has `isDemoMode` state
- Verify `enterDemoMode()` function exists
- Check console for errors

---

## 📊 WHAT USERS EXPERIENCE

### Before NNS Setup (Demo Mode)
1. Click "Try Demo" on Login page
2. Instantly enter app (no auth required)
3. Chat with Tia about features and NNS
4. Try all features (data not saved)
5. Click "Sign up with Internet Identity" when ready

### After NNS Setup
1. Login with Internet Identity (biometric)
2. Data saved permanently on ICP blockchain
3. Pay with Plug Wallet (ICP tokens)
4. Access across all devices with same NNS

---

**Ready to deploy and launch! 🚀**
