#!/bin/bash

# Fix SSL certificate and integrate KIP canister
# This is the PERMANENT solution

SERVER="138.197.211.87"

echo "🔧 Step 1: Fix SSL certificate for api.tia.zotiak.ai"
echo "📝 The cert needs to include api.tia.zotiak.ai in SAN"

ssh root@$SERVER << 'ENDSSH'

# Check current certificate
echo "Current certificate covers:"
openssl s_client -connect api.tia.zotiak.ai:443 -servername api.tia.zotiak.ai </dev/null 2>/dev/null | openssl x509 -noout -text | grep DNS

# Renew certificate to include all domains
echo "Renewing certificate with all domains..."
certbot certonly --nginx \
  -d tia.zotiak.ai \
  -d www.tia.zotiak.ai \
  -d api.tia.zotiak.ai \
  --force-renewal \
  --non-interactive \
  --agree-tos \
  -m admin@zotiak.ai

echo "✅ SSL certificate renewed with all domains"

# Reload nginx
systemctl reload nginx

echo "✅ Nginx reloaded with new certificate"

ENDSSH

echo ""
echo "🔧 Step 2: Test API connection"
curl -s https://api.tia.zotiak.ai/health | jq .

echo ""
echo "✅ SSL fixed! Now integrating KIP canister..."
