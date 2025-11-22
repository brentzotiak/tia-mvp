# TIA MVP - Digital Ocean Bridge

Flask backend server connecting TIA frontend to Claude API, ICP canisters, and payment systems.

## Features

- ✅ **Chat Endpoint** - Claude API with Gospel + Scripture
- ✅ **Auth** - Email/password signup/login with JWT
- ✅ **Stripe Payments** - Checkout sessions & webhooks
- ✅ **ICP Payments** - Plug wallet integration
- ✅ **Embeddings** - OpenAI text-embedding-3-small
- ✅ **Health Checks** - Status monitoring

## Setup

### Install Dependencies

```bash
cd bridge
pip install -r requirements.txt
```

### Configure Environment

```bash
cp .env.example .env
# Edit .env with your API keys
```

### Run Locally

```bash
python app.py
```

Server runs at `http://localhost:5000`

## Endpoints

### Chat

```
POST /chat
{
  "message": "Hello Tia",
  "principal": "user-principal-id"
}

Response:
{
  "response": "Hello! How can I help you today?",
  "tokens_used": 245
}
```

### Auth - Signup

```
POST /auth/signup
{
  "email": "user@example.com",
  "password": "secure-password",
  "name": "User Name"
}

Response:
{
  "token": "jwt-token",
  "principal": "email-user-0",
  "name": "User Name"
}
```

### Auth - Login

```
POST /auth/login
{
  "email": "user@example.com",
  "password": "secure-password"
}

Response:
{
  "token": "jwt-token",
  "principal": "email-user-0",
  "name": "User Name"
}
```

### Auth - Verify

```
POST /auth/verify
Headers: Authorization: Bearer <token>

Response:
{
  "valid": true,
  "principal": "email-user-0"
}
```

### Stripe - Create Checkout

```
POST /stripe/create-checkout
{
  "priceId": "price_1SWLpvRaqBnUb0G8O3gdFICu",
  "tokens": 500,
  "principal": "user-principal",
  "successUrl": "http://localhost:5173/app?payment=success",
  "cancelUrl": "http://localhost:5173/app?payment=cancelled"
}

Response:
{
  "sessionId": "cs_test_..."
}
```

### Stripe - Webhook

```
POST /webhook/stripe
(Stripe sends events here)
```

### ICP - Purchase

```
POST /icp/purchase-tokens
{
  "principal": "user-principal",
  "tokens": 500,
  "icpAmount": 0.5
}

Response:
{
  "recipientAddress": "icp-wallet-address",
  "memo": 1234567890
}
```

### Health Check

```
GET /health

Response:
{
  "status": "healthy",
  "timestamp": "2025-11-22T18:00:00",
  "gospel_loaded": true,
  "scripture_version": 1
}
```

## Deploy to Digital Ocean

### Option 1: Manual Deployment

```bash
# SSH into your server
ssh root@138.197.211.87

# Clone/upload code
cd /var/www/tia-bridge

# Install dependencies
pip install -r requirements.txt

# Set environment variables
nano .env

# Run with gunicorn
gunicorn -w 4 -b 0.0.0.0:5000 app:app
```

### Option 2: Docker (Recommended)

```bash
# Build image
docker build -t tia-bridge .

# Run container
docker run -d -p 5000:5000 --env-file .env tia-bridge
```

### Option 3: Systemd Service

Create `/etc/systemd/system/tia-bridge.service`:

```ini
[Unit]
Description=TIA Bridge Flask Server
After=network.target

[Service]
User=www-data
WorkingDirectory=/var/www/tia-bridge
Environment="PATH=/usr/local/bin"
ExecStart=/usr/local/bin/gunicorn -w 4 -b 0.0.0.0:5000 app:app
Restart=always

[Install]
WantedBy=multi-user.target
```

Then:
```bash
sudo systemctl enable tia-bridge
sudo systemctl start tia-bridge
```

## Testing

### Test Chat

```bash
curl -X POST http://localhost:5000/chat \
  -H "Content-Type: application/json" \
  -d '{"message":"Hello Tia","principal":"test-user"}'
```

### Test Signup

```bash
curl -X POST http://localhost:5000/auth/signup \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123","name":"Test User"}'
```

### Test Health

```bash
curl http://localhost:5000/health
```

## TODO for Production

- [ ] Replace in-memory users_db with real database (PostgreSQL)
- [ ] Add rate limiting
- [ ] Implement proper ICP canister calls
- [ ] Add Vector DB integration
- [ ] Configure Stripe webhook secret
- [ ] Set up SSL/HTTPS
- [ ] Add logging and monitoring
- [ ] Implement error tracking (Sentry)
- [ ] Add user session management
- [ ] Implement token deduction logic

## Development

```bash
# Run with auto-reload
FLASK_ENV=development python app.py

# Run tests
python -m pytest tests/
```

---

**Ready to connect TIA frontend to the world! 🚀**
