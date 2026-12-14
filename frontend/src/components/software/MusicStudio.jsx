import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  FaPlay, FaStop, FaSave, FaTrash, FaUpload, FaDownload, FaSpinner,
  FaUndo, FaCogs, FaBolt, FaPaperPlane, FaSlidersH, FaRandom, FaLayerGroup,
} from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import {
  EFFECT_DEFS, EFFECT_BY_ID, TEMPLATES, SYNTHS, defaultParams,
  buildChain, renderOffline, encodeWav, makeTestBuffer, playSynth,
} from '../../lib/audioRack';
import {
  GENRE_LIST, STEPS, TRACK_ORDER, TRACK_META,
  applyPatch, createTransport, emptySong, generateSong, levels, masterBus, renderSong,
} from '../../lib/beatLab';
import { VOICE_ENABLED, VOICE_OFF_NOTE } from '../../config/features';
import {
  sendToTia, takeUiCommand, vstLoad, vstSave, beatPending, beatCommand, openWorkstation,
} from '../../services/tia';

/**
 * Music Studio — Software Center #1.
 *
 * Two halves, one document. The **song** is a 16-step loop: four-plus tracks of
 * synthesised voices, a genre kit, and every step and knob yours to change. The
 * **chain** is the effects rack the loop plays through. Both are saved per
 * principal, so a reload, a second machine and Tia changing the beat by message
 * all read the same document.
 *
 * Tia's side: a sentence ("make a saturated filthy bassline over drum and bass
 * beats") is parsed by the canister into `beat:v1;…`, parked there, and applied
 * here — this tab is where the sound is. `pullPending` picks it up on mount and
 * every few seconds, so a message sent from the main chat lands in the open
 * studio without a reload.
 */

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, Number(v)));
const slug = (effect) => `${effect}-${Math.random().toString(36).slice(2, 7)}`;

const localKey = (identity) =>
  `tia:music:${identity ? identity.getPrincipal().toText() : 'demo'}`;
const seenKey = (identity) => `${localKey(identity)}:beat`;

function readLocal(key) {
  try {
    return JSON.parse(window.localStorage.getItem(key) || 'null');
  } catch (e) {
    return null;
  }
}

function writeLocal(key, value) {
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch (e) {
    /* a full or blocked store is not worth failing a beat over */
  }
}

function normalizeNode(node) {
  const def = EFFECT_BY_ID[node.effect];
  if (!def) return null;
  const params = { ...defaultParams(node.effect) };
  Object.entries(node.params || {}).forEach(([k, v]) => {
    if (def.params[k] && Number.isFinite(Number(v))) {
      params[k] = clamp(v, def.params[k].min, def.params[k].max);
    }
  });
  return { effect: node.effect, enabled: node.enabled !== false, params };
}

/** A saved song from the canister is JSON; the UI only needs it to be complete. */
function normalizeSong(song) {
  if (!song || typeof song !== 'object' || !song.tracks) return emptySong();
  const tracks = {};
  TRACK_ORDER.forEach((id) => {
    const t = song.tracks[id] || {};
    tracks[id] = {
      steps: Array.from({ length: STEPS }, (_, i) => (Number(t.steps?.[i]) ? 1 : 0)),
      ...(TRACK_META[id].pitch
        ? { notes: Array.from({ length: STEPS }, (_, i) => clamp(Number(t.notes?.[i]) || 0, -24, 24)) }
        : {}),
      volume: clamp(Number(t.volume ?? 70), 0, 100),
      tune: clamp(Number(t.tune ?? 50), 0, 100),
      decay: clamp(Number(t.decay ?? 30), 0, 100),
      tone: clamp(Number(t.tone ?? 55), 0, 100),
      drive: clamp(Number(t.drive ?? 15), 0, 100),
    };
  });
  return {
    genre: song.genre || 'empty',
    label: song.label || '',
    tempo: clamp(Number(song.tempo) || 120, 40, 220),
    swing: clamp(Number(song.swing) || 0, 0, 45),
    root: clamp(Number(song.root) || 33, 24, 60),
    seed: Number(song.seed) || 1,
    focus: song.focus || '',
    tracks,
  };
}

const MusicStudio = () => {
  const { identity } = useAuth();
  const { currentConversation, setCurrentConversation, saveCurrentConversation } = useConversation();

  const [chain, setChain] = useState([]);
  const [presets, setPresets] = useState([]);
  const [song, setSong] = useState(emptySong);
  const [status, setStatus] = useState('Loading your studio…');
  const [saveNote, setSaveNote] = useState('');
  const [playing, setPlaying] = useState(false);
  const [playhead, setPlayhead] = useState(-1);
  const [exporting, setExporting] = useState(false);
  const [exportNote, setExportNote] = useState('');
  const [fileBuffer, setFileBuffer] = useState(null);
  const [fileName, setFileName] = useState('');
  const [openTrack, setOpenTrack] = useState(null);
  const [presetName, setPresetName] = useState('');
  const [dialogue, setDialogue] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [busyChat, setBusyChat] = useState(false);
  const [level, setLevel] = useState(0);

  const ctxRef = useRef(null);
  const graphRef = useRef(null);
  const sourceRef = useRef(null);
  const transportRef = useRef(null);
  const analyserRef = useRef(null);
  const canvasRef = useRef(null);
  const rafRef = useRef(null);
  const fileInputRef = useRef(null);
  const saveTimer = useRef(null);
  const dirtyRef = useRef(false);
  const docRef = useRef({ chain: [], presets: [], song: emptySong() });
  const lastPatchRef = useRef(0);

  useEffect(() => {
    docRef.current = { chain, presets, song };
  }, [chain, presets, song]);

  const ensureCtx = useCallback(() => {
    if (!ctxRef.current) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      ctxRef.current = new Ctx();
    }
    if (ctxRef.current.state === 'suspended') ctxRef.current.resume();
    return ctxRef.current;
  }, []);

  // ---------------------------------------------------------------- saving

  const persist = useCallback(
    (partial = {}) => {
      const next = { ...docRef.current, ...partial };
      docRef.current = next;
      writeLocal(localKey(identity), next);
      dirtyRef.current = true;
      if (saveTimer.current) clearTimeout(saveTimer.current);
      saveTimer.current = setTimeout(async () => {
        try {
          const saved = await vstSave(identity, next);
          const parsed = JSON.parse(saved);
          dirtyRef.current = false;
          if (parsed.presets) setPresets(parsed.presets);
          setSaveNote(
            `Saved to your account at ${new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}.`
          );
        } catch (e) {
          setSaveNote(
            /sign in/i.test(e.message)
              ? 'Kept in this browser — sign in and the studio follows you.'
              : `This tab has your changes, but the save failed: ${e.message}`
          );
        }
      }, 700);
    },
    [identity]
  );

  // ---------------------------------------------------------------- loading

  useEffect(() => {
    let live = true;
    (async () => {
      const cached = readLocal(localKey(identity));
      let server = {};
      try {
        server = JSON.parse((await vstLoad(identity)) || '{}');
      } catch (e) {
        /* offline: the local copy is still yours */
      }
      if (!live) return;
      const serverSong = server.song && server.song.genre && server.song.genre !== 'empty' ? server.song : null;
      const loadedSong = normalizeSong(serverSong || cached?.song || server.song || emptySong());
      const loadedChain = (server.chain?.length ? server.chain : cached?.chain || []).map(normalizeNode).filter(Boolean);
      setChain(loadedChain);
      setSong(loadedSong);
      setPresets(server.presets || cached?.presets || []);
      const seen = Number(window.localStorage.getItem(seenKey(identity)) || 0);
      lastPatchRef.current = seen;
      setStatus(
        loadedSong.genre && loadedSong.genre !== 'empty'
          ? `${loadedSong.label || loadedSong.genre} loaded — ${loadedSong.tempo} BPM. Hit play, or tell Tia what to change.`
          : 'Pick a genre to get a beat, or draw your own on the grid.'
      );
    })();
    // Tell the canister this is the surface that is open, so "slower" and
    // "more hats" in any chat come here instead of being small talk.
    openWorkstation(identity, 'vst_rack').catch(() => {});
    return () => {
      live = false;
    };
  }, [identity]);

  // ---------------------------------------------------------------- Tia's patches

  /** Apply the patch a sentence parked in the canister, once. */
  const pullPending = useCallback(async () => {
    try {
      const raw = await beatPending(identity);
      if (!raw) return null;
      const entry = JSON.parse(raw);
      if (!entry?.command || !entry.at) return null;
      if (entry.at <= lastPatchRef.current) return null;
      lastPatchRef.current = entry.at;
      window.localStorage.setItem(seenKey(identity), String(entry.at));
      const applied = applyPatch(
        { song: docRef.current.song, chain: docRef.current.chain },
        entry.command
      );
      setSong(applied.song);
      setChain(applied.chain);
      persist({ song: applied.song, chain: applied.chain });
      setStatus(`Tia changed it — ${applied.said}`);
      return applied;
    } catch (e) {
      return null;
    }
  }, [identity, persist]);

  // A patch sent from the main chat lands here within a few seconds.
  useEffect(() => {
    const timer = setInterval(pullPending, 3000);
    const first = setTimeout(pullPending, 400);
    return () => {
      clearInterval(timer);
      clearTimeout(first);
    };
  }, [pullPending]);

  // ---------------------------------------------------------------- transport

  const stopAudio = useCallback(() => {
    if (transportRef.current) {
      transportRef.current.stop();
      transportRef.current = null;
    }
    if (sourceRef.current) {
      try {
        sourceRef.current.stop();
      } catch (e) {
        /* already stopped */
      }
      sourceRef.current = null;
    }
    if (graphRef.current) {
      graphRef.current.dispose();
      graphRef.current = null;
    }
    if (rafRef.current) cancelAnimationFrame(rafRef.current);
    rafRef.current = null;
    setPlaying(false);
    setPlayhead(-1);
    setLevel(0);
  }, []);

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    const analyser = analyserRef.current;
    if (!canvas || !analyser) return;
    const g = canvas.getContext('2d');
    const data = new Uint8Array(analyser.frequencyBinCount);
    const tick = () => {
      analyser.getByteFrequencyData(data);
      g.fillStyle = '#0b0b14';
      g.fillRect(0, 0, canvas.width, canvas.height);
      const bar = (canvas.width / data.length) * 2.4;
      let x = 0;
      for (let i = 0; i < data.length; i += 1) {
        const h = (data[i] / 255) * canvas.height;
        const grad = g.createLinearGradient(0, canvas.height - h, 0, canvas.height);
        grad.addColorStop(0, '#a855f7');
        grad.addColorStop(1, '#ec4899');
        g.fillStyle = grad;
        g.fillRect(x, canvas.height - h, bar, h);
        x += bar + 1;
      }
      let peak = 0;
      for (let i = 0; i < data.length; i += 1) peak = Math.max(peak, data[i]);
      setLevel(Math.round((peak / 255) * 100));
      rafRef.current = requestAnimationFrame(tick);
    };
    tick();
  }, []);

  const hasHits = useMemo(
    () => TRACK_ORDER.some((id) => song.tracks[id]?.steps.some(Boolean)),
    [song]
  );

  /** Start: the loop → the rack → the speakers. */
  const startLoop = async () => {
    if (!hasHits) {
      setStatus('The grid is empty — pick a genre above, or click some steps in.');
      return;
    }
    stopAudio();
    const ctx = ensureCtx();
    try {
      const graph = buildChain(ctx, chain);
      const bus = masterBus(ctx);
      graph.output.connect(bus.input);
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 512;
      bus.output.connect(analyser);
      analyser.connect(ctx.destination);
      analyserRef.current = analyser;
      graphRef.current = graph;
      draw();

      const transport = createTransport(ctx, graph.input, { onStep: setPlayhead });
      transport.start(docRef.current.song);
      transportRef.current = transport;
      setPlaying(true);
      setStatus(
        chain.filter((n) => n.enabled).length
          ? `Looping ${song.tempo} BPM through ${chain.filter((n) => n.enabled).length} effect${
              chain.filter((n) => n.enabled).length === 1 ? '' : 's'
            }.`
          : `Looping ${song.tempo} BPM dry — add an effect to shape it.`
      );
    } catch (e) {
      setStatus(`The audio graph would not start: ${e.message}`);
      stopAudio();
    }
  };

  // Tempo, swing and every knob take effect while it plays.
  useEffect(() => {
    if (transportRef.current) transportRef.current.setSong(song);
  }, [song]);

  useEffect(() => () => stopAudio(), [stopAudio]);

  /** A file or the test synth still plays through the rack, on its own button. */
  const playSource = async () => {
    stopAudio();
    const ctx = ensureCtx();
    try {
      const graph = buildChain(ctx, chain);
      const bus = masterBus(ctx);
      graph.output.connect(bus.input);
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 512;
      bus.output.connect(analyser);
      analyser.connect(ctx.destination);
      analyserRef.current = analyser;
      graphRef.current = graph;
      draw();
      if (!fileBuffer) {
        setStatus('Load an audio file first — or hit play on the loop.');
        stopAudio();
        return;
      }
      const node = ctx.createBufferSource();
      node.buffer = fileBuffer;
      node.connect(graph.input);
      node.onended = () => stopAudio();
      node.start();
      sourceRef.current = node;
      setPlaying(true);
      setStatus(`Playing ${fileName} through ${chain.filter((n) => n.enabled).length} effect(s).`);
    } catch (e) {
      setStatus(`Playback failed: ${e.message}`);
      stopAudio();
    }
  };

  const onFile = async (event) => {
    const file = event.target.files?.[0];
    if (!file) return;
    try {
      const ctx = ensureCtx();
      const buffer = await file.arrayBuffer();
      const decoded = await ctx.decodeAudioData(buffer);
      setFileBuffer(decoded);
      setFileName(file.name);
      setStatus(`Loaded ${file.name} — ${decoded.duration.toFixed(1)}s, ${decoded.sampleRate} Hz.`);
    } catch (e) {
      setStatus(`That file would not decode (${e.message}). WAV, MP3 or M4A all work in Chrome.`);
    }
  };

  // ---------------------------------------------------------------- export

  const download = (blob, name) => {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = name;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
  };

  const fileSafe = (label) => label.replace(/[^\w\s-]/g, ' ').replace(/\s+/g, ' ').trim();

  /** Export: eight bars of the loop, rendered offline through the same chain. */
  const exportWav = async () => {
    setExporting(true);
    setExportNote('');
    try {
      if (hasHits) {
        const rendered = await renderSong(song, chain, { bars: 8 });
        const proof = levels(rendered);
        const blob = encodeWav(rendered);
        const name = `${fileSafe(song.label || 'Loop')} ${song.tempo} BPM.wav`;
        download(blob, name);
        setExportNote(
          `${name} — ${rendered.duration.toFixed(1)}s, ${(blob.size / 1024).toFixed(0)} KB, peak ${proof.peak.toFixed(2)}, rms ${proof.rms.toFixed(3)}.`
        );
        setStatus(`Exported 8 bars of ${song.label || 'your loop'} — ${rendered.duration.toFixed(1)}s of 16-bit WAV.`);
      } else {
        const ctx = ensureCtx();
        const buffer = fileBuffer || makeTestBuffer(ctx, 3);
        const rendered = await renderOffline(chain, buffer);
        const blob = encodeWav(rendered);
        download(blob, `Music Studio ${Date.now()}.wav`);
        setExportNote(`${fileBuffer ? fileName : 'Test tone'} through the rack — ${rendered.duration.toFixed(1)}s.`);
        setStatus('Exported the source through the rack — the grid was empty.');
      }
    } catch (e) {
      setStatus(`Export failed: ${e.message}`);
    } finally {
      setExporting(false);
    }
  };

  /** Stems: one dry file per track, so a loop can be finished somewhere else. */
  const exportStems = async () => {
    if (!hasHits) {
      setStatus('Nothing to stem yet — the grid is empty.');
      return;
    }
    setExporting(true);
    setExportNote('');
    try {
      const tracks = TRACK_ORDER.filter((id) => song.tracks[id].steps.some(Boolean));
      let seconds = 0;
      let bytes = 0;
      for (const id of tracks) {
        const rendered = await renderSong(song, [], { bars: 8, tracks: [id], withChain: false });
        const blob = encodeWav(rendered);
        download(blob, `${fileSafe(song.label || 'Loop')} ${song.tempo} BPM — ${TRACK_META[id].name}.wav`);
        seconds += rendered.duration;
        bytes += blob.size;
        // Browsers space out multiple downloads; a short gap keeps all of them.
        await new Promise((r) => setTimeout(r, 350));
      }
      setExportNote(
        `${tracks.length} stems — ${tracks.map((t) => TRACK_META[t].name).join(', ')} (dry, no effects) · ${(bytes / 1024).toFixed(0)} KB total.`
      );
      setStatus(`Exported ${tracks.length} dry stems — ${seconds.toFixed(0)}s of audio in total.`);
    } catch (e) {
      setStatus(`Stem export failed: ${e.message}`);
    } finally {
      setExporting(false);
    }
  };

  // ---------------------------------------------------------------- rack editing

  const commitChain = useCallback(
    (next) => {
      setChain(next);
      persist({ chain: next });
    },
    [persist]
  );

  const addEffect = (id) => {
    commitChain([...chain, { effect: id, enabled: true, params: defaultParams(id), key: slug(id) }]);
  };
  const removeEffect = (index) => commitChain(chain.filter((_, i) => i !== index));
  const toggleEffect = (index) =>
    commitChain(chain.map((n, i) => (i === index ? { ...n, enabled: !n.enabled } : n)));
  const moveEffect = (index, delta) => {
    const target = index + delta;
    if (target < 0 || target >= chain.length) return;
    const next = [...chain];
    [next[index], next[target]] = [next[target], next[index]];
    commitChain(next);
  };
  const setParam = (index, name, value) => {
    const next = chain.map((n, i) =>
      i === index ? { ...n, params: { ...n.params, [name]: Number(value) } } : n
    );
    setChain(next);
    if (graphRef.current && chain[index].enabled !== false) {
      let builtIndex = 0;
      for (let i = 0; i < index; i += 1) if (chain[i].enabled !== false) builtIndex += 1;
      graphRef.current.setParam(builtIndex, name, Number(value));
    }
    persist({ chain: next });
  };

  const savePreset = () => {
    const name = presetName.trim();
    if (!name) return setStatus('Give the preset a name first.');
    if (!chain.length) return setStatus('There is nothing on the rack to save yet.');
    const entry = {
      name,
      chain: chain.map((n) => ({ effect: n.effect, enabled: n.enabled, params: n.params })),
    };
    const nextPresets = [...presets.filter((p) => p.name !== name), entry];
    setPresets(nextPresets);
    persist({ presets: nextPresets });
    setPresetName('');
    setStatus(`Saved “${name}”.`);
  };
  const loadPreset = (preset) => {
    const next = preset.chain.map((n) => ({ ...normalizeNode(n), key: slug(n.effect) }));
    commitChain(next);
    setStatus(`Recalled “${preset.name}”.`);
  };
  const deletePreset = (name) => {
    const nextPresets = presets.filter((p) => p.name !== name);
    setPresets(nextPresets);
    persist({ presets: nextPresets });
  };

  // ---------------------------------------------------------------- the song

  /** Every song change goes through here: state, audio, save. */
  const commitSong = useCallback(
    (next) => {
      setSong(next);
      persist({ song: next });
    },
    [persist]
  );

  const loadGenre = (id) => {
    const applied = applyPatch({ song, chain }, `beat:v1;genre=${id}`);
    setSong(applied.song);
    setChain(applied.chain);
    persist({ song: applied.song, chain: applied.chain });
    setStatus(`${applied.said}. Say "more" or just start changing it.`);
  };

  const variation = () => {
    if (!song.genre || song.genre === 'empty') return setStatus('Pick a genre first, then I can vary it.');
    const next = generateSong(song.genre, Math.floor(Math.random() * 1e9));
    commitSong({ ...next, focus: song.focus });
    setStatus(`Another ${next.label} — new seed, same kit.`);
  };

  const toggleStep = (trackId, step, event) => {
    const track = song.tracks[trackId];
    const next = { ...song, tracks: { ...song.tracks, [trackId]: { ...track } } };
    const target = next.tracks[trackId];
    if (target.steps[step]) {
      // Shift-click a pitched step to walk its note instead of turning it off.
      if (event?.shiftKey && target.notes) {
        const cycle = [0, -12, 7, 12, -5];
        const at = cycle.indexOf(target.notes[step]);
        target.notes[step] = cycle[(at + 1) % cycle.length];
      } else {
        target.steps[step] = 0;
      }
    } else {
      target.steps[step] = 1;
    }
    commitSong(next);
  };

  const setTrackParam = (trackId, param, value) => {
    const next = {
      ...song,
      tracks: {
        ...song.tracks,
        [trackId]: { ...song.tracks[trackId], [param]: clamp(Number(value), 0, 100) },
      },
    };
    setSong(next);
    persist({ song: next });
  };

  // ---------------------------------------------------------------- Tia, by message

  /**
   * The studio's own control surface: a beat sentence is applied here first, with
   * the same parser a chat message goes through, so it cannot be swallowed by
   * whatever else the chat has going on (a game in progress, mostly). Anything
   * that is not a beat instruction falls through to Tia's normal message path.
   */
  const sayToTia = async () => {
    const text = chatInput.trim();
    if (!text || busyChat) return;
    setChatInput('');
    setBusyChat(true);
    setDialogue(`You: ${text}`);
    try {
      const line = await beatCommand(identity, text);
      if (line) {
        const applied = await pullPending();
        setDialogue(`Tia: ${line}`);
        setStatus(applied ? `Tia changed it — ${applied.said}` : 'Tia answered; the beat is unchanged.');
        return;
      }
      const reply = await sendToTia(identity, text);
      let command = null;
      try {
        command = await takeUiCommand(identity);
      } catch (e) {
        /* no command is fine */
      }
      if ((command || '').startsWith('beat:')) {
        const applied = await pullPending();
        setDialogue(`Tia: ${reply}`);
        setStatus(applied ? `Tia changed it — ${applied.said}` : 'Tia answered; the beat is unchanged.');
      } else if ((command || '').startsWith('vst:')) {
        const raw = await vstLoad(identity);
        const parsed = JSON.parse(raw || '{}');
        setChain((parsed.chain || []).map(normalizeNode).filter(Boolean));
        setDialogue(`Tia: ${reply}\n\n[applied ${command.replaceAll(':', ' ')}]`);
        setStatus(`Tia changed the rack — ${parsed.chain?.length ?? 0} effect(s) now.`);
      } else {
        setDialogue(`Tia: ${reply}`);
        setStatus('Tia answered; the beat is unchanged.');
      }
    } catch (e) {
      setDialogue(`Tia: (could not reach her — ${e.message})`);
    } finally {
      setBusyChat(false);
    }
  };

  const sendToChat = () => {
    if (!dialogue) return;
    const line = { role: 'assistant', content: dialogue.replace(/^Tia: /, '') };
    setCurrentConversation((prev) => ({
      ...prev,
      messages: [...prev.messages, line],
      updatedAt: Date.now(),
    }));
    saveCurrentConversation();
  };

  const nudge = async (text) => {
    setBusyChat(true);
    setDialogue(`You: ${text}`);
    try {
      const line = await beatCommand(identity, text);
      if (line) {
        await pullPending();
        setDialogue(`Tia: ${line}`);
      } else {
        setDialogue(`Tia: I did not hear a beat instruction in that.`);
      }
    } catch (e) {
      setDialogue(`Tia: (could not reach her — ${e.message})`);
    } finally {
      setBusyChat(false);
    }
  };

  const stepsOn = useMemo(
    () => TRACK_ORDER.reduce((sum, id) => sum + song.tracks[id].steps.reduce((a, b) => a + b, 0), 0),
    [song]
  );

  return (
    <div className="h-full flex flex-col bg-slate-950 text-slate-100">
      <div className="flex-1 overflow-y-auto p-5">
        <header className="mb-5">
          <h2 className="text-2xl font-bold bg-gradient-to-r from-purple-400 to-pink-400 bg-clip-text text-transparent">
            Music Studio
          </h2>
          <p className="text-sm text-slate-400 mt-1">
            Pick a genre, hit play, then change anything — every step and knob is yours. Tell Tia what you want and
            she dials it in.
          </p>
        </header>

        {/* ---------------------------------------------------------- the song */}
        <section className="mb-5">
          <div className="flex items-center justify-between mb-2">
            <h3 className="text-xs uppercase tracking-wider text-slate-500">Genre</h3>
            <span className="text-xs text-slate-500">
              {song.label || 'no kit'} · {song.tempo} BPM · swing {song.swing}% · {stepsOn} steps
            </span>
          </div>
          <div className="grid grid-cols-2 lg:grid-cols-6 gap-2">
            {GENRE_LIST.map((g) => (
              <button
                key={g.id}
                onClick={() => loadGenre(g.id)}
                className={`text-left p-3 rounded-lg border transition ${
                  song.genre === g.id
                    ? 'bg-purple-900/40 border-purple-500'
                    : 'bg-slate-900 border-slate-800 hover:border-purple-500'
                }`}
              >
                <div className="text-lg">{g.icon}</div>
                <div className="font-medium text-sm">{g.label}</div>
                <div className="text-xs text-slate-500">{g.bpm} BPM</div>
              </button>
            ))}
          </div>

          <div className="mt-3 rounded-lg border border-slate-800 bg-slate-900 p-3">
            <div className="flex flex-wrap items-center gap-3">
              <button
                onClick={playing ? stopAudio : startLoop}
                className="flex items-center gap-2 bg-purple-600 hover:bg-purple-500 rounded px-4 py-2"
              >
                {playing ? <FaStop size={12} /> : <FaPlay size={12} />} {playing ? 'Stop' : 'Play'}
              </button>
              <label className="flex items-center gap-2 text-xs text-slate-400">
                BPM
                <input
                  type="number"
                  min={40}
                  max={220}
                  value={song.tempo}
                  onChange={(e) =>
                    commitSong({ ...song, tempo: clamp(Number(e.target.value) || 120, 40, 220) })
                  }
                  className="w-16 bg-slate-950 border border-slate-800 rounded px-2 py-1 text-slate-100"
                />
              </label>
              <input
                type="range"
                min={40}
                max={220}
                value={song.tempo}
                onChange={(e) => commitSong({ ...song, tempo: Number(e.target.value) })}
                className="w-32 accent-purple-500"
                aria-label="Tempo"
              />
              <label className="flex items-center gap-2 text-xs text-slate-400">
                Swing
                <input
                  type="range"
                  min={0}
                  max={45}
                  value={song.swing}
                  onChange={(e) => commitSong({ ...song, swing: Number(e.target.value) })}
                  className="w-24 accent-purple-500"
                />
                <span className="text-slate-300 w-8">{song.swing}%</span>
              </label>
              <button
                onClick={variation}
                className="flex items-center gap-2 text-sm bg-slate-800 hover:bg-slate-700 rounded px-3 py-1.5"
                title="Same kit, new seed"
              >
                <FaRandom size={11} /> Variation
              </button>
              <button
                onClick={() => {
                  commitSong(emptySong());
                  setStatus('Grid cleared — draw your own, or pick a genre.');
                }}
                className="flex items-center gap-2 text-sm bg-slate-800 hover:bg-slate-700 rounded px-3 py-1.5"
              >
                <FaTrash size={10} /> Clear
              </button>
            </div>

            {/* the grid */}
            <div className="mt-3 overflow-x-auto">
              <div className="min-w-[640px]">
                <div className="grid grid-cols-[110px_repeat(16,1fr)] gap-1 mb-1">
                  <div />
                  {Array.from({ length: STEPS }, (_, step) => (
                    <div
                      key={step}
                      className={`text-center text-[10px] ${
                        step % 4 === 0 ? 'text-slate-300' : 'text-slate-600'
                      }`}
                    >
                      {step + 1}
                    </div>
                  ))}
                </div>
                {TRACK_ORDER.map((id) => {
                  const track = song.tracks[id];
                  const meta = TRACK_META[id];
                  return (
                    <div key={id} className="mb-1">
                      <div className="grid grid-cols-[110px_repeat(16,1fr)] gap-1 items-center">
                        <button
                          onClick={() => setOpenTrack(openTrack === id ? null : id)}
                          className="flex items-center gap-1 text-xs text-left text-slate-300 hover:text-purple-300"
                          title="Show this track's controls"
                        >
                          <span>{meta.icon}</span>
                          <span className="flex-1">{meta.name}</span>
                          <FaSlidersH size={9} className="opacity-50" />
                        </button>
                        {track.steps.map((on, step) => (
                          <button
                            key={step}
                            onClick={(e) => toggleStep(id, step, e)}
                            className={`h-6 rounded-sm transition ${
                              on
                                ? 'bg-gradient-to-b from-purple-400 to-pink-500'
                                : step % 4 === 0
                                  ? 'bg-slate-800'
                                  : 'bg-slate-800/50'
                            } ${playhead === step ? 'ring-1 ring-white/70' : ''}`}
                            title={
                              meta.pitch && on
                                ? `step ${step + 1} · note ${track.notes[step] >= 0 ? '+' : ''}${track.notes[step]} (shift-click to change)`
                                : `step ${step + 1}`
                            }
                          >
                            {meta.pitch && on && (
                              <span className="text-[8px] leading-none text-slate-900 font-bold">
                                {track.notes[step] > 0 ? `+${track.notes[step]}` : track.notes[step]}
                              </span>
                            )}
                          </button>
                        ))}
                      </div>
                      {openTrack === id && (
                        <div className="grid grid-cols-2 lg:grid-cols-5 gap-3 mt-2 ml-1 mb-2 p-2 rounded bg-slate-950/60 border border-slate-800">
                          {[
                            ['volume', 'Level'],
                            ['tone', 'Tone'],
                            ['decay', 'Decay'],
                            ['tune', 'Tune'],
                            ['drive', 'Drive'],
                          ].map(([param, label]) => (
                            <label key={param} className="text-[11px] text-slate-400">
                              <span className="flex justify-between">
                                <span>{label}</span>
                                <span className="text-slate-300">{track[param]}</span>
                              </span>
                              <input
                                type="range"
                                min={0}
                                max={100}
                                value={track[param]}
                                onChange={(e) => setTrackParam(id, param, e.target.value)}
                                className="w-full accent-purple-500"
                              />
                            </label>
                          ))}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>
            <p className="text-[11px] text-slate-500 mt-2">
              Click a step to add or remove it. On bass and lead, shift-click walks the note (0, −12, +7, +12).
            </p>
          </div>

          <div className="mt-3 rounded-lg bg-slate-900 border border-slate-800 p-3">
            <canvas ref={canvasRef} width={800} height={70} className="w-full h-16 rounded" />
            <div className="flex items-center justify-between mt-2 text-xs text-slate-400">
              <span>Output level: {level}%</span>
              <span>{playing ? 'Live' : 'Idle'}</span>
            </div>
          </div>
        </section>

        {/* ---------------------------------------------------------- export */}
        <section className="mb-5 flex flex-wrap items-center gap-2">
          <button
            onClick={exportWav}
            disabled={exporting}
            className="flex items-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-2 text-sm disabled:opacity-50"
          >
            {exporting ? <FaSpinner className="animate-spin" size={12} /> : <FaDownload size={12} />} Export WAV
          </button>
          <button
            onClick={exportStems}
            disabled={exporting || !hasHits}
            className="flex items-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-2 text-sm disabled:opacity-40"
            title="One dry file per track"
          >
            <FaLayerGroup size={12} /> Export stems
          </button>
          <label className="flex items-center gap-2 text-xs text-slate-400">
            <input ref={fileInputRef} type="file" accept="audio/*" onChange={onFile} className="hidden" />
            <button onClick={() => fileInputRef.current?.click()} className="flex items-center gap-2 text-xs px-2 py-1 rounded bg-slate-900 border border-slate-800">
              <FaUpload size={10} /> {fileName || 'Load audio'}
            </button>
          </label>
          {fileBuffer && (
            <button onClick={playSource} className="text-xs px-2 py-1 rounded bg-slate-900 border border-slate-800">
              Play file through rack
            </button>
          )}
          <span className="text-[11px] text-slate-500">
            Export renders 8 bars of the loop offline, through the same rack. Stems are dry, one file per track.
          </span>
        </section>
        {exportNote && (
          <p className="text-[11px] text-green-400 -mt-3 mb-4 break-all">{exportNote}</p>
        )}

        {/* ---------------------------------------------------------- rack */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
          <section className="lg:col-span-2">
            <div className="flex items-center justify-between mb-2">
              <h3 className="text-xs uppercase tracking-wider text-slate-500">
                Chain ({chain.length}) — top plays first
              </h3>
              <button
                onClick={() => commitChain([])}
                disabled={!chain.length}
                className="text-xs text-slate-400 hover:text-red-400 disabled:opacity-30 flex items-center gap-1"
              >
                <FaTrash size={10} /> Clear
              </button>
            </div>

            {!chain.length && (
              <div className="rounded-lg border border-dashed border-slate-700 p-8 text-center text-slate-500">
                <FaCogs className="mx-auto text-3xl mb-2" />
                Nothing on the rack. Pick a genre (it brings its own chain), add an effect on the right, or load a
                chain template.
              </div>
            )}

            <div className="space-y-3">
              {chain.map((node, index) => {
                const def = EFFECT_BY_ID[node.effect];
                if (!def) return null;
                return (
                  <div
                    key={node.key || `${node.effect}-${index}`}
                    className={`rounded-lg border p-4 bg-slate-900 ${node.enabled ? 'border-purple-600/60' : 'border-slate-800 opacity-60'}`}
                  >
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-3">
                        <span className="text-2xl">{def.icon}</span>
                        <div>
                          <div className="font-semibold">{def.name}</div>
                          <div className="text-xs text-slate-500">Position {index + 1} · {def.blurb}</div>
                        </div>
                      </div>
                      <div className="flex items-center gap-1">
                        <button onClick={() => moveEffect(index, -1)} disabled={index === 0} className="px-2 py-1 text-xs rounded bg-slate-800 disabled:opacity-30" title="Move up">▲</button>
                        <button onClick={() => moveEffect(index, 1)} disabled={index === chain.length - 1} className="px-2 py-1 text-xs rounded bg-slate-800 disabled:opacity-30" title="Move down">▼</button>
                        <button
                          onClick={() => toggleEffect(index)}
                          className={`px-2 py-1 text-xs rounded ${node.enabled ? 'bg-green-700' : 'bg-slate-700'}`}
                        >
                          {node.enabled ? 'ON' : 'OFF'}
                        </button>
                        <button onClick={() => removeEffect(index)} className="px-2 py-1 text-xs rounded bg-red-800" title="Remove">
                          <FaTrash size={10} />
                        </button>
                      </div>
                    </div>
                    <div className="grid grid-cols-2 gap-3">
                      {Object.entries(def.params).map(([name, spec]) => (
                        <label key={name} className="text-xs text-slate-400">
                          <span className="flex justify-between">
                            <span>{spec.label}</span>
                            <span className="text-slate-300">{node.params[name]}{spec.unit}</span>
                          </span>
                          <input
                            type="range"
                            min={spec.min}
                            max={spec.max}
                            step={spec.step}
                            value={node.params[name]}
                            onChange={(e) => setParam(index, name, e.target.value)}
                            disabled={!node.enabled}
                            className="w-full accent-purple-500"
                          />
                        </label>
                      ))}
                    </div>
                  </div>
                );
              })}
            </div>
          </section>

          <aside className="space-y-5">
            <section>
              <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Effects</h3>
              <div className="grid grid-cols-2 gap-2">
                {EFFECT_DEFS.map((d) => (
                  <button
                    key={d.id}
                    onClick={() => addEffect(d.id)}
                    className="p-2 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500 text-left"
                  >
                    <span className="text-lg">{d.icon}</span>
                    <div className="text-sm">{d.name}</div>
                  </button>
                ))}
              </div>
            </section>

            <section>
              <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Chain templates</h3>
              <div className="grid grid-cols-2 gap-2">
                {TEMPLATES.map((t) => (
                  <button
                    key={t.id}
                    onClick={() => {
                      const next = t.chain.map((n) => ({ ...normalizeNode(n), key: slug(n.effect) }));
                      commitChain(next);
                      setStatus(`Loaded the “${t.name}” chain — ${t.blurb}.`);
                    }}
                    className="text-left p-2 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500"
                  >
                    <div className="text-lg">{t.icon}</div>
                    <div className="font-medium text-xs mt-1">{t.name}</div>
                    <div className="text-[10px] text-slate-500">{t.blurb}</div>
                  </button>
                ))}
              </div>
            </section>

            <section>
              <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Presets</h3>
              <div className="flex gap-2 mb-2">
                <input
                  value={presetName}
                  onChange={(e) => setPresetName(e.target.value)}
                  placeholder="Name this chain"
                  className="flex-1 bg-slate-900 border border-slate-800 rounded px-2 py-1 text-sm"
                />
                <button onClick={savePreset} disabled={!chain.length} className="px-3 py-1 rounded bg-pink-700 disabled:opacity-40" title="Save preset">
                  <FaSave />
                </button>
              </div>
              {!presets.length && <p className="text-xs text-slate-500">No presets yet.</p>}
              <ul className="space-y-1">
                {presets.map((p) => (
                  <li key={p.name} className="flex items-center justify-between bg-slate-900 border border-slate-800 rounded px-2 py-1">
                    <button onClick={() => loadPreset(p)} className="text-sm text-left flex-1 hover:text-purple-300">
                      {p.name} <span className="text-xs text-slate-500">({p.chain.length})</span>
                    </button>
                    <button onClick={() => deletePreset(p.name)} className="text-red-400 px-1" title="Delete preset">
                      <FaTrash size={10} />
                    </button>
                  </li>
                ))}
              </ul>
            </section>

            <section>
              <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Synths</h3>
              <div className="grid grid-cols-2 gap-1">
                {SYNTHS.map((s) => (
                  <button
                    key={s.id}
                    onClick={() => {
                      const ctx = ensureCtx();
                      const graph = buildChain(ctx, chain);
                      graph.output.connect(ctx.destination);
                      try {
                        playSynth(ctx, s.id, graph.input, {});
                        setTimeout(() => graph.dispose(), 2500);
                        setStatus(`Playing the ${s.name} through the rack.`);
                      } catch (e) {
                        graph.dispose();
                        setStatus(`The synth would not play: ${e.message}`);
                      }
                    }}
                    className="text-sm px-2 py-1 rounded bg-slate-900 border border-slate-800 hover:border-purple-500"
                  >
                    {s.icon} {s.name}
                  </button>
                ))}
              </div>
              {!VOICE_ENABLED && <p className="text-[11px] text-amber-400 mt-1">{VOICE_OFF_NOTE}</p>}
            </section>
          </aside>
        </div>

        {/* ---------------------------------------------------------- Tia panel */}
        <section className="mt-6 rounded-lg border border-slate-800 bg-slate-900 p-4">
          <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Ask Tia to change it</h3>
          <div className="flex flex-wrap gap-2 mb-2">
            {['more filthy', 'slower', 'more hats', 'harder kick', 'less reverb', 'make it a trap beat'].map((chip) => (
              <button
                key={chip}
                onClick={() => nudge(chip)}
                disabled={busyChat}
                className="text-xs px-2 py-1 rounded bg-slate-950 border border-slate-800 hover:border-purple-500 disabled:opacity-40"
              >
                {chip}
              </button>
            ))}
          </div>
          <div className="flex gap-2">
            <input
              value={chatInput}
              onChange={(e) => setChatInput(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && sayToTia()}
              placeholder='Try "make a saturated filthy bassline over drum and bass beats"'
              className="flex-1 bg-slate-950 border border-slate-800 rounded px-3 py-2 text-sm"
            />
            <button onClick={sayToTia} disabled={busyChat} className="px-3 rounded bg-purple-700 disabled:opacity-50">
              {busyChat ? <FaSpinner className="animate-spin" /> : <FaPaperPlane />}
            </button>
          </div>
          {dialogue && (
            <div className="mt-3 text-sm whitespace-pre-wrap text-slate-300">
              {dialogue}
              <button onClick={sendToChat} className="ml-2 text-xs text-purple-400 hover:underline">
                keep in chat
              </button>
            </div>
          )}
        </section>

        <p className="mt-4 text-xs text-slate-500 flex items-center gap-2">
          <FaBolt size={10} /> {status}
          {saveNote && <span className="text-slate-600">· {saveNote}</span>}
          {dirtyRef.current && <FaUndo size={10} />}
        </p>
      </div>
    </div>
  );
};

export default MusicStudio;
