#!/bin/bash
# TIA Deployment Script for Digital Ocean
# Run on server: bash deploy.sh

set -e

echo "🚀 TIA Deployment Starting..."

# Update system
echo "📦 Updating system..."
sudo apt update && sudo apt upgrade -y

# Install dependencies
echo "📦 Installing dependencies..."
sudo apt install -y python3-pip python3-venv nginx certbot python3-certbot-nginx

# Create directories
echo "📁 Creating directories..."
sudo mkdir -p /var/www/tia-frontend
sudo mkdir -p /opt/tia-backend

# Deploy Frontend
echo "🎨 Deploying frontend..."
sudo rm -rf /var/www/tia-frontend/*
# Upload your dist/ folder contents here
# scp -r dist/* root@138.197.211.87:/var/www/tia-frontend/

# Deploy Backend
echo "🔧 Deploying backend..."
sudo rm -rf /opt/tia-backend/*
# Upload your bridge/ folder here
# scp -r bridge/* root@138.197.211.87:/opt/tia-backend/

# Install Python dependencies
cd /opt/tia-backend
python3 -m venv venv
source venv/bin/activate
pip install -r requirements.txt

# Create systemd service for Flask
echo "⚙️ Creating Flask service..."
sudo tee /etc/systemd/system/tia-backend.service > /dev/null <<EOF
[Unit]
Description=TIA Flask Backend
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=/opt/tia-backend
Environment="PATH=/opt/tia-backend/venv/bin"
ExecStart=/opt/tia-backend/venv/bin/python app.py
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
EOF

# Configure nginx
echo "🌐 Configuring nginx..."
sudo cp deploy-nginx.conf /etc/nginx/sites-available/tia.zotiak.ai
sudo ln -sf /etc/nginx/sites-available/tia.zotiak.ai /etc/nginx/sites-enabled/
sudo rm -f /etc/nginx/sites-enabled/default

# Test nginx config
sudo nginx -t

# Start services
echo "🚀 Starting services..."
sudo systemctl daemon-reload
sudo systemctl enable tia-backend
sudo systemctl start tia-backend
sudo systemctl restart nginx

# Setup SSL
echo "🔒 Setting up SSL..."
sudo certbot --nginx -d tia.zotiak.ai -d www.tia.zotiak.ai -d api.tia.zotiak.ai --non-interactive --agree-tos -m admin@zotiak.ai

echo "✅ Deployment complete!"
echo ""
echo "Frontend: https://tia.zotiak.ai"
echo "API: https://api.tia.zotiak.ai"
echo ""
echo "Check status:"
echo "  sudo systemctl status tia-backend"
echo "  sudo systemctl status nginx"
