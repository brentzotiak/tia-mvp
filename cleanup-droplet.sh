#!/bin/bash

# TIA Droplet Cleanup Script
# Removes frontend, keeps only Flask API backend
# Run: bash cleanup-droplet.sh

set -e

SERVER="138.197.211.87"
echo "🧹 Cleaning up droplet - removing frontend, keeping Flask API only"

# Create API-only nginx config
cat > /tmp/tia-api-only.conf << 'EOF'
# API Backend - HTTP (for Let's Encrypt)
server {
    listen 80;
    server_name api.tia.zotiak.ai;

    location /.well-known/acme-challenge/ {
        root /var/www/certbot;
    }

    location / {
        return 301 https://$host$request_uri;
    }
}

# API Backend - HTTPS
server {
    listen 443 ssl http2;
    server_name api.tia.zotiak.ai;

    ssl_certificate /etc/letsencrypt/live/tia.zotiak.ai/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/tia.zotiak.ai/privkey.pem;
    include /etc/letsencrypt/options-ssl-nginx.conf;
    ssl_dhparam /etc/letsencrypt/ssl-dhparams.pem;

    location / {
        proxy_pass http://localhost:5000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_cache_bypass $http_upgrade;
    }
}
EOF

echo "📤 Uploading new nginx config..."
scp /tmp/tia-api-only.conf root@$SERVER:/tmp/

echo "🔧 Applying configuration..."
ssh root@$SERVER << 'ENDSSH'
# Backup old config
cp /etc/nginx/sites-available/tia.zotiak.ai /etc/nginx/sites-available/tia.zotiak.ai.backup

# Apply new config
mv /tmp/tia-api-only.conf /etc/nginx/sites-available/tia.zotiak.ai

# Test nginx
nginx -t

# Reload nginx
systemctl reload nginx

# Remove old frontend files
rm -rf /var/www/tia-frontend

echo "✅ Droplet cleaned up!"
echo "   - Frontend: REMOVED"
echo "   - Flask API: RUNNING (port 5000)"
echo "   - Nginx: API-only config applied"
ENDSSH

echo ""
echo "✅ Done!"
echo "Droplet now only serves Flask API at api.tia.zotiak.ai"
echo "Frontend is on ICP at or2rw-3aaaa-aaaao-a4urq-cai.icp0.io"
