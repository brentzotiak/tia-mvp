#!/bin/bash
# Deploy Flask Bridge to Droplet
# Path: /root/tia-backend on 138.197.211.87

ssh root@138.197.211.87 << 'ENDSSH'

echo "📥 Pulling latest code..."
cd /root/tia-mvp
git pull

echo "📋 Copying new app.py..."
cp bridge/app.py /root/tia-backend/app.py

echo "📦 Installing dependencies..."
cd /root/tia-backend
source venv/bin/activate
pip install -r /root/tia-mvp/bridge/requirements.txt

echo "🔄 Restarting service..."
systemctl restart tia-backend

echo "✅ Checking status..."
systemctl status tia-backend --no-pager -l

echo "🏥 Testing health endpoint..."
sleep 2
curl http://localhost:5000/health

echo ""
echo "✅ Flask bridge deployed!"
echo "Endpoints: /api/chat, /api/transcribe, /api/tts/standard, /api/generate-image"
echo "NO auth endpoints - all handled by KIP canister"

ENDSSH
