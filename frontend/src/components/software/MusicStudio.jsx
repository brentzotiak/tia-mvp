import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  FaPlay, FaStop, FaSave, FaTrash, FaUpload, FaDownload, FaMicrophone, FaSpinner,
  FaUndo, FaPlus, FaCogs, FaBolt, FaPaperPlane,
} from 'react-icons/fa';
import { useAuth } from '../../contexts/AuthContext';
import { useConversation } from '../../contexts/ConversationContext';
import {
  EFFECT_DEFS, EFFECT_BY_ID, TEMPLATES, SYNTHS, defaultParams,
  buildChain, renderOffline, encodeWav, makeTestBuffer, playSynth,
} from '../../lib/audioRack';
import {
  GENRE_LIST, STEPS, TRACK_ORDER, TRACK_META, TRACK_VOICE_PARAMS,
  FREE_VST_EFFECTS, MAX_GENERATOR_EFFECTS, MAX_WIRING_CHAINS, MODULAR_WAVES, WIRING_INSTRUMENTS,
  addWiringEffect, applyPatch, applyTiaToSlot, assignInstrument, connectWiring, createTransport,
  emptySong, emptyWiring, generateSong, masterBus, moduleRequest, removeWiringEffect, renderSong,
  setModular, setSlotGain, setSlotParam, setTrackVoice, songWithModular, sourceById, toBeatCommand, visibleEffects,
} from '../../lib/beatLab';
import { VOICE_ENABLED, VOICE_OFF_NOTE } from '../../config/features';
import { sendToTia, takeUiCommand, beatPending, vstLoad, vstSave } from '../../services/tia';
import { VST_RELOAD_EVENT } from '../../lib/musicStudioBridge';
import { requestSoftwareOpen, surfaceFromOpenCommand } from '../../lib/softwareOpen';
import { currentSurfaceContext } from '../../lib/surfaceContext';
import { rackSavePayload } from '../../lib/rackPersist';

/**
 * Music Studio — Software Center #1.
 *
 * The chain is the thing the user owns, so the canister keeps it: every change is
 * saved (debounced) and read back on mount, which is what makes "add reverb 40%"
 * in the chat panel land in this exact rack. The audio is a real WebAudio graph
 * built by `audioRack.js`; Export renders the same graph offline to a WAV.
 */

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, Number(v)));

const emptyState = () => ({ chain: [], presets: [], updated_at: 0 });

const slug = (effect) => `${effect}-${Math.random().toString(36).slice(2, 7)}`;

function ModulePanel({ wiring, openModule, onBack, onGain, onModular, onEffect, onRemove, onClearInstrument }) {
  const slot = wiring[openModule.slot];
  const source = sourceById(slot?.instrument);
  if (!slot) return null;
  if (openModule.kind === 'fx') {
    const node = slot.fx[openModule.index];
    const def = node && EFFECT_BY_ID[node.effect];
    const plugin = FREE_VST_EFFECTS.find((p) => p.effect === node?.effect);
    if (!node || !def) {
      return (
        <button onClick={onBack} className="text-sm text-purple-300 mb-3">← Chain</button>
      );
    }
    return (
      <div className="rounded-lg border border-purple-500 bg-slate-900 p-3 mb-3">
        <div className="flex items-center justify-between mb-3">
          <button onClick={onBack} className="text-sm text-purple-300">← Chain</button>
          <button onClick={() => onRemove(openModule.slot, openModule.index)} className="text-xs text-red-400" aria-label={`Remove ${plugin?.name || def.name}`}>
            Remove
          </button>
        </div>
        <h4 className="text-lg font-medium mb-1">{plugin?.name || def.name}</h4>
        <p className="text-xs text-slate-500 mb-3">{plugin?.blurb || def.blurb}. The plugin binary is not in the repo, so these sliders drive the matching Web Audio effect.</p>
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
                onChange={(e) => onEffect(openModule.slot, openModule.index, name, e.target.value)}
                className="w-full accent-purple-500"
              />
            </label>
          ))}
        </div>
      </div>
    );
  }
  return (
    <div className="rounded-lg border border-purple-500 bg-slate-900 p-3 mb-3">
      <div className="flex items-center justify-between mb-3">
        <button onClick={onBack} className="text-sm text-purple-300">← Chain</button>
        {source && (
          <button onClick={() => onClearInstrument(openModule.slot)} className="text-xs text-red-400">
            Remove {source.name}
          </button>
        )}
      </div>
      <h4 className="text-lg font-medium mb-1">{source ? source.name : 'Empty chain'}</h4>
      <p className="text-xs text-slate-500 mb-3">{source ? source.blurb : 'Pick an instrument from the chain view.'}</p>
      <label className="text-xs text-slate-400 block mb-3">
        <span className="flex justify-between">
          <span>Channel</span>
          <span className="text-slate-300">{Math.round(slot.gain)}</span>
        </span>
        <input
          type="range"
          min={0}
          max={100}
          step={1}
          value={slot.gain}
          onChange={(e) => onGain(openModule.slot, e.target.value)}
          className="w-full accent-purple-500"
        />
      </label>
      {slot.instrument === 'modular' && (
        <div className="grid grid-cols-2 gap-3">
          <label className="text-xs text-slate-400 col-span-2">
            Wave
            <select
              value={slot.modular.wave}
              onChange={(e) => onModular(openModule.slot, 'wave', e.target.value)}
              className="mt-1 w-full bg-slate-950 border border-slate-800 rounded px-2 py-1 text-sm text-slate-100"
            >
              {MODULAR_WAVES.map((wave) => (
                <option key={wave} value={wave}>{wave}</option>
              ))}
            </select>
          </label>
          {[
            ['cutoff', 'Filter'],
            ['decay', 'Envelope'],
            ['drive', 'Drive'],
          ].map(([key, label]) => (
            <label key={key} className="text-xs text-slate-400">
              <span className="flex justify-between">
                <span>{label}</span>
                <span className="text-slate-300">{Math.round(slot.modular[key])}</span>
              </span>
              <input
                type="range"
                min={0}
                max={100}
                step={1}
                value={slot.modular[key]}
                onChange={(e) => onModular(openModule.slot, key, e.target.value)}
                className="w-full accent-purple-500"
              />
            </label>
          ))}
        </div>
      )}
    </div>
  );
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

const MusicStudio = () => {
  const { identity } = useAuth();
  const { currentConversation, setCurrentConversation, saveCurrentConversation } = useConversation();

  const [chain, setChain] = useState([]);
  const [presets, setPresets] = useState([]);
  const [status, setStatus] = useState('Loading your rack…');
  const [playing, setPlaying] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [fileBuffer, setFileBuffer] = useState(null);
  const [fileName, setFileName] = useState('');
  const [source, setSource] = useState('file'); // file | synth
  const [synth, setSynth] = useState('osc-synth');
  const [presetName, setPresetName] = useState('');
  const [dialogue, setDialogue] = useState('');
  const [chatInput, setChatInput] = useState('');
  const [busyChat, setBusyChat] = useState(false);
  const [level, setLevel] = useState(0);
  const [song, setSong] = useState(() => emptySong());
  const [selectedGen, setSelectedGen] = useState('kick');
  const [selectedSlot, setSelectedSlot] = useState(0);
  const [wiring, setWiring] = useState(() => emptyWiring());
  const [openModule, setOpenModule] = useState(null);
  const [beatPlaying, setBeatPlaying] = useState(false);
  const [playhead, setPlayhead] = useState(-1);
  const [beatLine, setBeatLine] = useState('');

  const transportRef = useRef(null);
  const liveRoutesRef = useRef(null);
  const songRef = useRef(song);
  songRef.current = song;

  const ctxRef = useRef(null);
  const graphRef = useRef(null);
  const sourceRef = useRef(null);
  const analyserRef = useRef(null);
  const canvasRef = useRef(null);
  const rafRef = useRef(null);
  const fileInputRef = useRef(null);
  const saveTimer = useRef(null);
  const dirtyRef = useRef(false);
  /** Last `beat_pending.at` applied in this tab — skips replaying a parked patch. */
  const lastBeatAtRef = useRef(0);

  const ensureCtx = useCallback(() => {
    if (!ctxRef.current) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      ctxRef.current = new Ctx();
    }
    if (ctxRef.current.state === 'suspended') ctxRef.current.resume();
    return ctxRef.current;
  }, []);

  // Persist a chain/preset/song change, debounced, so a slider drag is one save.
  // Always include the song so kits and step edits survive reload with the rack.
  const persist = useCallback(
    (nextChain, nextPresets, nextSong) => {
      dirtyRef.current = true;
      if (saveTimer.current) clearTimeout(saveTimer.current);
      saveTimer.current = setTimeout(async () => {
        try {
          const payload = rackSavePayload(nextChain, nextPresets, nextSong || songRef.current);
          const saved = await vstSave(identity, payload);
          const parsed = JSON.parse(saved);
          setStatus(`Saved to your account at ${new Date().toLocaleTimeString()}.`);
          dirtyRef.current = false;
          if (parsed.presets) setPresets(parsed.presets);
        } catch (e) {
          setStatus(
            /sign in/i.test(e.message)
              ? 'Working locally — sign in and this rack is kept between visits.'
              : `This tab has your changes, but the save failed: ${e.message}`
          );
        }
      }, 700);
    },
    [identity]
  );

  const commitChain = useCallback(
    (next) => {
      setChain(next);
      persist(next, presets, songRef.current);
    },
    [persist, presets]
  );

  const commitSong = useCallback(
    (nextSong) => {
      setSong(nextSong);
      if (transportRef.current?.running) transportRef.current.setSong(nextSong);
      persist(chain, presets, nextSong);
    },
    [persist, chain, presets]
  );

  const stampFx = (nodes) =>
    visibleEffects(nodes).map((n) => ({ ...n, params: { ...n.params }, key: slug(n.effect) }));

  const loadGenre = (id) => {
    const next = generateSong(id, Math.floor(Math.random() * 1e9));
    setOpenModule(null);
    commitSong(next);
    setStatus(`${next.label} — ${next.tempo} BPM. The chains stay as you left them.`);
  };

  const placeModule = (slotIndex, request) => {
    if (!request) return false;
    let placed = false;
    setWiring((prev) => {
      let next = prev;
      if (request.instrument) {
        next = assignInstrument(next, slotIndex, request.instrument);
        placed = true;
      }
      if (request.effect) {
        const before = next[slotIndex]?.fx?.length || 0;
        next = addWiringEffect(next, slotIndex, request.effect);
        placed = placed || (next[slotIndex]?.fx?.length || 0) > before;
      }
      return next.map((row, i) => (i === slotIndex ? { ...row, fx: stampFx(row.fx) } : row));
    });
    if (request.instrument === 'modular') {
      setSong((prev) => songWithModular(prev, (wiring[slotIndex] || {}).modular));
    }
    return placed;
  };

  const applyBeatLine = useCallback((text, { save = true } = {}) => {
    const raw = String(text || '').trim();
    const request = moduleRequest(raw);
    const cmd = raw.startsWith('beat:') ? raw : toBeatCommand(raw);
    if (!cmd && !request) {
      setStatus('Try “hook up the modular synth”, “add dirt”, “more filthy”, or a genre.');
      return null;
    }
    if (request) placeModule(selectedSlot, request);
    if (!cmd) {
      const name = request.instrument
        ? sourceById(request.instrument).name
        : FREE_VST_EFFECTS.find((plugin) => plugin.id === request.effect)?.name;
      setStatus(`Tia put ${name} on chain ${selectedSlot + 1}.`);
      setOpenModule(null);
      return null;
    }
    const slotNow = wiring[selectedSlot] || { fx: [] };
    const result = applyPatch({ song: songRef.current, chain: slotNow.fx || [] }, cmd);
    setSong(result.song);
    setWiring((prev) => prev.map((slot, i) => (
      i === selectedSlot ? { ...slot, fx: stampFx(applyTiaToSlot(slot.fx, result.chain)) } : slot
    )));
    // Genre kits bring their own chain — keep the bottom rack in sync so the tab matches the grid.
    if (result.song?.genre && result.song.genre !== 'empty' && Array.isArray(result.chain)) {
      const nextChain = result.chain.map(normalizeNode).filter(Boolean);
      setChain(nextChain);
      if (save) persist(nextChain, presets, result.song);
    } else if (save) {
      persist(chain, presets, result.song);
    }
    if (transportRef.current?.running) transportRef.current.setSong(result.song);
    setStatus(result.said);
    return result;
  }, [selectedSlot, wiring, persist, presets, chain]);

  /** Pull a parked kit from the canister and draw it on the sixteen-step grid. */
  const applyParkedBeat = useCallback(async () => {
    if (!identity) return null;
    try {
      const raw = await beatPending(identity);
      if (!raw) return null;
      const pending = typeof raw === 'string' ? JSON.parse(raw) : raw;
      const at = Number(pending?.at) || 0;
      const command = String(pending?.command || '').trim();
      if (!command.startsWith('beat:') || at <= lastBeatAtRef.current) return null;
      const result = applyBeatLine(command, { save: true });
      if (result) {
        lastBeatAtRef.current = at;
        setStatus(
          result.said ||
            `Applied parked kit${pending.genre ? ` (${pending.genre})` : ''} to the sixteen-step grid.`
        );
      }
      return result;
    } catch (e) {
      setStatus(`Could not apply the parked kit (${e.message}).`);
      return null;
    }
  }, [identity, applyBeatLine]);

  const applyParkedBeatRef = useRef(applyParkedBeat);
  applyParkedBeatRef.current = applyParkedBeat;

  /** Re-read the canister rack (Chat already applied vst: there). */
  const reloadRack = useCallback(async ({ announce = true } = {}) => {
    if (!identity) return null;
    try {
      const raw = await vstLoad(identity);
      const parsed = JSON.parse(raw || '{}');
      const nextChain = (parsed.chain || []).map(normalizeNode).filter(Boolean);
      setChain(nextChain);
      setPresets(parsed.presets || []);
      if (parsed.song?.tracks) {
        setSong(parsed.song);
        if (transportRef.current?.running) transportRef.current.setSong(parsed.song);
      }
      if (announce) {
        setStatus(
          nextChain.length
            ? `Tia changed the rack — ${nextChain.length} effect${nextChain.length === 1 ? '' : 's'} now.`
            : 'Tia cleared the rack.'
        );
      }
      return parsed;
    } catch (e) {
      if (announce) setStatus(`Could not re-read the rack (${e.message}).`);
      return null;
    }
  }, [identity]);

  const reloadRackRef = useRef(reloadRack);
  reloadRackRef.current = reloadRack;

  // Load the saved rack (and song) once per identity, then apply any parked beat patch.
  useEffect(() => {
    let live = true;
    (async () => {
      if (!identity) return;
      const parsed = await reloadRackRef.current({ announce: false });
      if (!live) return;
      if (parsed) {
        setStatus(
          (parsed.chain || []).length
            ? `Loaded your saved rack — ${parsed.chain.length} effect${parsed.chain.length === 1 ? '' : 's'}.`
            : 'Empty rack. Add an effect, or pick a template.'
        );
      } else {
        setStatus('Could not reach the rack store. Changes stay in this tab.');
      }
      if (live) await applyParkedBeatRef.current();
    })();
    return () => {
      live = false;
    };
  }, [identity]);

  // Chat (or another surface) asked the studio to re-read beat_pending.
  useEffect(() => {
    const onReload = () => {
      applyParkedBeatRef.current();
    };
    window.addEventListener('tia-beat-reload', onReload);
    return () => window.removeEventListener('tia-beat-reload', onReload);
  }, []);

  // Chat applied a vst: command on the canister — pull the rack into this tab.
  useEffect(() => {
    const onReload = () => {
      reloadRackRef.current({ announce: true });
    };
    window.addEventListener(VST_RELOAD_EVENT, onReload);
    return () => window.removeEventListener(VST_RELOAD_EVENT, onReload);
  }, []);

  const toggleStep = (id, step) => {
    const track = song.tracks[id];
    const steps = track.steps.map((on, i) => (i === step ? (on ? 0 : 1) : on));
    const next = { ...song, tracks: { ...song.tracks, [id]: { ...track, steps } } };
    commitSong(next);
  };

  /** Kit voice knobs — volume/tune/decay/tone/drive stay editable after a genre load. */
  const tuneTrackVoice = (trackId, param, value) => {
    const next = setTrackVoice(songRef.current, trackId, param, value);
    if (next === songRef.current) return;
    commitSong(next);
  };

  const chooseInstrument = (slotIndex, instrumentId) => {
    setSelectedSlot(slotIndex);
    setOpenModule(null);
    setWiring((prev) => assignInstrument(prev, slotIndex, instrumentId || null));
    if (instrumentId === 'modular') {
      const modular = wiring[slotIndex]?.modular;
      commitSong(songWithModular(songRef.current, modular));
    }
  };

  const addGeneratorEffect = (slotIndex, pluginId) => {
    const plugin = FREE_VST_EFFECTS.find((p) => p.id === pluginId);
    const slot = wiring[slotIndex];
    if (!slot?.instrument) {
      setStatus('Put an instrument on this chain first.');
      return;
    }
    if ((slot.fx || []).length >= MAX_GENERATOR_EFFECTS) {
      setStatus(`This chain already has ${MAX_GENERATOR_EFFECTS} effects. Remove one first.`);
      return;
    }
    setWiring((prev) => {
      const next = addWiringEffect(prev, slotIndex, pluginId);
      return next.map((row, i) => (i === slotIndex ? { ...row, fx: stampFx(row.fx) } : row));
    });
    if (plugin) setStatus(`${plugin.name} on chain ${slotIndex + 1}. Click it to open the plugin.`);
  };

  const removeGeneratorEffect = (slotIndex, index) => {
    setOpenModule(null);
    setWiring((prev) => removeWiringEffect(prev, slotIndex, index).map((row, i) => (
      i === slotIndex ? { ...row, fx: stampFx(row.fx) } : row
    )));
  };

  const tuneModular = (slotIndex, key, value) => {
    const nextWiring = setModular(wiring, slotIndex, key, value);
    setWiring(nextWiring);
    commitSong(songWithModular(songRef.current, nextWiring[slotIndex].modular));
  };

  const tuneEffect = (slotIndex, effectIndex, name, value) => {
    setWiring((prev) => setSlotParam(prev, slotIndex, effectIndex, name, value).map((row, i) => (
      i === slotIndex ? { ...row, fx: stampFx(row.fx) } : row
    )));
    liveRoutesRef.current?.graphs?.[slotIndex]?.setParam(effectIndex, name, Number(value));
  };

  const tuneGain = (slotIndex, value) => {
    setWiring((prev) => setSlotGain(prev, slotIndex, value));
    const node = liveRoutesRef.current?.gains?.[slotIndex];
    if (node) node.gain.value = Math.min(100, Math.max(0, Number(value))) / 100;
  };

  const stopBeat = useCallback(() => {
    transportRef.current?.stop();
    transportRef.current = null;
    liveRoutesRef.current = null;
    setBeatPlaying(false);
    setPlayhead(-1);
  }, []);

  const playBeat = () => {
    try {
      stopAudio();
      const ctx = ensureCtx();
      const master = masterBus(ctx);
      const connected = connectWiring(ctx, master.input, wiring);
      liveRoutesRef.current = connected;
      master.output.connect(ctx.destination);
      const transport = createTransport(ctx, master.input, { onStep: setPlayhead, routes: connected.routes });
      transportRef.current = transport;
      transport.start(songRef.current);
      setBeatPlaying(true);
      const wired = wiring.filter((slot) => slot.instrument).length;
      setStatus(wired
        ? `Playing ${songRef.current.label} through ${wired} of ${MAX_WIRING_CHAINS} chains.`
        : 'The mixer is empty. Put an instrument on a chain first.');
    } catch (e) {
      setStatus(`The beat would not start: ${e.message}`);
      stopBeat();
    }
  };

  const exportBeatWav = async () => {
    setExporting(true);
    try {
      const rendered = await renderSong(songRef.current, [], { bars: 8, wiring });
      const blob = encodeWav(rendered);
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${songRef.current.genre || 'beat'}-${Date.now()}.wav`;
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 4000);
      setStatus(`Exported 8 bars of ${songRef.current.label} as 16-bit WAV (${(blob.size / 1024).toFixed(0)} KB), offline.`);
    } catch (e) {
      setStatus(`Beat export failed: ${e.message}`);
    } finally {
      setExporting(false);
    }
  };

  const addEffect = (id) => {
    commitChain([...chain, { effect: id, enabled: true, params: defaultParams(id), key: slug(id) }]);
  };

  const removeEffect = (index) => {
    commitChain(chain.filter((_, i) => i !== index));
  };

  const toggleEffect = (index) => {
    commitChain(chain.map((n, i) => (i === index ? { ...n, enabled: !n.enabled } : n)));
  };

  const moveEffect = (index, delta) => {
    const target = index + delta;
    if (target < 0 || target >= chain.length) return;
    const next = [...chain];
    [next[index], next[target]] = [next[target], next[index]];
    commitChain(next);
  };

  /** A slider move: update the live node immediately, save on a delay. */
  const setParam = (index, name, value) => {
    const next = chain.map((n, i) =>
      i === index ? { ...n, params: { ...n.params, [name]: Number(value) } } : n
    );
    setChain(next);
    if (graphRef.current) {
      // Built effect order skips bypassed nodes, so map by counted position.
      let builtIndex = 0;
      for (let i = 0; i < index; i += 1) if (chain[i].enabled !== false) builtIndex += 1;
      const node = chain[index];
      if (node.enabled !== false) graphRef.current.setParam(builtIndex, name, Number(value));
    }
    persist(next, presets);
  };

  const loadTemplate = (template) => {
    const next = template.chain.map((n) => ({ ...normalizeNode(n), key: slug(n.effect) }));
    commitChain(next);
    setStatus(`Loaded “${template.name}”. ${template.blurb}.`);
  };

  const savePreset = () => {
    const name = presetName.trim();
    if (!name) {
      setStatus('Give the preset a name first.');
      return;
    }
    if (!chain.length) {
      setStatus('There is nothing on the rack to save yet.');
      return;
    }
    const entry = { name, chain: chain.map((n) => ({ effect: n.effect, enabled: n.enabled, params: n.params })) };
    const nextPresets = [...presets.filter((p) => p.name !== name), entry];
    setPresets(nextPresets);
    persist(chain, nextPresets);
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
    persist(chain, nextPresets);
    setStatus(`Deleted “${name}”.`);
  };

  const stopAudio = useCallback(() => {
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

  /** Start: source → chain → analyser → speakers. */
  const startAudio = async () => {
    if (!chain.length) {
      setStatus('Add at least one effect first — the rack is what makes this audible.');
      return;
    }
    stopAudio();
    const ctx = ensureCtx();
    try {
      const graph = buildChain(ctx, chain);
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 512;
      graph.output.connect(analyser);
      analyser.connect(ctx.destination);
      analyserRef.current = analyser;
      graphRef.current = graph;
      draw();

      if (source === 'synth') {
        const played = playSynth(ctx, synth, graph.input, {});
        sourceRef.current = { stop: played.stop };
        setTimeout(() => {
          if (sourceRef.current) stopAudio();
        }, 1700);
      } else {
        if (!fileBuffer) {
          setStatus('Load an audio file first (Audio File → Upload), or play a synth.');
          stopAudio();
          return;
        }
        const node = ctx.createBufferSource();
        node.buffer = fileBuffer;
        node.connect(graph.input);
        node.onended = () => stopAudio();
        node.start();
        sourceRef.current = node;
      }
      setPlaying(true);
      setStatus(
        source === 'synth'
          ? 'Playing the synth through the chain.'
          : `Playing ${fileName} through ${chain.filter((n) => n.enabled).length} effect${chain.filter((n) => n.enabled).length === 1 ? '' : 's'}.`
      );
    } catch (e) {
      setStatus(`The audio graph would not start: ${e.message}`);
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
      setSource('file');
      setStatus(`Loaded ${file.name} — ${decoded.duration.toFixed(1)}s, ${decoded.sampleRate} Hz. Press Start to hear it through the chain.`);
    } catch (e) {
      setStatus(`That file would not decode (${e.message}). WAV, MP3 or M4A all work in Chrome.`);
    }
  };

  /** Export: the same chain, offline, into a real 16-bit WAV. */
  const exportWav = async () => {
    if (!chain.length) {
      setStatus('Add effects first — an export with an empty rack is just the dry file.');
    }
    setExporting(true);
    try {
      const ctx = ensureCtx();
      const buffer = fileBuffer || makeTestBuffer(ctx, 3);
      const rendered = await renderOffline(chain, buffer);
      const blob = encodeWav(rendered);
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `music-studio-${Date.now()}.wav`;
      document.body.appendChild(a);
      a.click();
      a.remove();
      setTimeout(() => URL.revokeObjectURL(url), 4000);
      setStatus(
        `Exported ${rendered.duration.toFixed(1)}s of 16-bit WAV (${(blob.size / 1024).toFixed(0)} KB) — rendered through ${chain.filter((n) => n.enabled).length} effect${chain.filter((n) => n.enabled).length === 1 ? '' : 's'} offline.`
      );
    } catch (e) {
      setStatus(`Export failed: ${e.message}`);
    } finally {
      setExporting(false);
    }
  };

  /** Tia drives the rack from her panel; her command is what changes the graph. */
  const sayToTia = async () => {
    const text = chatInput.trim();
    if (!text || busyChat) return;
    setChatInput('');
    setBusyChat(true);
    setDialogue(`You: ${text}`);
    try {
      const reply = await sendToTia(
        identity,
        text,
        currentSurfaceContext({ pathname: '/app/software', surface: 'music_studio' })
      );
      let command = null;
      try {
        const taken = await takeUiCommand(identity);
        // Gated excel/image (and other leaves) must replace this studio, not stick.
        const leave = surfaceFromOpenCommand(taken);
        if (leave && leave !== 'music_studio') {
          requestSoftwareOpen(leave);
          setDialogue(`Tia: ${reply}`);
          setStatus('Leaving Music Studio for the Software Center.');
          return;
        }
        if (taken && (taken.startsWith('vst:') || taken === 'beat:reload' || taken.startsWith('open:music_studio'))) {
          command = taken;
        }
      } catch (e) {
        /* no command is fine */
      }
      // VST ops land in the canister rack; beat kits are parked for this tab to draw.
      // Always re-read the rack so Chat-parity holds when sayToTia is the bridge.
      const parsed = (await reloadRack({ announce: false })) || { chain: [] };
      let beatResult = null;
      if (!command || command === 'beat:reload' || command.startsWith('open:music_studio')) {
        beatResult = await applyParkedBeat();
      }
      const applied = command || (beatResult ? 'beat:reload' : null);
      setDialogue(`Tia: ${reply}${applied ? `\n\n[applied ${String(applied).replaceAll(':', ' ')}]` : ''}`);
      setStatus(
        beatResult
          ? beatResult.said || 'Tia parked a kit — the sixteen-step grid is updated.'
          : command && command.startsWith('vst:')
            ? `Tia changed the rack — ${parsed.chain?.length ?? 0} effect${parsed.chain?.length === 1 ? '' : 's'} now.`
            : 'Tia answered; the rack is unchanged.'
      );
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

  useEffect(() => () => {
    stopAudio();
    stopBeat();
  }, [stopAudio, stopBeat]);

  return (
    <div className="h-full flex flex-col bg-slate-950 text-slate-100">
      <div className="flex-1 overflow-y-auto p-5">
        <header className="mb-5">
          <h2 className="text-2xl font-bold bg-gradient-to-r from-purple-400 to-pink-400 bg-clip-text text-transparent">
            Music Studio
          </h2>
          <p className="text-sm text-slate-400 mt-1">
            Pick a kit and draw sixteen steps. The mixer is four empty chains: add an instrument, then effects. Click a module to open it, and back out to the chain. The rack below is unchanged — “add reverb 40%” still lands there.
          </p>
        </header>

        <section className="mb-6">
          <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Kits</h3>
          <div className="grid grid-cols-2 lg:grid-cols-6 gap-2">
            {GENRE_LIST.map((g) => (
              <button
                key={g.id}
                onClick={() => loadGenre(g.id)}
                className={`text-left p-3 rounded-lg border transition ${
                  song.genre === g.id ? 'bg-purple-900/40 border-purple-500' : 'bg-slate-900 border-slate-800 hover:border-purple-500'
                }`}
              >
                <div className="text-lg">{g.icon}</div>
                <div className="font-medium text-sm">{g.label}</div>
                <div className="text-xs text-slate-500">{g.bpm} BPM</div>
              </button>
            ))}
          </div>

          <div className="mt-3 flex flex-wrap items-center gap-2">
            <button
              onClick={beatPlaying ? stopBeat : playBeat}
              className="flex items-center gap-2 bg-purple-600 hover:bg-purple-500 rounded px-4 py-2"
            >
              {beatPlaying ? <FaStop size={12} /> : <FaPlay size={12} />} {beatPlaying ? 'Stop beat' : 'Play beat'}
            </button>
            <button
              onClick={exportBeatWav}
              disabled={exporting}
              className="flex items-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-2 text-sm disabled:opacity-50"
            >
              {exporting ? <FaSpinner className="animate-spin" size={12} /> : <FaDownload size={12} />} Export beat WAV
            </button>
            <span className="text-xs text-slate-500">
              {song.label} · {song.tempo} BPM · 16 steps
            </span>
          </div>

          <div className="mt-3 overflow-x-auto">
            <div className="min-w-[640px]">
              <div className="grid grid-cols-[110px_repeat(16,minmax(0,1fr))] gap-1 mb-1">
                <div />
                {Array.from({ length: STEPS }, (_, step) => (
                  <div key={step} className={`text-center text-[10px] ${step % 4 === 0 ? 'text-slate-300' : 'text-slate-600'}`}>
                    {step + 1}
                  </div>
                ))}
              </div>
              {TRACK_ORDER.map((id) => {
                const track = song.tracks[id];
                const meta = TRACK_META[id];
                const selected = selectedGen === id;
                return (
                  <div key={id} className="mb-1">
                    <div className="grid grid-cols-[110px_repeat(16,minmax(0,1fr))] gap-1 items-center">
                      <button
                        onClick={() => setSelectedGen(id)}
                        className={`flex items-center gap-1 text-xs text-left rounded px-1 py-1 ${
                          selected ? 'bg-purple-800 text-white' : 'text-slate-300 hover:text-purple-300'
                        }`}
                      >
                        <span>{meta.icon}</span>
                        <span className="flex-1">{meta.name}</span>
                      </button>
                      {track.steps.map((on, step) => (
                        <button
                          key={step}
                          onClick={() => toggleStep(id, step)}
                          className={`h-6 rounded-sm ${
                            on ? 'bg-gradient-to-b from-purple-400 to-pink-500' : step % 4 === 0 ? 'bg-slate-800' : 'bg-slate-800/50'
                          } ${playhead === step ? 'ring-1 ring-white/70' : ''}`}
                          aria-label={`${meta.name} step ${step + 1}`}
                        />
                      ))}
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          {song.tracks[selectedGen] && (
            <div className="mt-3 rounded-lg border border-slate-800 bg-slate-900/60 p-3">
              <h4 className="text-xs uppercase tracking-wider text-slate-500 mb-2">
                {TRACK_META[selectedGen]?.name || selectedGen} voice
              </h4>
              <p className="text-[11px] text-slate-500 mb-2">
                Kit templates stay editable — these five knobs save with the song.
              </p>
              <div className="grid grid-cols-2 sm:grid-cols-5 gap-3">
                {TRACK_VOICE_PARAMS.map(({ id: param, label }) => (
                  <label key={param} className="text-xs text-slate-400">
                    <span className="flex justify-between">
                      <span>{label}</span>
                      <span className="text-slate-300">{Math.round(song.tracks[selectedGen][param] ?? 50)}</span>
                    </span>
                    <input
                      type="range"
                      min={0}
                      max={100}
                      step={1}
                      value={song.tracks[selectedGen][param] ?? 50}
                      onChange={(e) => tuneTrackVoice(selectedGen, param, e.target.value)}
                      className="w-full accent-purple-500"
                      aria-label={`${TRACK_META[selectedGen]?.name || selectedGen} ${label}`}
                    />
                  </label>
                ))}
              </div>
            </div>
          )}

          <div className="mt-3">
            <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">
              Mixer — {MAX_WIRING_CHAINS} chains
            </h3>
            {openModule ? (
              <ModulePanel
                wiring={wiring}
                openModule={openModule}
                onBack={() => setOpenModule(null)}
                onGain={tuneGain}
                onModular={tuneModular}
                onEffect={tuneEffect}
                onRemove={removeGeneratorEffect}
                onClearInstrument={(slotIndex) => chooseInstrument(slotIndex, null)}
              />
            ) : (
              <>
                <p className="text-xs text-slate-500 mb-2">
                  Chains start empty. Drums are one module. Click a module to open it, then back out to the chain. Tia can place the modular synth or an effect on the selected chain.
                </p>
                <div className="grid grid-cols-2 lg:grid-cols-4 gap-2 mb-3">
                  {wiring.map((slot, slotIndex) => {
                    const source = sourceById(slot.instrument);
                    const selected = selectedSlot === slotIndex;
                    return (
                      <div
                        key={slotIndex}
                        className={`rounded-lg border bg-slate-900 p-2 ${selected ? 'border-purple-500' : 'border-slate-800'}`}
                      >
                        <button
                          onClick={() => setSelectedSlot(slotIndex)}
                          className="w-full text-left text-xs uppercase tracking-wider text-slate-500 mb-2"
                        >
                          Chain {slotIndex + 1}
                        </button>
                        {source ? (
                          <button
                            onClick={() => { setSelectedSlot(slotIndex); setOpenModule({ slot: slotIndex, kind: 'instrument' }); }}
                            className="w-full text-left text-sm bg-slate-950 border border-slate-700 hover:border-purple-500 rounded px-2 py-2 mb-1"
                          >
                            {source.name}
                            <div className="text-[10px] text-slate-500">{source.blurb}</div>
                          </button>
                        ) : (
                          <div className="text-xs text-slate-600 border border-dashed border-slate-800 rounded px-2 py-3 mb-1 text-center">
                            No instrument
                          </div>
                        )}
                        {(slot.fx || []).map((node, index) => {
                          const plugin = FREE_VST_EFFECTS.find((p) => p.effect === node.effect);
                          const name = plugin?.name || EFFECT_BY_ID[node.effect]?.name || node.effect;
                          return (
                            <button
                              key={node.key || `${node.effect}-${index}`}
                              onClick={() => { setSelectedSlot(slotIndex); setOpenModule({ slot: slotIndex, kind: 'fx', index }); }}
                              className="w-full text-left text-sm bg-slate-950 border border-purple-600/40 hover:border-purple-400 rounded px-2 py-2 mb-1"
                            >
                              {name}
                            </button>
                          );
                        })}
                      </div>
                    );
                  })}
                </div>
                <div className="mb-3">
                  <h4 className="text-xs uppercase tracking-wider text-slate-500 mb-1">Instrument VSTs — chain {selectedSlot + 1}</h4>
                  <div className="flex flex-wrap gap-2 mb-2">
                    {WIRING_INSTRUMENTS.map((source) => {
                      const taken = wiring.some((slot, i) => i !== selectedSlot && slot.instrument === source.id);
                      return (
                        <button
                          key={source.id}
                          disabled={taken}
                          onClick={() => chooseInstrument(selectedSlot, source.id)}
                          className="text-xs px-2 py-1 rounded bg-slate-950 border border-slate-800 hover:border-purple-500 disabled:opacity-40"
                        >
                          <FaPlus size={8} className="inline mr-1" /> {source.name}
                        </button>
                      );
                    })}
                  </div>
                  <h4 className="text-xs uppercase tracking-wider text-slate-500 mb-1">FX VSTs</h4>
                  <div className="flex flex-wrap gap-2">
                    {FREE_VST_EFFECTS.map((plugin) => (
                      <button
                        key={plugin.id}
                        onClick={() => addGeneratorEffect(selectedSlot, plugin.id)}
                        disabled={(wiring[selectedSlot]?.fx || []).length >= MAX_GENERATOR_EFFECTS}
                        className="text-xs px-2 py-1 rounded bg-slate-950 border border-slate-800 hover:border-purple-500 disabled:opacity-40"
                      >
                        <FaPlus size={8} className="inline mr-1" /> {plugin.name}
                      </button>
                    ))}
                  </div>
                </div>
              </>
            )}
            <div className="flex gap-2">
              <input
                value={beatLine}
                onChange={(e) => setBeatLine(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    applyBeatLine(beatLine);
                    setBeatLine('');
                  }
                }}
                placeholder='Tia: "hook up the modular synth", "add dirt", "more filthy"'
                className="flex-1 bg-slate-950 border border-slate-800 rounded px-3 py-2 text-sm"
              />
              <button
                onClick={() => {
                  applyBeatLine(beatLine);
                  setBeatLine('');
                }}
                className="px-3 rounded bg-purple-700"
              >
                Apply
              </button>
            </div>
          </div>
        </section>

        <section className="mb-5">
          <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Templates</h3>
          <div className="grid grid-cols-2 lg:grid-cols-4 gap-2">
            {TEMPLATES.map((t) => (
              <button
                key={t.id}
                onClick={() => loadTemplate(t)}
                className="text-left p-3 rounded-lg bg-slate-900 border border-slate-800 hover:border-purple-500 transition"
              >
                <div className="text-xl">{t.icon}</div>
                <div className="font-medium text-sm mt-1">{t.name}</div>
                <div className="text-xs text-slate-500">{t.blurb}</div>
              </button>
            ))}
          </div>
        </section>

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
                Nothing on the rack yet. Add an effect on the right, or pick a template above.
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
                            <span className="text-slate-300">
                              {node.params[name]}{spec.unit}
                            </span>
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

            <div className="mt-4 rounded-lg bg-slate-900 border border-slate-800 p-3">
              <canvas ref={canvasRef} width={800} height={90} className="w-full h-20 rounded" />
              <div className="flex items-center justify-between mt-2 text-xs text-slate-400">
                <span>Output level: {level}%</span>
                <span>{playing ? 'Live' : 'Idle'}</span>
              </div>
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
              <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Source</h3>
              <div className="flex gap-2 mb-2">
                <select value={source} onChange={(e) => setSource(e.target.value)} className="flex-1 bg-slate-900 border border-slate-800 rounded px-2 py-1 text-sm">
                  <option value="file">Audio file</option>
                  <option value="synth">Synth</option>
                  <option value="mic" disabled={!VOICE_ENABLED}>
                    Microphone {VOICE_ENABLED ? '' : '(off)'}
                  </option>
                </select>
              </div>
              {source === 'file' && (
                <div className="flex items-center gap-2">
                  <input ref={fileInputRef} type="file" accept="audio/*" onChange={onFile} className="hidden" />
                  <button onClick={() => fileInputRef.current?.click()} className="flex items-center gap-2 text-sm px-3 py-1 rounded bg-slate-800">
                    <FaUpload size={11} /> {fileName || 'Upload'}
                  </button>
                </div>
              )}
              {source === 'synth' && (
                <div className="grid grid-cols-2 gap-1">
                  {SYNTHS.map((s) => (
                    <button
                      key={s.id}
                      onClick={() => setSynth(s.id)}
                      className={`text-sm px-2 py-1 rounded ${synth === s.id ? 'bg-purple-700' : 'bg-slate-900 border border-slate-800'}`}
                    >
                      {s.icon} {s.name}
                    </button>
                  ))}
                </div>
              )}
              {source === 'mic' && !VOICE_ENABLED && (
                <p className="text-xs text-amber-400 mt-1">{VOICE_OFF_NOTE}</p>
              )}
              <div className="flex gap-2 mt-3">
                <button
                  onClick={startAudio}
                  className="flex-1 flex items-center justify-center gap-2 bg-purple-600 hover:bg-purple-500 rounded px-3 py-2"
                >
                  <FaPlay size={12} /> Start
                </button>
                <button
                  onClick={stopAudio}
                  disabled={!playing}
                  className="flex items-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-2 disabled:opacity-40"
                >
                  <FaStop size={12} /> Stop
                </button>
              </div>
              <div className="flex gap-2 mt-2">
                <button
                  onClick={exportWav}
                  disabled={exporting}
                  className="flex-1 flex items-center justify-center gap-2 bg-slate-800 hover:bg-slate-700 rounded px-3 py-2 text-sm disabled:opacity-50"
                >
                  {exporting ? <FaSpinner className="animate-spin" size={12} /> : <FaDownload size={12} />} Export WAV
                </button>
              </div>
              <p className="text-[11px] text-slate-500 mt-1">
                Export renders the chain offline to a 16-bit WAV — {fileBuffer ? 'your file' : 'a 3-second test tone'} through the same effects.
                Stems and MIDI need a multitrack writer, which this build does not have yet.
              </p>
            </section>
          </aside>
        </div>

        <section className="mt-6 rounded-lg border border-slate-800 bg-slate-900 p-4">
          <h3 className="text-xs uppercase tracking-wider text-slate-500 mb-2">Ask Tia to change the rack</h3>
          <div className="flex gap-2">
            <input
              value={chatInput}
              onChange={(e) => setChatInput(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && sayToTia()}
              placeholder='Try "add reverb 40%", "turn off the delay", "load preset Lo-fi"'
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
          {dirtyRef.current && <FaUndo size={10} />}
        </p>
      </div>
    </div>
  );
};

export default MusicStudio;
