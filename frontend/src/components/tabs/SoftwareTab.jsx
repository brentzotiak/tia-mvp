import React, { useState, useEffect, useRef } from 'react';
import { FaPlay, FaPause, FaStop, FaMicrophone, FaDownload, FaSave, FaTrash, FaBars, FaUpload, FaGripVertical } from 'react-icons/fa';
import { useConversation } from '../../contexts/ConversationContext';
import axios from 'axios';
import { VOICE_ENABLED } from '../../config/features';

// Available Web Audio effects and synths
const AVAILABLE_EFFECTS = [
  // Effects
  { id: 'reverb', name: 'Reverb', icon: '🌊', color: 'blue', type: 'effect' },
  { id: 'delay', name: 'Delay', icon: '⏱️', color: 'green', type: 'effect' },
  { id: 'distortion', name: 'Distortion', icon: '⚡', color: 'red', type: 'effect' },
  { id: 'eq', name: 'EQ', icon: '🎚️', color: 'purple', type: 'effect' },
  { id: 'compressor', name: 'Compressor', icon: '🔨', color: 'yellow', type: 'effect' },
  { id: 'filter', name: 'Filter', icon: '🔊', color: 'pink', type: 'effect' },

  // Synthesizers
  { id: 'osc-synth', name: 'Oscillator Synth', icon: '🎹', color: 'cyan', type: 'synth' },
  { id: 'fm-synth', name: 'FM Synth', icon: '🎛️', color: 'orange', type: 'synth' },
  { id: 'modular', name: 'Modular Synth', icon: '🔌', color: 'lime', type: 'synth' },
  { id: 'bass-synth', name: 'Bass Synth', icon: '🔊', color: 'indigo', type: 'synth' },
];

const SoftwareTab = () => {
  const {
    currentConversation,
    setCurrentConversation,
    messagesEndRef: sharedMessagesEndRef,
    saveCurrentConversation
  } = useConversation();

  const [audioContext, setAudioContext] = useState(null);
  const [effectChain, setEffectChain] = useState([]);
  const [isRecording, setIsRecording] = useState(false);
  const [isPlaying, setIsPlaying] = useState(false);
  const [inputSource, setInputSource] = useState('mic');
  const [presets, setPresets] = useState([]);
  const [selectedPreset, setSelectedPreset] = useState(null);
  const [draggedIndex, setDraggedIndex] = useState(null);
  const [audioBuffer, setAudioBuffer] = useState(null);
  const [recordedChunks, setRecordedChunks] = useState([]);

  const sourceNodeRef = useRef(null);
  const analyserRef = useRef(null);
  const canvasRef = useRef(null);
  const animationRef = useRef(null);
  const mediaRecorderRef = useRef(null);
  const fileInputRef = useRef(null);

  // Initialize Web Audio Context
  useEffect(() => {
    const ctx = new (window.AudioContext || window.webkitAudioContext)();
    setAudioContext(ctx);

    // Load presets
    const saved = localStorage.getItem('tia_vst_presets');
    if (saved) {
      try {
        setPresets(JSON.parse(saved));
      } catch (e) {
        console.error('Failed to load presets:', e);
      }
    }

    return () => {
      if (ctx) ctx.close();
      if (animationRef.current) cancelAnimationFrame(animationRef.current);
    };
  }, []);

  // Visualizer
  useEffect(() => {
    if (!analyserRef.current || !canvasRef.current || !isRecording) return;

    const canvas = canvasRef.current;
    const canvasCtx = canvas.getContext('2d');
    const analyser = analyserRef.current;
    const dataArray = new Uint8Array(analyser.frequencyBinCount);

    const draw = () => {
      animationRef.current = requestAnimationFrame(draw);
      analyser.getByteFrequencyData(dataArray);

      canvasCtx.fillStyle = 'rgb(20, 20, 30)';
      canvasCtx.fillRect(0, 0, canvas.width, canvas.height);

      const barWidth = (canvas.width / dataArray.length) * 2.5;
      let x = 0;

      for (let i = 0; i < dataArray.length; i++) {
        const barHeight = (dataArray[i] / 255) * canvas.height;
        const gradient = canvasCtx.createLinearGradient(0, canvas.height - barHeight, 0, canvas.height);
        gradient.addColorStop(0, '#a855f7');
        gradient.addColorStop(1, '#ec4899');
        canvasCtx.fillStyle = gradient;
        canvasCtx.fillRect(x, canvas.height - barHeight, barWidth, barHeight);
        x += barWidth + 1;
      }
    };
    draw();
  }, [isRecording]);

  // Add effect
  const addEffect = (effectType) => {
    const effect = AVAILABLE_EFFECTS.find(e => e.id === effectType);
    if (!effect) return;

    setEffectChain([...effectChain, {
      ...effect,
      instanceId: Date.now().toString(),
      params: getDefaultParams(effectType),
      enabled: true,
    }]);
  };

  // Get default params
  const getDefaultParams = (id) => {
    switch (id) {
      // Effects
      case 'reverb': return { mix: 50, time: 2, decay: 2 };
      case 'delay': return { mix: 50, time: 0.5, feedback: 30 };
      case 'distortion': return { amount: 50, level: 50 };
      case 'eq': return { low: 0, mid: 0, high: 0 };
      case 'compressor': return { threshold: -24, ratio: 12, attack: 3, release: 250 };
      case 'filter': return { frequency: 1000, resonance: 1 };

      // Synthesizers
      case 'osc-synth': return { waveform: 'sawtooth', frequency: 440, detune: 0, volume: 50 };
      case 'fm-synth': return { carrier: 440, modulator: 220, modIndex: 10, volume: 50 };
      case 'modular': return { vco1: 440, vco2: 880, vcf: 1000, vca: 50, lfo: 2 };
      case 'bass-synth': return { frequency: 110, filter: 500, resonance: 8, volume: 70 };

      default: return {};
    }
  };

  // Remove effect
  const removeEffect = (id) => setEffectChain(effectChain.filter(e => e.instanceId !== id));

  // Update param
  const updateParam = (id, param, value) => {
    setEffectChain(effectChain.map(e =>
      e.instanceId === id ? { ...e, params: { ...e.params, [param]: value } } : e
    ));
  };

  // Toggle effect
  const toggleEffect = (id) => {
    setEffectChain(effectChain.map(e =>
      e.instanceId === id ? { ...e, enabled: !e.enabled } : e
    ));
  };

  // Start audio
  const startAudio = async () => {
    if (!VOICE_ENABLED) {
      alert('Microphone input is off for now — the speech service is being replaced.');
      return;
    }
    if (!audioContext) return;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const source = audioContext.createMediaStreamSource(stream);
      const analyser = audioContext.createAnalyser();
      analyser.fftSize = 256;

      source.connect(analyser);
      analyser.connect(audioContext.destination);

      sourceNodeRef.current = source;
      analyserRef.current = analyser;
      setIsRecording(true);
    } catch (error) {
      alert('Microphone access denied');
    }
  };

  // Stop audio
  const stopAudio = () => {
    if (sourceNodeRef.current) sourceNodeRef.current.disconnect();
    setIsRecording(false);
  };

  // Save preset
  const savePreset = () => {
    const name = prompt('Preset name:');
    if (!name) return;
    const newPresets = [...presets, { id: Date.now().toString(), name, chain: effectChain }];
    setPresets(newPresets);
    localStorage.setItem('tia_vst_presets', JSON.stringify(newPresets));
  };

  // Load preset
  const loadPreset = (preset) => {
    setEffectChain(preset.chain);
    setSelectedPreset(preset.id);
  };

  // Delete preset
  const deletePreset = (id) => {
    if (!confirm('Delete?')) return;
    const newPresets = presets.filter(p => p.id !== id);
    setPresets(newPresets);
    localStorage.setItem('tia_vst_presets', JSON.stringify(newPresets));
  };

  // File upload
  const handleFileUpload = async (e) => {
    const file = e.target.files?.[0];
    if (!file || !audioContext) return;

    try {
      const arrayBuffer = await file.arrayBuffer();
      const buffer = await audioContext.decodeAudioData(arrayBuffer);
      setAudioBuffer(buffer);
      setInputSource('file');
      alert(`Loaded: ${file.name} (${buffer.duration.toFixed(1)}s)`);
    } catch (error) {
      alert('Failed to load audio file');
    }
  };

  // Play uploaded file
  const playFile = () => {
    if (!audioBuffer || !audioContext) return;

    const source = audioContext.createBufferSource();
    source.buffer = audioBuffer;

    const analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;

    source.connect(analyser);
    analyser.connect(audioContext.destination);

    sourceNodeRef.current = source;
    analyserRef.current = analyser;

    source.start();
    source.onended = () => {
      setIsPlaying(false);
      stopAudio();
    };

    setIsPlaying(true);
  };

  // Export audio
  const exportAudio = () => {
    if (recordedChunks.length === 0) {
      alert('No audio recorded to export');
      return;
    }

    const blob = new Blob(recordedChunks, { type: 'audio/webm' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `tia-vst-${Date.now()}.webm`;
    a.click();
    URL.revokeObjectURL(url);
  };

  // Drag and drop for reordering
  const handleDragStart = (index) => {
    setDraggedIndex(index);
  };

  const handleDragOver = (e, index) => {
    e.preventDefault();
    if (draggedIndex === null || draggedIndex === index) return;

    const newChain = [...effectChain];
    const [draggedItem] = newChain.splice(draggedIndex, 1);
    newChain.splice(index, 0, draggedItem);

    setEffectChain(newChain);
    setDraggedIndex(index);
  };

  const handleDragEnd = () => {
    setDraggedIndex(null);
  };

  // Tia chat integration (shared conversation)
  const [chatInput, setChatInput] = useState('');
  const [isLoadingChat, setIsLoadingChat] = useState(false);

  const sendVSTChat = async () => {
    if (!chatInput.trim() || isLoadingChat) return;

    const userMessage = chatInput.trim();
    const contextMessage = `[VST Rack] Effect Chain: ${effectChain.map(e => e.name).join(' → ')} | ${userMessage}`;

    setChatInput('');

    // Add user message to shared conversation
    const newMessages = [...currentConversation.messages, { role: 'user', content: contextMessage }];
    setCurrentConversation(prev => ({ ...prev, messages: newMessages, updatedAt: Date.now() }));
    setIsLoadingChat(true);

    try {
      // Quick command parsing before sending to Tia
      const command = userMessage.toLowerCase();

      // Handle VST commands locally for instant response
      if (command.includes('add') && !command.includes('how')) {
        for (const effect of AVAILABLE_EFFECTS) {
          if (command.includes(effect.name.toLowerCase())) {
            addEffect(effect.id);

            const percentMatch = command.match(/(\d+)%/);
            if (percentMatch) {
              setTimeout(() => {
                const newEffect = effectChain[effectChain.length - 1];
                if (newEffect && newEffect.params.mix !== undefined) {
                  updateParam(newEffect.instanceId, 'mix', parseInt(percentMatch[1]));
                }
              }, 100);
            }

            const response = `*adjusts VST rack* ✨\n\nAdded ${effect.name} to your effect chain!${percentMatch ? ` Mix set to ${percentMatch[1]}%.` : ''}\n\nYour chain now: ${[...effectChain.map(e => e.name), effect.name].join(' → ')}\n\nSounds great! 🎚️`;

            const updatedMessages = [...newMessages, { role: 'assistant', content: response }];
            setCurrentConversation(prev => ({ ...prev, messages: updatedMessages, updatedAt: Date.now() }));
            saveCurrentConversation();
            setIsLoadingChat(false);
            return;
          }
        }
      }

      // Send to Tia for other queries
      const { getGospelFromICP } = await import('../../services/kipCanister');
      let gospel = '';
      try {
        const gospelResult = await getGospelFromICP();
        gospel = gospelResult.success ? gospelResult.gospel : '';
      } catch (err) {
        console.warn('Failed to fetch Gospel:', err);
      }

      const response = await axios.post(`${import.meta.env.VITE_BRIDGE_URL}/api/chat`, {
        principal: 'vst-user',
        message: contextMessage,
        history: currentConversation.messages.map(m => ({ role: m.role, content: m.content })),
        system_prompt: gospel || "You are Tia, helping with VST rack audio processing. Be concise and helpful."
      });

      const updatedMessages = [...newMessages, { role: 'assistant', content: response.data.response }];
      setCurrentConversation(prev => ({
        ...prev,
        messages: updatedMessages,
        updatedAt: Date.now(),
        title: currentConversation.messages.length === 0 ? userMessage.substring(0, 50) : currentConversation.title
      }));

      saveCurrentConversation();

    } catch (error) {
      console.error('VST chat error:', error);
      const errorMessages = [...newMessages, { role: 'assistant', content: 'Sorry, I encountered an error. Please try again.' }];
      setCurrentConversation(prev => ({ ...prev, messages: errorMessages }));
    } finally {
      setIsLoadingChat(false);
    }
  };

  return (
    <div className="h-full flex flex-col bg-gradient-to-br from-gray-900 to-gray-800 text-white">
      {/* Header */}
      <div className="bg-gray-800 border-b border-gray-700 p-4">
        <h2 className="text-2xl font-bold text-transparent bg-clip-text bg-gradient-to-r from-purple-400 to-pink-400">
          🎛️ VST Rack - Audio Processing Center
        </h2>
        <p className="text-gray-400 text-sm mt-1">Voice control: "Add reverb 40%", "Apply distortion"</p>
      </div>

      <div className="flex-1 flex overflow-hidden">
        {/* Left: Effects & Presets */}
        <div className="w-64 bg-gray-800 border-r border-gray-700 p-4 overflow-y-auto">
          <h3 className="font-bold mb-3 text-purple-400">Effects</h3>
          <div className="space-y-2 mb-6">
            {AVAILABLE_EFFECTS.map(fx => (
              <button
                key={fx.id}
                onClick={() => addEffect(fx.id)}
                className="w-full flex items-center gap-2 p-3 rounded-lg bg-gray-700 hover:bg-gray-600"
              >
                <span className="text-2xl">{fx.icon}</span>
                <span>{fx.name}</span>
              </button>
            ))}
          </div>

          <h3 className="font-bold mb-3 text-pink-400 flex items-center justify-between">
            Presets
            <button onClick={savePreset} disabled={!effectChain.length} className="text-xs bg-pink-600 px-2 py-1 rounded">
              <FaSave />
            </button>
          </h3>
          <div className="space-y-2">
            {presets.map(p => (
              <div key={p.id} className={`p-2 rounded bg-gray-700 flex justify-between ${selectedPreset === p.id ? 'ring-2 ring-pink-500' : ''}`}>
                <span onClick={() => loadPreset(p)} className="flex-1 cursor-pointer text-sm">{p.name}</span>
                <button onClick={() => deletePreset(p.id)} className="text-red-400"><FaTrash size={12} /></button>
              </div>
            ))}
          </div>
        </div>

        {/* Center: Rack */}
        <div className="flex-1 flex flex-col">
          <div className="flex-1 p-4 overflow-y-auto">
            <h3 className="font-bold mb-4">Effect Chain ({effectChain.length})</h3>
            {!effectChain.length ? (
              <div className="h-64 flex items-center justify-center text-gray-500">
                <div className="text-center">
                  <FaBars className="text-5xl mb-4 mx-auto" />
                  <p>No effects loaded</p>
                </div>
              </div>
            ) : (
              <div className="space-y-4">
                {effectChain.map((fx, i) => (
                  <div
                    key={fx.instanceId}
                    draggable
                    onDragStart={() => handleDragStart(i)}
                    onDragOver={(e) => handleDragOver(e, i)}
                    onDragEnd={handleDragEnd}
                    className={`bg-gray-800 rounded-lg border-2 p-4 cursor-move ${
                      fx.enabled ? 'border-purple-500/50' : 'border-gray-600'
                    } ${draggedIndex === i ? 'opacity-50' : ''}`}
                  >
                    <div className="flex justify-between mb-3">
                      <div className="flex gap-3">
                        <FaGripVertical className="text-gray-500 mt-1" />
                        <span className="text-2xl">{fx.icon}</span>
                        <div>
                          <h4 className="font-bold">{fx.name}</h4>
                          <p className="text-xs text-gray-400">Position {i + 1}</p>
                        </div>
                      </div>
                      <div className="flex gap-2">
                        <button onClick={() => toggleEffect(fx.instanceId)} className={`px-3 py-1 rounded text-sm ${fx.enabled ? 'bg-green-600' : 'bg-gray-600'}`}>
                          {fx.enabled ? 'ON' : 'OFF'}
                        </button>
                        <button onClick={() => removeEffect(fx.instanceId)} className="px-3 py-1 rounded bg-red-600 text-sm">Remove</button>
                      </div>
                    </div>
                    <div className="grid grid-cols-2 gap-4">
                      {Object.entries(fx.params).map(([param, val]) => (
                        <div key={param}>
                          <label className="text-xs text-gray-400 uppercase">{param}: {val}</label>
                          <input
                            type="range"
                            min="0"
                            max={param.includes('freq') ? 20000 : param === 'time' ? 5 : 100}
                            step={param.includes('freq') ? 10 : 1}
                            value={val}
                            onChange={(e) => updateParam(fx.instanceId, param, parseFloat(e.target.value))}
                            disabled={!fx.enabled}
                            className="w-full"
                          />
                        </div>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Visualizer */}
          <div className="bg-gray-900 p-4 border-t border-gray-700">
            <canvas ref={canvasRef} width={800} height={100} className="w-full h-24 rounded" />
          </div>

          {/* Transport */}
          <div className="bg-gray-800 border-t border-gray-700 p-4 flex justify-between">
            <div className="flex gap-3">
              <button onClick={inputSource === 'file' && audioBuffer ? playFile : startAudio} disabled={isRecording || isPlaying} className="flex items-center gap-2 bg-purple-600 hover:bg-purple-700 disabled:bg-gray-600 px-6 py-3 rounded-lg">
                {isRecording || isPlaying ? <FaPause /> : <FaPlay />}
                {isRecording ? 'Recording' : isPlaying ? 'Playing' : 'Start'}
              </button>
              <button onClick={stopAudio} disabled={!isRecording && !isPlaying} className="flex items-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-gray-600 px-6 py-3 rounded-lg">
                <FaStop /> Stop
              </button>
            </div>
            <div className="flex gap-3">
              <select value={inputSource} onChange={(e) => setInputSource(e.target.value)} className="bg-gray-700 px-4 py-2 rounded-lg">
                <option value="mic">🎤 Microphone</option>
                <option value="file">📁 Audio File</option>
              </select>
              {inputSource === 'file' && (
                <>
                  <input
                    ref={fileInputRef}
                    type="file"
                    accept="audio/*"
                    onChange={handleFileUpload}
                    className="hidden"
                  />
                  <button onClick={() => fileInputRef.current?.click()} className="flex items-center gap-2 bg-gray-700 px-4 py-2 rounded-lg">
                    <FaUpload /> Upload
                  </button>
                </>
              )}
              <button onClick={exportAudio} disabled={recordedChunks.length === 0} className="flex items-center gap-2 bg-gray-700 px-4 py-2 rounded-lg disabled:opacity-50">
                <FaDownload /> Export
              </button>
            </div>
          </div>

          {/* Chat Panel - Shared Conversation */}
          <div className="h-64 border-t border-gray-700 flex flex-col bg-gray-800">
            <div className="flex-1 overflow-y-auto p-4 space-y-2">
              {currentConversation.messages.length === 0 ? (
                <p className="text-gray-500 text-center py-8">Ask Tia to control the VST Rack... (Shared conversation)</p>
              ) : (
                <>
                  {currentConversation.messages.map((msg, i) => (
                    <div key={i} className={`flex ${msg.role === 'user' ? 'justify-end' : 'justify-start'}`}>
                      <div className={`max-w-3xl px-4 py-2 rounded-lg ${msg.role === 'user' ? 'bg-purple-600 text-white' : 'bg-gray-700 text-white'}`}>
                        <p className="whitespace-pre-wrap">{msg.content}</p>
                      </div>
                    </div>
                  ))}

                  {isLoadingChat && (
                    <div className="flex justify-start">
                      <div className="bg-gray-700 rounded-lg px-4 py-2">
                        <div className="flex gap-2">
                          <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce"></div>
                          <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.1s' }}></div>
                          <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.2s' }}></div>
                        </div>
                      </div>
                    </div>
                  )}
                </>
              )}
              <div ref={sharedMessagesEndRef} />
            </div>
            <div className="border-t border-gray-700 p-3 flex gap-2">
              <input
                type="text"
                value={chatInput}
                onChange={(e) => setChatInput(e.target.value)}
                onKeyPress={(e) => e.key === 'Enter' && !isLoadingChat && sendVSTChat()}
                placeholder='Try: "add reverb 40%", "what effects do I have?"'
                className="flex-1 px-4 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-purple-500"
                disabled={isLoadingChat}
              />
              <button
                onClick={sendVSTChat}
                disabled={!chatInput.trim() || isLoadingChat}
                className="bg-purple-600 hover:bg-purple-700 text-white px-4 py-2 rounded-lg disabled:opacity-50 disabled:cursor-not-allowed"
              >
                Send
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default SoftwareTab;
