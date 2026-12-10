"""
TIA Flask Bridge - External API Proxy Only
NO auth, NO user storage - just API calls
"""

from flask import Flask, request, jsonify
from flask_cors import CORS
import os
try:
    import anthropic
except ImportError:  # Anthropic is an optional fallback, not a requirement
    anthropic = None
from openai import OpenAI
from datetime import datetime, timedelta
import json

app = Flask(__name__)
CORS(app)

# API Keys
ANTHROPIC_API_KEY = os.getenv('ANTHROPIC_API_KEY')
OPENAI_API_KEY = os.getenv('OPENAI_API_KEY')

if not OPENAI_API_KEY and not ANTHROPIC_API_KEY:
    raise ValueError("OPENAI_API_KEY is required (Anthropic is an optional fallback)")

openai_client = OpenAI(api_key=OPENAI_API_KEY) if OPENAI_API_KEY else None
anthropic_client = anthropic.Anthropic(api_key=ANTHROPIC_API_KEY) if (anthropic and ANTHROPIC_API_KEY) else None

# OpenAI is the primary brain; Anthropic only if configured.
PRIMARY_MODEL = os.getenv('TIA_MODEL', 'gpt-4o')
FALLBACK_MODEL = os.getenv('TIA_FALLBACK_MODEL', 'claude-sonnet-4-20250514')
VISION_MODEL = os.getenv('TIA_VISION_MODEL', 'gpt-4o')
IMAGE_MODEL = os.getenv('TIA_IMAGE_MODEL', 'dall-e-3')

# ============================================================================
# DEMO MODE - IP-based Credit System
# ============================================================================

DEMO_CREDITS_PER_IP = 25  # ~20-30 messages for intro + NNS guidance
DEMO_LOCKOUT_HOURS = 24   # 24-hour rate limiting

# In-memory storage (use Redis in production)
demo_usage = {}  # {ip_address: {"credits": int, "last_used": timestamp}}

def get_client_ip():
    """Get client IP address from request"""
    if request.headers.get('X-Forwarded-For'):
        return request.headers.get('X-Forwarded-For').split(',')[0].strip()
    return request.remote_addr

def check_demo_credits(ip_address):
    """Check if IP has demo credits available"""
    now = datetime.now()

    if ip_address not in demo_usage:
        # First time demo user
        demo_usage[ip_address] = {
            "credits": DEMO_CREDITS_PER_IP,
            "last_used": now.isoformat()
        }
        return {
            "allowed": True,
            "credits_remaining": DEMO_CREDITS_PER_IP,
            "message": "Demo credits granted! You have ~25 messages to explore."
        }

    usage = demo_usage[ip_address]
    last_used = datetime.fromisoformat(usage["last_used"])
    hours_since_last = (now - last_used).total_seconds() / 3600

    # Check 24-hour lockout
    if hours_since_last < DEMO_LOCKOUT_HOURS and usage["credits"] <= 0:
        return {
            "allowed": False,
            "credits_remaining": 0,
            "message": f"Demo already used from this IP. Try again in {int(DEMO_LOCKOUT_HOURS - hours_since_last)} hours or create Internet Identity!",
            "hours_until_reset": int(DEMO_LOCKOUT_HOURS - hours_since_last)
        }

    # Reset credits after 24 hours
    if hours_since_last >= DEMO_LOCKOUT_HOURS:
        usage["credits"] = DEMO_CREDITS_PER_IP
        usage["last_used"] = now.isoformat()

    # Check if credits available
    if usage["credits"] <= 0:
        return {
            "allowed": False,
            "credits_remaining": 0,
            "message": "Demo credits used! Create your NNS to unlock full access.",
        }

    return {
        "allowed": True,
        "credits_remaining": usage["credits"],
        "message": f"{usage['credits']} messages remaining in demo."
    }

def use_demo_credit(ip_address):
    """Use one demo credit for this IP"""
    if ip_address in demo_usage:
        demo_usage[ip_address]["credits"] -= 1
        demo_usage[ip_address]["last_used"] = datetime.now().isoformat()
        return demo_usage[ip_address]["credits"]
    return 0

# ============================================================================
# GOSPEL & SCRIPTURE LOADING
# ============================================================================

def load_gospel_and_scripture():
    """Load Gospel (core identity) and Scripture (operational anchors)"""
    gospel_path = os.path.join(os.path.dirname(__file__), 'gospel.txt')
    scripture_path = os.path.join(os.path.dirname(__file__), 'scripture.txt')

    gospel = ""
    scripture = ""

    try:
        if os.path.exists(gospel_path):
            with open(gospel_path, 'r', encoding='utf-8') as f:
                gospel = f.read().strip()
            print(f'✅ Gospel loaded ({len(gospel)} chars)')
        else:
            print('⚠️ gospel.txt not found')
    except Exception as e:
        print(f'❌ Error loading gospel: {e}')

    try:
        if os.path.exists(scripture_path):
            with open(scripture_path, 'r', encoding='utf-8') as f:
                scripture = f.read().strip()
            print(f'✅ Scripture loaded ({len(scripture)} chars)')
        else:
            print('⚠️ scripture.txt not found')
    except Exception as e:
        print(f'❌ Error loading scripture: {e}')

    # Combine Gospel + Scripture
    if gospel and scripture:
        return f"{gospel}\n\n{scripture}"
    elif gospel:
        return gospel
    elif scripture:
        return scripture
    else:
        return ""

# Load at startup
TIA_SYSTEM_PROMPT = load_gospel_and_scripture()
print(f'📖 TIA System Prompt: {len(TIA_SYSTEM_PROMPT)} chars total')


def call_llm(system_prompt, messages, max_tokens=2048, model=None):
    """One brain, two providers: OpenAI first, Anthropic only if configured."""
    if openai_client:
        resp = openai_client.chat.completions.create(
            model=model or PRIMARY_MODEL,
            max_tokens=max_tokens,
            messages=[{"role": "system", "content": system_prompt}] + messages,
        )
        usage = getattr(resp, 'usage', None)
        return {
            'text': resp.choices[0].message.content or '',
            'tokens': (usage.prompt_tokens + usage.completion_tokens) if usage else 0,
            'provider': 'openai',
        }
    if anthropic_client:
        resp = anthropic_client.messages.create(
            model=FALLBACK_MODEL,
            max_tokens=max_tokens,
            system=system_prompt,
            messages=messages,
        )
        usage = getattr(resp, 'usage', None)
        return {
            'text': resp.content[0].text,
            'tokens': (usage.input_tokens + usage.output_tokens) if usage else 0,
            'provider': 'anthropic',
        }
    raise RuntimeError('No LLM provider configured')


def call_vision(image_url, prompt):
    """Describe an image. OpenAI vision, Anthropic as fallback."""
    if openai_client:
        resp = openai_client.chat.completions.create(
            model=VISION_MODEL,
            max_tokens=1024,
            messages=[{"role": "user", "content": [
                {"type": "image_url", "image_url": {"url": image_url}},
                {"type": "text", "text": prompt},
            ]}],
        )
        return resp.choices[0].message.content or ''
    if anthropic_client:
        resp = anthropic_client.messages.create(
            model="claude-3-5-sonnet-20241022",
            max_tokens=1024,
            messages=[{"role": "user", "content": [
                {"type": "image", "source": {"type": "url", "url": image_url}},
                {"type": "text", "text": prompt},
            ]}],
        )
        return resp.content[0].text
    raise RuntimeError('No vision provider configured')

# ============================================================================
# CHAT - Claude API
# ============================================================================

@app.route('/api/chat', methods=['POST'])
def chat():
    try:
        data = request.json
        message = data.get('message')
        history = data.get('history', [])
        principal = data.get('principal', 'anonymous')

        # DEMO MODE: Check credits if demo user
        is_demo = principal == 'demo-user'
        demo_status = None

        if is_demo:
            client_ip = get_client_ip()
            credit_check = check_demo_credits(client_ip)

            if not credit_check["allowed"]:
                # Demo credits exhausted
                return jsonify({
                    'response': credit_check["message"],
                    'demo_credits_remaining': 0,
                    'demo_exhausted': True,
                    'requires_nns': True
                }), 403

            # Use one credit
            remaining = use_demo_credit(client_ip)
            demo_status = {
                'credits_remaining': remaining,
                'message': credit_check["message"]
            }

            print(f'💳 Demo user from IP {client_ip}: {remaining} credits remaining')

        messages = history + [{"role": "user", "content": message}]

        # Use loaded Gospel + Scripture
        system_prompt = TIA_SYSTEM_PROMPT

        # If no Gospel/Scripture loaded, use fallback
        if not system_prompt:
            system_prompt = "You are Tia, a helpful AI assistant."

        # Add demo mode intro for first message
        if is_demo and len(history) == 0:
            demo_intro = """
DEMO MODE INTRO:
- User is trying Tia in demo mode (limited messages)
- Welcome them warmly and briefly explain what you can do
- Encourage them to create Internet Identity (NNS) for full access
- Be helpful and show your capabilities
"""
            system_prompt = f"{system_prompt}\n\n{demo_intro}"

        reply = call_llm(system_prompt, messages)

        result = {
            'response': reply['text'],
            'tokens': reply['tokens'],
            'provider': reply['provider'],
        }

        # Add demo status if applicable
        if demo_status:
            result['demo_credits_remaining'] = demo_status['credits_remaining']
            result['demo_message'] = demo_status['message']

        return jsonify(result)
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# TRANSCRIBE - Whisper
# ============================================================================

@app.route('/api/transcribe', methods=['POST'])
def transcribe():
    try:
        if 'audio' not in request.files:
            return jsonify({'error': 'No audio file'}), 400

        audio = request.files['audio']

        response = openai_client.audio.transcriptions.create(
            model="whisper-1",
            file=audio
        )

        return jsonify({'text': response.text})
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# TTS - Text to Speech
# ============================================================================

@app.route('/api/tts/standard', methods=['POST'])
def tts_standard():
    """Edge TTS (Microsoft, FREE)"""
    try:
        import edge_tts
        import asyncio

        data = request.json
        text = data.get('text')
        voice = data.get('voice', 'en-US-AriaNeural')

        async def generate():
            communicate = edge_tts.Communicate(text, voice)
            audio_data = b''
            async for chunk in communicate.stream():
                if chunk["type"] == "audio":
                    audio_data += chunk["data"]
            return audio_data

        audio = asyncio.run(generate())
        return audio, 200, {'Content-Type': 'audio/mpeg'}
    except Exception as e:
        return jsonify({'error': str(e)}), 500

@app.route('/api/tts/premium', methods=['POST'])
def tts_premium():
    """ElevenLabs TTS"""
    try:
        import requests as req

        data = request.json
        text = data.get('text')
        voice_id = data.get('voice_id', 'EXAVITQu4vr4xnSDxMaL')

        elevenlabs_key = os.getenv('ELEVENLABS_API_KEY')
        if not elevenlabs_key:
            return jsonify({'error': 'ElevenLabs API key not configured'}), 500

        url = f"https://api.elevenlabs.io/v1/text-to-speech/{voice_id}"
        headers = {"xi-api-key": elevenlabs_key}
        payload = {"text": text, "model_id": "eleven_monolingual_v1"}

        response = req.post(url, json=payload, headers=headers)

        if response.status_code == 200:
            return response.content, 200, {'Content-Type': 'audio/mpeg'}
        else:
            return jsonify({'error': 'ElevenLabs API error'}), 500
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# VISION - Claude Vision
# ============================================================================

@app.route('/api/vision', methods=['POST'])
def vision():
    try:
        data = request.json
        image_url = data.get('image_url')
        prompt = data.get('prompt', 'What do you see in this image?')

        return jsonify({'response': call_vision(image_url, prompt)})
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# GENERATE IMAGE - DALL-E
# ============================================================================

@app.route('/api/generate-image', methods=['POST'])
def generate_image():
    try:
        data = request.json
        prompt = data.get('prompt')
        size = data.get('size', '1024x1024')

        response = openai_client.images.generate(
            model=IMAGE_MODEL,
            prompt=prompt,
            n=1,
            size=size
        )

        return jsonify({'url': response.data[0].url})
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# BROWSER PROXY - Bypass CORS for iframe
# ============================================================================

@app.route('/api/proxy', methods=['POST'])
def browser_proxy():
    """Fetch URL server-side to bypass CORS restrictions"""
    try:
        import requests
        from bs4 import BeautifulSoup

        data = request.json
        url = data.get('url')

        if not url:
            return jsonify({'error': 'URL required'}), 400

        # Add https if missing
        if not url.startswith('http'):
            url = 'https://' + url

        # Fetch with user agent to avoid blocks
        headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36'
        }

        response = requests.get(url, headers=headers, timeout=10)

        if response.status_code != 200:
            return jsonify({'error': f'Failed to fetch URL: {response.status_code}'}), 400

        # Parse HTML and fix relative URLs
        soup = BeautifulSoup(response.text, 'html.parser')

        # Fix relative links
        for tag in soup.find_all(['a', 'link'], href=True):
            href = tag['href']
            if href.startswith('/'):
                tag['href'] = f"{url.rstrip('/')}{href}"
            elif not href.startswith('http'):
                tag['href'] = f"{url.rstrip('/')}/{href}"

        # Fix relative images
        for tag in soup.find_all('img', src=True):
            src = tag['src']
            if src.startswith('/'):
                tag['src'] = f"{url.rstrip('/')}{src}"
            elif not src.startswith('http'):
                tag['src'] = f"{url.rstrip('/')}/{src}"

        # Fix relative scripts
        for tag in soup.find_all('script', src=True):
            src = tag['src']
            if src.startswith('/'):
                tag['src'] = f"{url.rstrip('/')}{src}"
            elif not src.startswith('http'):
                tag['src'] = f"{url.rstrip('/')}/{src}"

        return jsonify({
            'html': str(soup),
            'url': url,
            'title': soup.title.string if soup.title else url
        })
    except requests.exceptions.Timeout:
        return jsonify({'error': 'Request timeout'}), 408
    except requests.exceptions.RequestException as e:
        return jsonify({'error': f'Request failed: {str(e)}'}), 500
    except Exception as e:
        return jsonify({'error': str(e)}), 500

# ============================================================================
# HEALTH CHECK
# ============================================================================

@app.route('/health', methods=['GET'])
def health():
    return jsonify({
        'status': 'healthy',
        'service': 'TIA Flask Bridge (APIs Only)',
        'endpoints': ['/api/chat', '/api/transcribe', '/api/tts/standard', '/api/tts/premium', '/api/vision', '/api/generate-image', '/api/proxy']
    })

@app.route('/', methods=['GET'])
def index():
    return jsonify({
        'service': 'TIA Flask Bridge',
        'version': '2.0',
        'note': 'Auth handled by KIP canister on ICP'
    })

if __name__ == '__main__':
    app.run(host='0.0.0.0', port=int(os.getenv('PORT', 5000)))
