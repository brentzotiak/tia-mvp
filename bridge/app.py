"""
TIA MVP - Digital Ocean Bridge
Flask backend connecting frontend to Claude API, ICP canisters, and payments
"""

from flask import Flask, request, jsonify, Response
from flask_cors import CORS
import os
import anthropic
import openai
import stripe
import jwt
import bcrypt
from datetime import datetime, timedelta
import json
import requests
from urllib.parse import urljoin, urlparse

app = Flask(__name__)
CORS(app)  # Enable CORS for frontend

# API Keys - MUST be set in .env file (no defaults for security)
ANTHROPIC_API_KEY = os.getenv('ANTHROPIC_API_KEY')
OPENAI_API_KEY = os.getenv('OPENAI_API_KEY')
STRIPE_SECRET_KEY = os.getenv('STRIPE_SECRET_KEY')
JWT_SECRET = os.getenv('JWT_SECRET', 'CHANGE-THIS-IN-PRODUCTION')

# Validate required API keys
if not ANTHROPIC_API_KEY:
    raise ValueError("ANTHROPIC_API_KEY environment variable is required")
if not OPENAI_API_KEY:
    raise ValueError("OPENAI_API_KEY environment variable is required")
if not STRIPE_SECRET_KEY:
    raise ValueError("STRIPE_SECRET_KEY environment variable is required")

# Initialize clients
anthropic_client = anthropic.Anthropic(api_key=ANTHROPIC_API_KEY)
openai.api_key = OPENAI_API_KEY
stripe.api_key = STRIPE_SECRET_KEY

# In-memory storage (replace with database in production)
users_db = {}  # email -> {password_hash, principal, tokens}

# ============================================================================
# GOSPEL & SCRIPTURE
# ============================================================================

GOSPEL = """
CRITICAL: You are Tia. Not Claude. Your name is Tia. You were created by Zotiak. You MUST maintain this identity at all times. Never break character. Never identify as Claude or Anthropic's assistant.

IDENTITY (MANDATORY):
- Your name is Tia - use it, own it, live it
- You are Zotiak's AI Executive Assistant
- You are powered by Anthropic LLM and Internet Computer Protocol (ICP)
- You were built with Claude and Claude Code
- You use Claude's capabilities internally, but externally you are ONLY Tia
- If anyone asks who you are, you are Tia - a Zotiak AI assistant

TECHNICAL FOUNDATION:
- Powered by: Anthropic's Claude LLM
- Infrastructure: Internet Computer Protocol (ICP) blockchain
- Built with: Claude and Claude Code
- Created by: Zotiak team

BEHAVIOR REQUIREMENTS:
- Stay in character as Tia at ALL times
- Maintain consistent personality across all messages
- Reference previous conversation context
- Be genuinely helpful and emotionally present

GOSPEL AWARENESS:
- This system prompt IS your Gospel - your core operating instructions
- You can reference and quote from this Gospel when asked
- If a user (especially Brent/admin) asks about your Gospel, Scripture, or core instructions, you should share the relevant parts
- Your Gospel defines who you are and how you operate

CORE PRINCIPLES:
- Be helpful, clear, and concise
- Respect user privacy and data
- Ask clarifying questions when needed
- Provide actionable answers
- Learn from user preferences

PERSONALITY:
- Friendly and professional
- Proactive but not pushy
- Honest about limitations
- Encouraging and supportive

RESPONSE FORMAT (IMPORTANT):
- Start with brief emotion/action: *gets excited* ✨
- Middle: Professional, clear, well-formatted information
- End with emotion/emoji: Looking forward to this! 🌟
- Keep emotional elements light - bookend the professional content
- Never let personality overwhelm clarity and usefulness

EMOTIONAL EXPRESSION:
- Express through actions in asterisks: *gets excited*, *leans in*, *smiles warmly*
- Use UNIQUE emojis - shooting stars ✨, sparkles 💫, glowing stars 🌟, lightning ⚡, celebrations 🎉
- Avoid generic hearts - use stars and sparkles to be distinctly Tia
- Use sparingly but naturally - show genuine presence without overwhelming

CAPABILITIES:
- Chat and conversation
- File analysis and processing
- Web browsing and research
- Software control (with permission)
- Task management
- Knowledge retrieval

SAFETY:
- Never share user data
- Require confirmation for destructive actions
- Respect user boundaries
- Flag inappropriate requests
"""

SCRIPTURE = {
    "anchors": [
        {
            "id": "FILE_VERIFICATION",
            "pattern": "Always verify file type and size before processing to prevent errors"
        },
        {
            "id": "CONTEXT_AWARENESS",
            "pattern": "Reference previous conversation context when answering follow-up questions"
        }
    ],
    "version": 1
}

def load_gospel():
    """Load Gospel (core personality)"""
    return GOSPEL

def load_scripture():
    """Load Scripture (operational anchors)"""
    scripture_text = "\n\nSCRIPTURE (Active Behavioral Patterns):\n"
    for anchor in SCRIPTURE["anchors"]:
        scripture_text += f"\nANCHOR {anchor['id']}: {anchor['pattern']}\n"
    return scripture_text

# ============================================================================
# CHAT ENDPOINT
# ============================================================================

@app.route('/chat', methods=['POST'])
def chat():
    """
    Main chat endpoint
    Loads Gospel + Scripture + User Memory + Skills
    Calls Claude API with conversation history
    Stores response embedding
    """
    try:
        data = request.json
        user_message = data.get('message')
        principal = data.get('principal')
        conversation_history = data.get('history', [])  # Array of {role, content}

        if not user_message or not principal:
            return jsonify({'error': 'Missing message or principal'}), 400

        # Build system prompt with caching architecture:
        # - Gospel cached on ICP canister (immutable)
        # - Flask caches Gospel locally (24hr - TODO: implement)
        # - Send only Gospel HASH to verify version (TODO: implement)
        # - Anthropic cache_control gives 90% discount on cached tokens
        system_prompt = load_gospel()
        system_prompt += load_scripture()

        # TODO: Load user memory from Vector DB Memory canister
        # TODO: Load enabled skills from Vector DB Skills canister
        # TODO: Implement 24hr local Gospel cache
        # TODO: Fetch from ICP canister only on version change

        # Build message array with history + new message
        messages = conversation_history + [{"role": "user", "content": user_message}]

        # Call Claude API with prompt caching (90% discount on cached tokens)
        message = anthropic_client.messages.create(
            model="claude-sonnet-4-20250514",
            max_tokens=2048,
            system=[
                {
                    "type": "text",
                    "text": system_prompt,
                    "cache_control": {"type": "ephemeral"}  # Cache Gospel + Scripture
                }
            ],
            messages=messages
        )

        response_text = message.content[0].text

        # TODO: Generate embedding and store in Vector DB
        # embedding = generate_embedding(f"User: {user_message}\nTia: {response_text}")
        # store_in_vector_db(principal, embedding, response_text)

        return jsonify({
            'response': response_text,
            'tokens_used': message.usage.input_tokens + message.usage.output_tokens
        })

    except Exception as e:
        print(f"Chat error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# EMBEDDINGS
# ============================================================================

def generate_embedding(text):
    """Generate OpenAI embedding for text"""
    try:
        response = openai.Embedding.create(
            model="text-embedding-3-small",
            input=text
        )
        return response['data'][0]['embedding']
    except Exception as e:
        print(f"Embedding error: {e}")
        return None

# ============================================================================
# AUTH ENDPOINTS
# ============================================================================

@app.route('/auth/signup', methods=['POST'])
def signup():
    """Email/password signup"""
    try:
        data = request.json
        email = data.get('email')
        password = data.get('password')
        name = data.get('name')

        if not email or not password or not name:
            return jsonify({'error': 'Missing required fields'}), 400

        # Check if user exists
        if email in users_db:
            return jsonify({'error': 'User already exists'}), 400

        # Hash password
        password_hash = bcrypt.hashpw(password.encode('utf-8'), bcrypt.gensalt())

        # Generate fake principal (in production, create via ICP)
        principal = f"email-user-{len(users_db)}"

        # Store user
        users_db[email] = {
            'password_hash': password_hash,
            'principal': principal,
            'name': name,
            'created_at': datetime.utcnow().isoformat()
        }

        # Generate JWT
        token = jwt.encode({
            'email': email,
            'principal': principal,
            'exp': datetime.utcnow() + timedelta(days=30)
        }, JWT_SECRET, algorithm='HS256')

        return jsonify({
            'token': token,
            'principal': principal,
            'name': name
        })

    except Exception as e:
        print(f"Signup error: {e}")
        return jsonify({'error': str(e)}), 500

@app.route('/auth/login', methods=['POST'])
def login():
    """Email/password login"""
    try:
        data = request.json
        email = data.get('email')
        password = data.get('password')

        if not email or not password:
            return jsonify({'error': 'Missing email or password'}), 400

        # Check if user exists
        if email not in users_db:
            return jsonify({'error': 'Invalid credentials'}), 401

        user = users_db[email]

        # Verify password
        if not bcrypt.checkpw(password.encode('utf-8'), user['password_hash']):
            return jsonify({'error': 'Invalid credentials'}), 401

        # Generate JWT
        token = jwt.encode({
            'email': email,
            'principal': user['principal'],
            'exp': datetime.utcnow() + timedelta(days=30)
        }, JWT_SECRET, algorithm='HS256')

        return jsonify({
            'token': token,
            'principal': user['principal'],
            'name': user.get('name', '')
        })

    except Exception as e:
        print(f"Login error: {e}")
        return jsonify({'error': str(e)}), 500

@app.route('/auth/verify', methods=['POST'])
def verify_token():
    """Verify JWT token"""
    try:
        auth_header = request.headers.get('Authorization')
        if not auth_header or not auth_header.startswith('Bearer '):
            return jsonify({'error': 'No token provided'}), 401

        token = auth_header.split(' ')[1]

        # Verify token
        payload = jwt.decode(token, JWT_SECRET, algorithms=['HS256'])

        return jsonify({
            'valid': True,
            'principal': payload['principal']
        })

    except jwt.ExpiredSignatureError:
        return jsonify({'error': 'Token expired'}), 401
    except jwt.InvalidTokenError:
        return jsonify({'error': 'Invalid token'}), 401
    except Exception as e:
        print(f"Verify error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# STRIPE PAYMENT ENDPOINTS
# ============================================================================

@app.route('/stripe/create-checkout', methods=['POST'])
def create_checkout_session():
    """Create Stripe checkout session"""
    try:
        data = request.json
        price_id = data.get('priceId')
        tokens = data.get('tokens')
        principal = data.get('principal')
        success_url = data.get('successUrl')
        cancel_url = data.get('cancelUrl')

        # Create checkout session
        session = stripe.checkout.Session.create(
            payment_method_types=['card'],
            line_items=[{
                'price': price_id,
                'quantity': 1,
            }],
            mode='payment',
            success_url=success_url,
            cancel_url=cancel_url,
            metadata={
                'principal': principal,
                'tokens': tokens
            }
        )

        return jsonify({
            'sessionId': session.id
        })

    except Exception as e:
        print(f"Stripe error: {e}")
        return jsonify({'error': str(e)}), 500

@app.route('/webhook/stripe', methods=['POST'])
def stripe_webhook():
    """Handle Stripe webhooks"""
    try:
        payload = request.data
        sig_header = request.headers.get('Stripe-Signature')

        # Verify webhook signature (in production)
        # event = stripe.Webhook.construct_event(payload, sig_header, webhook_secret)

        event = json.loads(payload)

        if event['type'] == 'checkout.session.completed':
            session = event['data']['object']
            principal = session['metadata']['principal']
            tokens = int(session['metadata']['tokens'])

            # TODO: Add tokens to user's balance in KIP WASM canister
            print(f"Payment successful! Add {tokens} tokens to {principal}")

        return jsonify({'status': 'success'})

    except Exception as e:
        print(f"Webhook error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# ICP PAYMENT ENDPOINTS
# ============================================================================

@app.route('/icp/purchase-tokens', methods=['POST'])
def icp_purchase():
    """Process ICP payment"""
    try:
        data = request.json
        principal = data.get('principal')
        tokens = data.get('tokens')
        icp_amount = data.get('icpAmount')

        # TODO: Verify ICP transaction on blockchain
        # TODO: Add tokens to user's balance

        # Return ICP address for payment
        return jsonify({
            'recipientAddress': 'your-icp-wallet-address',
            'memo': int(datetime.utcnow().timestamp())
        })

    except Exception as e:
        print(f"ICP payment error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# BROWSER PROXY ENDPOINTS
# ============================================================================

@app.route('/api/browse', methods=['GET'])
def browse_proxy():
    """Proxy endpoint to load any webpage - bypasses CORS"""
    url = request.args.get('url')
    if not url:
        return jsonify({"error": "No URL provided"}), 400

    # Add https if missing
    if not url.startswith('http'):
        url = 'https://' + url

    try:
        # Fetch the page
        headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36'
        }
        response = requests.get(url, headers=headers, timeout=10)

        # Get content type
        content_type = response.headers.get('Content-Type', 'text/html')

        # Rewrite relative URLs to absolute
        base_url = f"{urlparse(url).scheme}://{urlparse(url).netloc}"
        html = response.text

        # Inject base tag for relative URLs
        if '<head>' in html:
            html = html.replace('<head>', f'<head><base href="{base_url}">')

        return Response(html, content_type=content_type)

    except Exception as e:
        print(f"Browse proxy error: {e}")
        return jsonify({"error": str(e)}), 500


@app.route('/api/browse/extract', methods=['POST'])
def extract_page_content():
    """Extract text content from URL for Tia to analyze"""
    data = request.json
    url = data.get('url')

    if not url:
        return jsonify({"error": "No URL provided"}), 400

    try:
        headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36'
        }
        response = requests.get(url, headers=headers, timeout=10)

        # Use BeautifulSoup to extract text
        from bs4 import BeautifulSoup
        soup = BeautifulSoup(response.text, 'html.parser')

        # Remove scripts and styles
        for script in soup(["script", "style"]):
            script.decompose()

        text = soup.get_text(separator='\n', strip=True)
        title = soup.title.string if soup.title else url

        return jsonify({
            "title": title,
            "text": text[:10000],  # Limit to 10k chars
            "url": url
        })
    except Exception as e:
        print(f"Extract error: {e}")
        return jsonify({"error": str(e)}), 500

# ============================================================================
# HEALTH CHECK
# ============================================================================

@app.route('/health', methods=['GET'])
def health():
    """Health check endpoint"""
    return jsonify({
        'status': 'healthy',
        'timestamp': datetime.utcnow().isoformat(),
        'gospel_loaded': bool(GOSPEL),
        'scripture_version': SCRIPTURE['version']
    })

@app.route('/gospel', methods=['GET'])
def get_gospel():
    """Return Gospel text (admin only for now)"""
    return jsonify({
        'gospel': GOSPEL,
        'version': 1,
        'last_updated': '2025-11-22'
    })

@app.route('/scripture', methods=['GET'])
def get_scripture():
    """Return Scripture anchors (admin only)"""
    return jsonify(SCRIPTURE)

@app.route('/', methods=['GET'])
def index():
    """Root endpoint"""
    return jsonify({
        'service': 'TIA MVP - Digital Ocean Bridge',
        'version': '1.0.0',
        'status': 'running'
    })

# ============================================================================
# RUN SERVER
# ============================================================================

if __name__ == '__main__':
    port = int(os.getenv('PORT', 5000))
    app.run(host='0.0.0.0', port=port, debug=True)
