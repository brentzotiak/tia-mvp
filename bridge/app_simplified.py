"""
TIA MVP - Flask Bridge (Simplified)
ONLY handles external API calls (Claude, Whisper, TTS, DALL-E, etc.)
ALL user auth and storage handled by KIP canister on ICP
"""

from flask import Flask, request, jsonify, Response
from flask_cors import CORS
import os
import anthropic
import openai
import requests
from datetime import datetime
from urllib.parse import urlparse
from bs4 import BeautifulSoup

app = Flask(__name__)
CORS(app)

# API Keys
ANTHROPIC_API_KEY = os.getenv('ANTHROPIC_API_KEY')
OPENAI_API_KEY = os.getenv('OPENAI_API_KEY')

# Validate required API keys
if not ANTHROPIC_API_KEY:
    raise ValueError("ANTHROPIC_API_KEY environment variable is required")
if not OPENAI_API_KEY:
    raise ValueError("OPENAI_API_KEY environment variable is required")

# Initialize clients
anthropic_client = anthropic.Anthropic(api_key=ANTHROPIC_API_KEY)
openai.api_key = OPENAI_API_KEY

# ============================================================================
# CHAT ENDPOINT (Claude API)
# ============================================================================

@app.route('/chat', methods=['POST'])
def chat():
    """
    Chat with Claude API
    Frontend should pass Gospel + user context from KIP canister
    """
    try:
        data = request.json
        user_message = data.get('message')
        system_prompt = data.get('system_prompt', '')  # Gospel from KIP
        conversation_history = data.get('history', [])

        if not user_message:
            return jsonify({'error': 'Missing message'}), 400

        # Build message array
        messages = conversation_history + [{"role": "user", "content": user_message}]

        # Call Claude API
        message = anthropic_client.messages.create(
            model="claude-sonnet-4-20250514",
            max_tokens=2048,
            system=[{
                "type": "text",
                "text": system_prompt,
                "cache_control": {"type": "ephemeral"}
            }] if system_prompt else [],
            messages=messages
        )

        response_text = message.content[0].text

        return jsonify({
            'response': response_text,
            'tokens_used': message.usage.input_tokens + message.usage.output_tokens
        })

    except Exception as e:
        print(f"Chat error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# EMBEDDINGS (OpenAI)
# ============================================================================

@app.route('/embeddings', methods=['POST'])
def generate_embeddings():
    """Generate OpenAI embeddings for text"""
    try:
        data = request.json
        text = data.get('text')

        if not text:
            return jsonify({'error': 'Missing text'}), 400

        response = openai.Embedding.create(
            model="text-embedding-3-small",
            input=text
        )

        return jsonify({
            'embedding': response['data'][0]['embedding']
        })

    except Exception as e:
        print(f"Embeddings error: {e}")
        return jsonify({'error': str(e)}), 500

# ============================================================================
# BROWSER PROXY (CORS bypass)
# ============================================================================

@app.route('/api/browse', methods=['GET'])
def browse_proxy():
    """Proxy endpoint to load any webpage - bypasses CORS"""
    url = request.args.get('url')
    if not url:
        return jsonify({"error": "No URL provided"}), 400

    if not url.startswith('http'):
        url = 'https://' + url

    try:
        headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36'
        }
        response = requests.get(url, headers=headers, timeout=10)

        content_type = response.headers.get('Content-Type', 'text/html')
        base_url = f"{urlparse(url).scheme}://{urlparse(url).netloc}"
        html = response.text

        if '<head>' in html:
            html = html.replace('<head>', f'<head><base href="{base_url}">')

        return Response(html, content_type=content_type)

    except Exception as e:
        print(f"Browse proxy error: {e}")
        return jsonify({"error": str(e)}), 500

@app.route('/api/browse/extract', methods=['POST'])
def extract_page_content():
    """Extract text content from URL"""
    data = request.json
    url = data.get('url')

    if not url:
        return jsonify({"error": "No URL provided"}), 400

    try:
        headers = {
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36'
        }
        response = requests.get(url, headers=headers, timeout=10)

        soup = BeautifulSoup(response.text, 'html.parser')

        for script in soup(["script", "style"]):
            script.decompose()

        text = soup.get_text(separator='\n', strip=True)
        title = soup.title.string if soup.title else url

        return jsonify({
            "title": title,
            "text": text[:10000],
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
        'service': 'TIA Flask Bridge (External APIs Only)',
        'apis': {
            'claude': 'configured' if ANTHROPIC_API_KEY else 'missing',
            'openai': 'configured' if OPENAI_API_KEY else 'missing'
        }
    })

@app.route('/', methods=['GET'])
def index():
    """Root endpoint"""
    return jsonify({
        'service': 'TIA Flask Bridge',
        'version': '2.0.0',
        'description': 'External API proxy for TIA (Auth via KIP canister on ICP)',
        'endpoints': [
            '/chat - Claude API',
            '/embeddings - OpenAI embeddings',
            '/api/browse - Web proxy',
            '/api/browse/extract - Extract page text',
            '/health - Health check'
        ]
    })

# ============================================================================
# RUN SERVER
# ============================================================================

if __name__ == '__main__':
    port = int(os.getenv('PORT', 5000))
    app.run(host='0.0.0.0', port=port, debug=True)
