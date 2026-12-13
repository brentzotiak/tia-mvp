import React, { useState, useRef, useEffect } from 'react';
import { FaMicrophone, FaStop } from 'react-icons/fa';
import axios from 'axios';
import { VOICE_ENABLED } from '../../config/features';

const VoiceInput = ({ onTranscription, disabled = false }) => {
  const [isRecording, setIsRecording] = useState(false);
  const [recordingTime, setRecordingTime] = useState(0);
  const [isProcessing, setIsProcessing] = useState(false);

  const mediaRecorderRef = useRef(null);
  const audioChunksRef = useRef([]);
  const timerRef = useRef(null);
  const streamRef = useRef(null);

  const MAX_RECORDING_TIME = 20; // 20 seconds max

  // Voice is switched off while the speech bridge is retired — no button, no
  // permission prompt, no alert in the middle of a conversation.
  if (!VOICE_ENABLED) return null;

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (streamRef.current) {
        streamRef.current.getTracks().forEach(track => track.stop());
      }
      if (timerRef.current) {
        clearInterval(timerRef.current);
      }
    };
  }, []);

  const startRecording = async () => {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      streamRef.current = stream;

      const mediaRecorder = new MediaRecorder(stream);
      mediaRecorderRef.current = mediaRecorder;
      audioChunksRef.current = [];

      mediaRecorder.ondataavailable = (event) => {
        if (event.data.size > 0) {
          audioChunksRef.current.push(event.data);
        }
      };

      mediaRecorder.onstop = async () => {
        const audioBlob = new Blob(audioChunksRef.current, { type: 'audio/webm' });
        await transcribeAudio(audioBlob);

        // Stop all tracks
        if (streamRef.current) {
          streamRef.current.getTracks().forEach(track => track.stop());
          streamRef.current = null;
        }
      };

      mediaRecorder.start();
      setIsRecording(true);
      setRecordingTime(0);

      // Start timer
      timerRef.current = setInterval(() => {
        setRecordingTime(prev => {
          const newTime = prev + 1;
          // Auto-stop at max time
          if (newTime >= MAX_RECORDING_TIME) {
            stopRecording();
          }
          return newTime;
        });
      }, 1000);
    } catch (error) {
      // A blocked or missing microphone is a normal thing to happen on a laptop
      // with no mic; say it quietly instead of interrupting the conversation.
      console.warn('Voice input unavailable:', error);
      setIsProcessing(false);
    }
  };

  const stopRecording = () => {
    if (mediaRecorderRef.current && mediaRecorderRef.current.state !== 'inactive') {
      mediaRecorderRef.current.stop();
    }

    if (timerRef.current) {
      clearInterval(timerRef.current);
      timerRef.current = null;
    }

    setIsRecording(false);
  };

  const transcribeAudio = async (audioBlob) => {
    setIsProcessing(true);

    try {
      const formData = new FormData();
      formData.append('audio', audioBlob, 'recording.webm');

      const response = await axios.post(
        `${import.meta.env.VITE_BRIDGE_URL}/api/transcribe`,
        formData,
        {
          headers: {
            'Content-Type': 'multipart/form-data',
          },
        }
      );

      const transcription = response.data.text;

      // Call parent callback with transcribed text
      if (onTranscription) {
        onTranscription(transcription);
      }
    } catch (error) {
      console.warn('Transcription unavailable:', error);
    } finally {
      setIsProcessing(false);
    }
  };

  return (
    <div className="voice-input">
      {!isRecording ? (
        <button
          onClick={startRecording}
          disabled={disabled || isProcessing}
          className="p-2 rounded-lg bg-purple-100 hover:bg-purple-200 text-purple-600 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          title="Voice input (20 sec max)"
        >
          {isProcessing ? (
            <div className="animate-spin">⏳</div>
          ) : (
            <FaMicrophone className="text-lg" />
          )}
        </button>
      ) : (
        <button
          onClick={stopRecording}
          className="p-2 rounded-lg bg-red-100 hover:bg-red-200 text-red-600 transition-colors animate-pulse"
          title="Stop recording"
        >
          <div className="flex items-center gap-2">
            <FaStop className="text-lg" />
            <span className="text-sm font-mono">
              {recordingTime}s / {MAX_RECORDING_TIME}s
            </span>
          </div>
        </button>
      )}
    </div>
  );
};

export default VoiceInput;
