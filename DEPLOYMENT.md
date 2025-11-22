# TIA Deployment Guide

**Live URLs:**
- Frontend: https://tia.zotiak.ai
- API: https://api.tia.zotiak.ai
- ICP Canister: https://khojj-syaaa-aaaao-a4uja-cai.icp0.io

---

## DNS CONFIGURATION

**Point these DNS records to: 138.197.211.87**

```
A     tia.zotiak.ai         →  138.197.211.87
A     www.tia.zotiak.ai     →  138.197.211.87
A     api.tia.zotiak.ai     →  138.197.211.87
CNAME www                   →  tia.zotiak.ai
```

---

## DEPLOYMENT STEPS

### 1. Upload Files to Server

**Frontend (built):**
```bash
scp -r frontend/dist/* root@138.197.211.87:/var/www/tia-frontend/
```

**Backend:**
```bash
scp -r bridge/* root@138.197.211.87:/opt/tia-backend/
scp deploy.sh root@138.197.211.87:/root/
scp deploy-nginx.conf root@138.197.211.87:/root/
```

### 2. SSH into Server

```bash
ssh root@138.197.211.87
```

### 3. Run Deployment Script

```bash
chmod +x /root/deploy.sh
bash /root/deploy.sh
```

This will:
- ✅ Install nginx, Python, certbot
- ✅ Deploy frontend to /var/www/tia-frontend
- ✅ Deploy backend to /opt/tia-backend
- ✅ Create systemd service for Flask
- ✅ Configure nginx
- ✅ Setup SSL certificates (Let's Encrypt)
- ✅ Start all services

### 4. Update Frontend .env for Production

**Before building, update `frontend/.env`:**
```bash
VITE_BRIDGE_URL=https://api.tia.zotiak.ai
VITE_CANISTER_ID_KIP_WASM=khojj-syaaa-aaaao-a4uja-cai
```

Then rebuild:
```bash
cd frontend
npm run build
```

### 5. Create Backend .env on Server

SSH to server and create `/opt/tia-backend/.env`:
```bash
ANTHROPIC_API_KEY=sk-ant-api03-...
OPENAI_API_KEY=sk-proj-...
STRIPE_SECRET_KEY=sk_test_...
JWT_SECRET=your-production-secret-change-this
PORT=5000
```

---

## VERIFY DEPLOYMENT

### Check Services
```bash
# Backend status
sudo systemctl status tia-backend

# Nginx status
sudo systemctl status nginx

# View backend logs
sudo journalctl -u tia-backend -f
```

### Test Endpoints
```bash
# Health check
curl https://api.tia.zotiak.ai/health

# Gospel
curl https://api.tia.zotiak.ai/gospel

# Frontend
curl https://tia.zotiak.ai
```

---

## TROUBLESHOOTING

### Backend won't start
```bash
# Check logs
sudo journalctl -u tia-backend -n 50

# Restart
sudo systemctl restart tia-backend
```

### Nginx errors
```bash
# Test config
sudo nginx -t

# Check logs
sudo tail -f /var/log/nginx/error.log

# Restart
sudo systemctl restart nginx
```

### SSL issues
```bash
# Renew manually
sudo certbot renew

# Test renewal
sudo certbot renew --dry-run
```

### Update deployment
```bash
# Upload new files
scp -r frontend/dist/* root@138.197.211.87:/var/www/tia-frontend/
scp -r bridge/* root@138.197.211.87:/opt/tia-backend/

# Restart services
ssh root@138.197.211.87
sudo systemctl restart tia-backend
sudo systemctl reload nginx
```

---

## FIREWALL SETUP

```bash
# Allow HTTP/HTTPS
sudo ufw allow 80/tcp
sudo ufw allow 443/tcp
sudo ufw allow 22/tcp  # SSH
sudo ufw enable
```

---

## MONITORING

### Check disk space
```bash
df -h
```

### Check memory
```bash
free -h
```

### Check processes
```bash
htop
```

### SSL auto-renewal
Certbot automatically renews. Test with:
```bash
sudo certbot renew --dry-run
```

---

## QUICK COMMANDS

```bash
# Restart everything
sudo systemctl restart tia-backend nginx

# View logs
sudo journalctl -u tia-backend -f

# Update code
scp -r dist/* root@138.197.211.87:/var/www/tia-frontend/
ssh root@138.197.211.87 "sudo systemctl reload nginx"
```

---

**After deployment, visit:**
- https://tia.zotiak.ai (Frontend)
- https://api.tia.zotiak.ai/health (API health check)

✅ TIA is LIVE!
