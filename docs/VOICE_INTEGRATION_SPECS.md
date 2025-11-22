# VOICE INTEGRATION SPECIFICATIONS

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

Complete voice input/output system for TIA with standard (free) and premium (paid) tiers.

---

## VOICE INPUT (Speech-to-Text)

### Primary: OpenAI Whisper API

**Why Whisper:**
- Best-in-class accuracy
- Multilingual support
- Handles accents well
- Reasonable pricing (~$0.006/minute)

**Implementation:**
```javascript
// Frontend: Record audio
async function startVoiceRecording() {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
  const mediaRecorder = new MediaRecorder(stream);
  const audioChunks = [];

  mediaRecorder.addEventListener("dataavailable", event => {
    audioChunks.push(event.data);
  });

  mediaRecorder.addEventListener("stop", async () => {
    const audioBlob = new Blob(audioChunks, { type: 'audio/webm' });
    await transcribeAudio(audioBlob);
  });

  mediaRecorder.start();
  return mediaRecorder;
}

async function transcribeAudio(audioBlob) {
  // Convert to format Whisper accepts
  const formData = new FormData();
  formData.append('audio', audioBlob, 'recording.webm');
  formData.append('principal', userPrincipal);

  // Send to Digital Ocean bridge
  const response = await fetch('https://138.197.211.87:5000/transcribe', {
    method: 'POST',
    body: formData
  });

  const { text } = await response.json();

  // Use transcribed text as message
  await sendMessage(text);
}
```

**Backend (Digital Ocean Bridge):**
```python
# /transcribe endpoint
@app.post('/transcribe')
async def transcribe_audio(audio: UploadFile, principal: str):
    # Save temporary audio file
    temp_path = f"/tmp/{principal}_audio.webm"
    with open(temp_path, 'wb') as f:
        f.write(await audio.read())

    # Call Whisper API
    with open(temp_path, 'rb') as audio_file:
        transcript = openai.Audio.transcribe(
            model="whisper-1",
            file=audio_file,
            language="en"  # Auto-detect or user preference
        )

    # Clean up
    os.remove(temp_path)

    # Log token cost
    duration_seconds = get_audio_duration(temp_path)
    cost_usd = (duration_seconds / 60) * 0.006

    return {
        'text': transcript.text,
        'cost_usd': cost_usd,
        'duration_seconds': duration_seconds
    }
```

### Fallback: Browser Web Speech API

**Use Case:** Offline mode or if Whisper fails

**Implementation:**
```javascript
function useBrowserSpeechRecognition() {
  const SpeechRecognition = window.SpeechRecognition || window.webkitSpeechRecognition;

  if (!SpeechRecognition) {
    console.error("Browser doesn't support speech recognition");
    return null;
  }

  const recognition = new SpeechRecognition();
  recognition.continuous = false;
  recognition.lang = 'en-US';
  recognition.interimResults = false;

  recognition.onresult = (event) => {
    const transcript = event.results[0][0].transcript;
    sendMessage(transcript);
  };

  recognition.onerror = (event) => {
    console.error('Speech recognition error:', event.error);
    // Fall back to text input
  };

  return recognition;
}
```

---

## VOICE OUTPUT (Text-to-Speech)

### Standard Tier: Edge TTS (FREE)

**Why Edge TTS:**
- FREE (Microsoft service)
- Good quality
- No API key needed
- Sufficient for basic use

**Implementation:**
```python
# Backend: /tts/standard endpoint
import edge_tts
import asyncio

@app.post('/tts/standard')
async def generate_standard_voice(text: str, principal: str):
    # Generate speech
    communicate = edge_tts.Communicate(text, voice="en-US-JennyNeural")

    # Save to temporary file
    output_file = f"/tmp/{principal}_response.mp3"
    await communicate.save(output_file)

    # Upload to CloudFlare R2 (temporary storage, 24hr)
    audio_url = upload_to_r2(output_file, f"{principal}/{uuid.uuid4()}.mp3", expires=86400)

    # Clean up
    os.remove(output_file)

    return {
        'audio_url': audio_url,
        'cost_tokens': 0.01,  # Minimal cost since Edge TTS is free
        'voice_type': 'standard'
    }
```

**Frontend:**
```javascript
async function playVoiceResponse(audioUrl) {
  const audio = new Audio(audioUrl);
  audio.play();

  // Show audio player UI
  return (
    <div className="flex items-center gap-2 p-2 bg-gray-100 rounded">
      <button onClick={() => audio.play()}>▶️</button>
      <button onClick={() => audio.pause()}>⏸️</button>
      <input
        type="range"
        min="0"
        max="100"
        onChange={(e) => audio.volume = e.target.value / 100}
      />
    </div>
  );
}
```

### Premium Tier: ElevenLabs (PAID)

**Why ElevenLabs:**
- Extremely realistic, human-like voice
- Natural prosody and emotion
- Premium experience
- Differentiator

**Cost:** ~$0.30/1K characters

**Implementation:**
```python
# Backend: /tts/premium endpoint
import requests

ELEVENLABS_API_KEY = os.getenv('ELEVENLABS_API_KEY')
ELEVENLABS_VOICE_ID = "21m00Tcm4TlvDq8ikWAM"  # Rachel voice

@app.post('/tts/premium')
async def generate_premium_voice(text: str, principal: str):
    # Call ElevenLabs API
    url = f"https://api.elevenlabs.io/v1/text-to-speech/{ELEVENLABS_VOICE_ID}"

    headers = {
        "xi-api-key": ELEVENLABS_API_KEY,
        "Content-Type": "application/json"
    }

    data = {
        "text": text,
        "model_id": "eleven_monolingual_v1",
        "voice_settings": {
            "stability": 0.5,
            "similarity_boost": 0.5
        }
    }

    response = requests.post(url, json=data, headers=headers)

    # Save audio
    output_file = f"/tmp/{principal}_premium_response.mp3"
    with open(output_file, 'wb') as f:
        f.write(response.content)

    # Upload to CloudFlare R2
    audio_url = upload_to_r2(output_file, f"{principal}/{uuid.uuid4()}.mp3", expires=86400)

    # Calculate token cost
    char_count = len(text)
    cost_usd = (char_count / 1000) * 0.30
    tokens_used = cost_usd / TOKEN_USD_RATE  # Convert USD to TIA tokens

    # Clean up
    os.remove(output_file)

    return {
        'audio_url': audio_url,
        'cost_tokens': tokens_used,
        'voice_type': 'premium',
        'char_count': char_count
    }
```

**User Warning (Settings):**
```javascript
// In Capabilities settings
<div className="border-l-4 border-yellow-500 p-4 bg-yellow-50">
  <h4>🎤 Realistic Voice</h4>
  <p>Natural, human-like voice responses using ElevenLabs.</p>
  <p className="font-bold text-yellow-700">
    ⚠️ Higher token cost - same productivity, just sounds more human
  </p>
  <label>
    <input
      type="checkbox"
      checked={capabilities.realistic_voice}
      onChange={toggleRealisticVoice}
    />
    Enable Realistic Voice (~5x cost multiplier)
  </label>
</div>
```

---

## VIDEO MODE (Premium Feature)

### ElevenLabs Video

**What It Is:**
- Tia's face appears on screen
- Lip-sync to spoken response
- Highly engaging experience

**Cost:** Significantly higher (video generation + voice)

**Implementation:**
```python
# Backend: /generate-video endpoint
@app.post('/generate-video')
async def generate_video_response(text: str, principal: str):
    # Step 1: Generate voice with ElevenLabs
    voice_url = await generate_premium_voice(text, principal)

    # Step 2: Generate video with lip-sync
    # (ElevenLabs video API or D-ID or HeyGen)
    video_response = requests.post(
        "https://api.elevenlabs.io/v1/video/generate",
        headers={"xi-api-key": ELEVENLABS_API_KEY},
        json={
            "text": text,
            "voice_id": ELEVENLABS_VOICE_ID,
            "avatar_id": TIA_AVATAR_ID,
        }
    )

    video_url = video_response.json()['video_url']

    # Upload to CloudFlare R2 (temporary, 24hr)
    final_url = upload_to_r2_from_url(video_url, f"{principal}/{uuid.uuid4()}.mp4", expires=86400)

    # Calculate token cost (much higher)
    char_count = len(text)
    cost_tokens = char_count * 0.02  # Example: 20x text chat cost

    return {
        'video_url': final_url,
        'cost_tokens': cost_tokens,
        'type': 'video'
    }
```

**Frontend:**
```javascript
function VideoMessage({ videoUrl }) {
  return (
    <div className="relative w-full max-w-md">
      <video controls autoPlay className="w-full rounded-lg">
        <source src={videoUrl} type="video/mp4" />
      </video>
    </div>
  );
}
```

**Warning:**
```javascript
// In Capabilities settings
<div className="border-l-4 border-red-500 p-4 bg-red-50">
  <h4>📹 Video Mode</h4>
  <p>Tia responds with video messages - her face speaks to you.</p>
  <p className="font-bold text-red-700">
    ⚠️ MUCH HIGHER token cost - incredible experience, but expensive
  </p>
  <label>
    <input
      type="checkbox"
      checked={capabilities.video_mode}
      onChange={toggleVideoMode}
    />
    Enable Video Mode (~20x cost multiplier)
  </label>
</div>
```

---

## VOICE CONTROLS UI

### Voice Input Button

```javascript
function VoiceInputButton() {
  const [isRecording, setIsRecording] = useState(false);
  const [recorder, setRecorder] = useState(null);

  async function startRecording() {
    const mediaRecorder = await startVoiceRecording();
    setRecorder(mediaRecorder);
    setIsRecording(true);
  }

  function stopRecording() {
    if (recorder) {
      recorder.stop();
      setIsRecording(false);
    }
  }

  return (
    <button
      onClick={isRecording ? stopRecording : startRecording}
      className={`p-3 rounded-full ${isRecording ? 'bg-red-500 animate-pulse' : 'bg-blue-500'}`}
    >
      {isRecording ? '🔴 Recording...' : '🎤 Speak'}
    </button>
  );
}
```

### Voice Preference Toggle

```javascript
// In chat interface
function VoicePreferences() {
  const [voiceEnabled, setVoiceEnabled] = useState(false);
  const [voiceTier, setVoiceTier] = useState('standard');

  return (
    <div className="flex items-center gap-4">
      <label>
        <input
          type="checkbox"
          checked={voiceEnabled}
          onChange={(e) => setVoiceEnabled(e.target.checked)}
        />
        Enable voice responses
      </label>

      {voiceEnabled && (
        <select value={voiceTier} onChange={(e) => setVoiceTier(e.target.value)}>
          <option value="standard">Standard (Free)</option>
          <option value="premium">Premium (+cost)</option>
        </select>
      )}
    </div>
  );
}
```

---

## COST TRANSPARENCY

### Before Action

**Show estimated cost:**
```javascript
function VoiceResponseCostEstimate({ text, voiceTier, videoMode }) {
  const charCount = text.length;

  let cost = 0.01; // Base text cost

  if (voiceTier === 'premium') {
    cost += (charCount / 1000) * 0.30 / TOKEN_USD_RATE;
  }

  if (videoMode) {
    cost += charCount * 0.02;
  }

  return (
    <div className="text-sm text-gray-600">
      Estimated cost: {cost.toFixed(2)} tokens
    </div>
  );
}
```

---

## TEMPORARY STORAGE (CloudFlare R2)

### Audio/Video Files

**Lifecycle:**
- Generated audio/video uploaded to R2
- 24-hour expiration
- Auto-deleted after expiration
- Cost: ~$0.015 per GB

**Implementation:**
```python
import boto3
from datetime import datetime, timedelta

s3_client = boto3.client(
    's3',
    endpoint_url=CLOUDFLARE_R2_ENDPOINT,
    aws_access_key_id=CLOUDFLARE_ACCESS_KEY,
    aws_secret_access_key=CLOUDFLARE_SECRET_KEY
)

def upload_to_r2(file_path, key, expires=86400):
    # Upload file
    s3_client.upload_file(
        file_path,
        BUCKET_NAME,
        key,
        ExtraArgs={
            'Metadata': {
                'expires': str(datetime.now().timestamp() + expires)
            }
        }
    )

    # Generate presigned URL (public for 24hrs)
    url = s3_client.generate_presigned_url(
        'get_object',
        Params={'Bucket': BUCKET_NAME, 'Key': key},
        ExpiresIn=expires
    )

    return url
```

**Cleanup Cron:**
```python
# Run daily to delete expired files
def cleanup_expired_files():
    response = s3_client.list_objects_v2(Bucket=BUCKET_NAME)

    for obj in response.get('Contents', []):
        metadata = s3_client.head_object(Bucket=BUCKET_NAME, Key=obj['Key'])
        expires = float(metadata['Metadata'].get('expires', 0))

        if datetime.now().timestamp() > expires:
            s3_client.delete_object(Bucket=BUCKET_NAME, Key=obj['Key'])
            print(f"Deleted expired file: {obj['Key']}")
```

---

## BROWSER COMPATIBILITY

### Audio Recording

**Supported:**
- Chrome/Edge: ✅
- Firefox: ✅
- Safari: ✅ (with permissions)

**Fallback:**
- If `navigator.mediaDevices` unavailable, show text-only mode
- Graceful degradation

```javascript
if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
  return (
    <div className="p-4 bg-yellow-100 rounded">
      Voice input not available in this browser. Please use text instead.
    </div>
  );
}
```

---

## NEXT STEPS

1. Set up OpenAI API (Whisper access)
2. Test Edge TTS integration
3. Set up ElevenLabs account
4. Configure CloudFlare R2 bucket
5. Build voice UI components
6. Test browser audio recording
7. Implement cleanup cron job
8. Add cost warnings in settings

---

*Voice integration ready to ship!*
