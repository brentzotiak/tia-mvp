import React, { useState, useRef, useEffect } from 'react';
import { FaVolumeUp, FaVolumeMute } from 'react-icons/fa';
import axios from 'axios';
import { VOICE_ENABLED } from '../../config/features';

const TiaVoiceOutput = ({ enabled, onToggle, latestMessage }) => {
  const [isSpeaking, setIsSpeaking] = useState(false);
  const audioRef = useRef(null);

  // Auto-speak when new message arrives and voice is enabled
  useEffect(() => {
    if (!VOICE_ENABLED) return;
    if (enabled && latestMessage && latestMessage.role === 'assistant') {
      speakMessage(latestMessage.content);
    }
  }, [latestMessage, enabled]);

  const speakMessage = async (text) => {
    if (!text || isSpeaking) return;

    setIsSpeaking(true);

    try {
      // Use Edge TTS (free)
      const response = await axios.post(
        `${import.meta.env.VITE_BRIDGE_URL}/api/tts/standard`,
        {
          text: text,
          voice: 'en-US-AriaNeural', // Female voice (Tia)
        },
        {
          responseType: 'blob',
        }
      );

      // Create audio URL from blob
      const audioBlob = new Blob([response.data], { type: 'audio/mpeg' });
      const audioUrl = URL.createObjectURL(audioBlob);

      // Play audio
      if (audioRef.current) {
        audioRef.current.src = audioUrl;
        audioRef.current.play();

        audioRef.current.onended = () => {
          setIsSpeaking(false);
          URL.revokeObjectURL(audioUrl);
        };
      }
    } catch (error) {
      console.error('TTS error:', error);
      setIsSpeaking(false);
    }
  };

  const stopSpeaking = () => {
    if (audioRef.current) {
      audioRef.current.pause();
      audioRef.current.currentTime = 0;
      setIsSpeaking(false);
    }
  };

  // Voice is off until the speech bridge is back: no toggle to turn something
  // on that cannot work.
  if (!VOICE_ENABLED) return null;

  return (
    <div className="tia-voice-output flex items-center gap-2">
      {/* Toggle Switch */}
      <div className="flex items-center gap-2">
        <label className="text-xs text-gray-600">Tia Voice:</label>
        <button
          onClick={() => {
            stopSpeaking();
            onToggle(!enabled);
          }}
          className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors ${
            enabled ? 'bg-purple-600' : 'bg-gray-300'
          }`}
          title={enabled ? 'Disable Tia voice' : 'Enable Tia voice'}
        >
          <span
            className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
              enabled ? 'translate-x-6' : 'translate-x-1'
            }`}
          />
        </button>

        {enabled && (
          <span className="text-xs text-gray-500">
            {isSpeaking ? (
              <span className="flex items-center gap-1 text-purple-600">
                <FaVolumeUp className="animate-pulse" />
                Speaking...
              </span>
            ) : (
              <span className="flex items-center gap-1">
                <FaVolumeUp />
                Ready
              </span>
            )}
          </span>
        )}

        {!enabled && (
          <span className="text-xs text-gray-400 flex items-center gap-1">
            <FaVolumeMute />
            Muted
          </span>
        )}
      </div>

      {/* Hidden audio element */}
      <audio ref={audioRef} className="hidden" />
    </div>
  );
};

export default TiaVoiceOutput;
