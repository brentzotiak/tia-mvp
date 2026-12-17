/**
 * The Music Studio's beat engine.
 *
 * Brent's ask: VST-style instruments where Tia dials in a genre from a sentence
 * ("make a saturated filthy synth bassline with some dope drum and bass beats")
 * and then every knob and every step is his to change. So:
 *
 * - `GENRES` — six kits: pattern, tempo, swing, per-track voice settings and the
 *   effect chain that gives the kit its feel.
 * - `applyPatch` — the one place a patch command (`beat:v1;genre=trap;…`, parsed
 *   from a sentence by the canister) becomes numbers. The adjective table below
 *   is the contract: each row moves named parameters, nothing is a special case.
 * - `createTransport` — the live loop, a lookahead scheduler over one bar of 16
 *   steps. `renderSong` plays the same steps into an OfflineAudioContext, so the
 *   WAV you download is the loop you heard.
 *
 * Every sound is synthesised: an oscillator with an envelope for kick, snare and
 * hat too (no samples). The chain is the rack's own `audioRack.js` buildChain, so
 * the effects the person tweaks are the effects the beat goes through.
 */

import { buildChain, defaultParams, EFFECT_BY_ID } from './audioRack.js';
import vocab from './beatVocabulary.json' with { type: 'json' };

export const STEPS = 16;
/** Headroom for the whole kit — the loop is loud, and a clipped WAV is a bug. */
export const MASTER_GAIN = 0.44;
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, Number.isFinite(v) ? v : lo));

export const TRACK_ORDER = ['kick', 'snare', 'hat', 'bass', 'lead'];

export const TRACK_META = {
  kick: { name: 'Kick', icon: '🥁', pitch: false },
  snare: { name: 'Snare', icon: '🪘', pitch: false },
  hat: { name: 'Hats', icon: '🎩', pitch: false },
  bass: { name: 'Bass', icon: '🎸', pitch: true },
  lead: { name: 'Lead', icon: '🎹', pitch: true },
};

/** Kit voice knobs every track keeps after a genre load (editable, then saved). */
export const TRACK_VOICE_PARAMS = [
  { id: 'volume', label: 'Volume' },
  { id: 'tune', label: 'Tune' },
  { id: 'decay', label: 'Decay' },
  { id: 'tone', label: 'Tone' },
  { id: 'drive', label: 'Drive' },
];

/**
 * Set one voice knob on a track. Clamps 0–100. Unknown track/param leaves the song alone.
 */
export function setTrackVoice(song, trackId, param, value) {
  if (!song?.tracks?.[trackId]) return song;
  if (!TRACK_VOICE_PARAMS.some((p) => p.id === param)) return song;
  const track = song.tracks[trackId];
  const next = clamp(Number(value), 0, 100);
  if (Number(track[param]) === next) return song;
  return {
    ...song,
    tracks: {
      ...song.tracks,
      [trackId]: { ...track, [param]: next },
    },
  };
}

const GENRE_BY_ID = Object.fromEntries(vocab.genres.map((g) => [g.id, g]));

/** `x` is a hit; the string is one bar of sixteen steps. */
const hits = (pattern) => pattern.split('').map((c) => (c === 'x' ? 1 : 0));

/** Four steps of notes, one per bass/lead hit: semitones from the song's root. */
const notes = (list) => {
  const out = new Array(STEPS).fill(0);
  list.forEach(([step, semis]) => {
    if (step >= 0 && step < STEPS) out[step] = semis;
  });
  return out;
};

/**
 * The six kits. Patterns are the published genre conventions, not invented ones:
 * dnb's broken two-step puts the second kick late in the bar, trap's hats roll
 * through all sixteen, house is four on the floor with offbeat hats and bass.
 */
export const GENRES = [
  {
    id: 'drum-and-bass',
    swing: 0,
    root: 33, // A1, 55 Hz — sub territory
    tracks: {
      kick: { steps: 'x.........x.....', volume: 88, tune: 52, decay: 26, tone: 60, drive: 38 },
      snare: { steps: '....x.......x...', volume: 72, tune: 52, decay: 30, tone: 64, drive: 30 },
      hat: { steps: 'x.x.x.x.x.x.x.x.', volume: 44, tune: 60, decay: 14, tone: 74, drive: 10 },
      bass: { steps: 'x......x..x.....', notes: [[0, 0], [7, -5], [10, 0]], volume: 82, tune: 40, decay: 60, tone: 38, drive: 22 },
      lead: { steps: '................', volume: 40, tune: 55, decay: 30, tone: 55, drive: 10 },
    },
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 9000, resonance: 1 } },
      { effect: 'compressor', enabled: true, params: { threshold: -26, ratio: 6, attack: 3, release: 120 } },
      { effect: 'reverb', enabled: true, params: { mix: 8, time: 1.2, decay: 2.2 } },
    ],
  },
  {
    id: 'downtempo',
    swing: 24,
    root: 28, // E1
    tracks: {
      kick: { steps: 'x.........x.....', volume: 78, tune: 44, decay: 38, tone: 52, drive: 20 },
      snare: { steps: '....x.......x...', volume: 58, tune: 48, decay: 44, tone: 58, drive: 14 },
      hat: { steps: '..x...x...x...x.', volume: 34, tune: 48, decay: 22, tone: 60, drive: 6 },
      bass: { steps: 'x.......x.......', notes: [[0, 0], [8, -2], [12, 0]], volume: 70, tune: 38, decay: 80, tone: 34, drive: 10 },
      lead: { steps: '......x....x....', notes: [[6, 12], [11, 15]], volume: 38, tune: 58, decay: 44, tone: 50, drive: 8 },
    },
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 5200, resonance: 1.2 } },
      { effect: 'compressor', enabled: true, params: { threshold: -24, ratio: 4, attack: 8, release: 200 } },
      { effect: 'reverb', enabled: true, params: { mix: 26, time: 3, decay: 2 } },
      { effect: 'delay', enabled: true, params: { mix: 10, time: 0.42, feedback: 26 } },
    ],
  },
  {
    id: 'trap',
    swing: 0,
    root: 24, // C1 — 808
    tracks: {
      kick: { steps: 'x.....x...x.....', volume: 84, tune: 56, decay: 30, tone: 58, drive: 34 },
      snare: { steps: '........x.......', volume: 76, tune: 54, decay: 24, tone: 70, drive: 28 },
      hat: { steps: 'xxxxxxxxxxxxxxxx', volume: 40, tune: 70, decay: 10, tone: 80, drive: 8 },
      bass: { steps: 'x.........x.....', notes: [[0, 0], [10, -12]], volume: 88, tune: 30, decay: 85, tone: 30, drive: 26 },
      lead: { steps: '................', volume: 40, tune: 55, decay: 30, tone: 55, drive: 10 },
    },
    chain: [
      { effect: 'distortion', enabled: true, params: { amount: 12, level: 65 } },
      { effect: 'compressor', enabled: true, params: { threshold: -22, ratio: 5, attack: 4, release: 160 } },
      { effect: 'reverb', enabled: true, params: { mix: 18, time: 2.2, decay: 2 } },
    ],
  },
  {
    id: 'house',
    swing: 0,
    root: 33,
    tracks: {
      kick: { steps: 'x...x...x...x...', volume: 86, tune: 54, decay: 28, tone: 62, drive: 30 },
      snare: { steps: '....x.......x...', volume: 66, tune: 56, decay: 26, tone: 66, drive: 20 },
      hat: { steps: '..x...x...x...x.', volume: 46, tune: 62, decay: 16, tone: 72, drive: 8 },
      bass: { steps: '..x...x...x...x.', notes: [[2, 0], [6, 0], [10, 0], [14, 12]], volume: 74, tune: 46, decay: 40, tone: 46, drive: 18 },
      lead: { steps: '......x...x.....', notes: [[6, 12], [10, 19]], volume: 40, tune: 60, decay: 26, tone: 58, drive: 12 },
    },
    chain: [
      { effect: 'compressor', enabled: true, params: { threshold: -20, ratio: 4, attack: 5, release: 180 } },
      { effect: 'eq', enabled: true, params: { low: 3, mid: -1, high: 2 } },
      { effect: 'reverb', enabled: true, params: { mix: 14, time: 1.1, decay: 3 } },
    ],
  },
  {
    id: 'lo-fi',
    swing: 30,
    root: 31, // G1
    tracks: {
      kick: { steps: 'x......x........', volume: 72, tune: 46, decay: 36, tone: 40, drive: 22 },
      snare: { steps: '....x.......x...', volume: 54, tune: 50, decay: 40, tone: 46, drive: 18 },
      hat: { steps: '..x...x...x...x.', volume: 32, tune: 50, decay: 20, tone: 52, drive: 6 },
      bass: { steps: 'x.......x.......', notes: [[0, 0], [8, -3]], volume: 66, tune: 40, decay: 70, tone: 32, drive: 14 },
      lead: { steps: '......x....x....', notes: [[6, 0], [11, 3]], volume: 36, tune: 58, decay: 46, tone: 44, drive: 10 },
    },
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 3000, resonance: 2 } },
      { effect: 'distortion', enabled: true, params: { amount: 16, level: 55 } },
      { effect: 'delay', enabled: true, params: { mix: 18, time: 0.34, feedback: 24 } },
      { effect: 'reverb', enabled: true, params: { mix: 22, time: 2.4, decay: 2 } },
    ],
  },
  {
    id: 'techno',
    swing: 0,
    root: 31,
    tracks: {
      kick: { steps: 'x...x...x...x...', volume: 90, tune: 56, decay: 26, tone: 64, drive: 36 },
      snare: { steps: '....x.......x...', volume: 64, tune: 58, decay: 22, tone: 70, drive: 26 },
      hat: { steps: 'x.x.x.x.x.x.x.x.', volume: 48, tune: 66, decay: 12, tone: 78, drive: 10 },
      bass: { steps: 'x.x.x.x.x.x.x.x.', notes: [[0, 0], [2, 12], [4, 0], [6, -5], [8, 0], [10, 7], [12, 0], [14, -5]], volume: 76, tune: 44, decay: 34, tone: 50, drive: 32 },
      lead: { steps: '........x.......', notes: [[8, 12]], volume: 38, tune: 62, decay: 26, tone: 60, drive: 14 },
    },
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 7000, resonance: 1.4 } },
      { effect: 'distortion', enabled: true, params: { amount: 10, level: 60 } },
      { effect: 'compressor', enabled: true, params: { threshold: -18, ratio: 6, attack: 3, release: 140 } },
      { effect: 'reverb', enabled: true, params: { mix: 10, time: 0.9, decay: 3 } },
    ],
  },
];

export const GENRE_BY_ID_MAP = Object.fromEntries(GENRES.map((g) => [g.id, g]));

/** mulberry32 — small, seedable, identical everywhere, so a song is reproducible. */
export function rng(seed) {
  let a = (seed >>> 0) || 1;
  return () => {
    a += 0x6d2b79f5;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function emptySong() {
  const tracks = {};
  TRACK_ORDER.forEach((id) => {
    tracks[id] = {
      steps: new Array(STEPS).fill(0),
      ...(TRACK_META[id].pitch ? { notes: new Array(STEPS).fill(0) } : {}),
      volume: TRACK_META[id].pitch ? 70 : 60,
      tune: 50,
      decay: 30,
      tone: 55,
      drive: 15,
    };
  });
  return { genre: 'empty', label: 'Empty grid', tempo: 120, swing: 0, root: 33, seed: 1, focus: '', tracks };
}

/**
 * A song for a genre, varied by its seed. The base pattern is the genre's; the
 * variation only adds (never moves) hits, so every seed still sounds like the
 * genre: a ghost kick, an extra hat or two, one bass note an octave down.
 */
export function generateSong(genreId, seed = Math.floor(Math.random() * 1e9)) {
  const genre = GENRE_BY_ID_MAP[genreId];
  if (!genre) return emptySong();
  const meta = GENRE_BY_ID[genreId] || {};
  const random = rng(seed);
  const tracks = {};
  TRACK_ORDER.forEach((id) => {
    const base = genre.tracks[id];
    const stepHits = hits(base.steps);
    const noteHits = base.notes ? notes(base.notes) : new Array(STEPS).fill(0);
    tracks[id] = {
      steps: stepHits,
      ...(TRACK_META[id].pitch ? { notes: noteHits } : {}),
      volume: base.volume,
      tune: base.tune,
      decay: base.decay,
      tone: base.tone,
      drive: base.drive,
    };
  });

  // Seeded variation, deliberately small.
  const ghosts = genreId === 'house' || genreId === 'techno' ? 1 : 2;
  for (let i = 0; i < ghosts; i += 1) {
    const empty = tracks.hat.steps.map((v, idx) => (v ? -1 : idx)).filter((v) => v >= 0);
    if (empty.length) {
      const at = empty[Math.floor(random() * empty.length)];
      tracks.hat.steps[at] = 1;
    }
  }
  if (genreId !== 'trap') {
    const empties = tracks.kick.steps
      .map((v, idx) => (v ? -1 : idx))
      .filter((v) => v >= 0 && v % 2 === 0);
    if (empties.length && random() > 0.5) {
      const at = empties[Math.floor(random() * empties.length)];
      tracks.kick.steps[at] = 1;
    }
  }
  const bassSteps = tracks.bass.steps.map((v, idx) => (v ? idx : -1)).filter((v) => v >= 0);
  if (bassSteps.length && random() > 0.6) {
    const at = bassSteps[Math.floor(random() * bassSteps.length)];
    tracks.bass.notes[at] = clamp((tracks.bass.notes[at] || 0) - 12, -24, 24);
  }

  return {
    genre: genreId,
    label: meta.label || genreId,
    tempo: meta.bpm || 120,
    swing: genre.swing,
    root: genre.root,
    seed,
    focus: '',
    tracks,
  };
}

/** The chain a genre loads — what makes the kit sound like the genre. */
export function chainFor(genreId) {
  const genre = GENRE_BY_ID_MAP[genreId];
  if (!genre) return [];
  return genre.chain.map((node) => ({
    effect: node.effect,
    enabled: node.enabled !== false,
    params: { ...defaultParams(node.effect), ...node.params },
  }));
}

/** A generator shows at most three effects. Longer kit chains keep the first three. */
export const MAX_GENERATOR_EFFECTS = 3;

/** Four mixer chains, like an AUM strip. A source not on a chain stays out of the mix. */
export const MAX_WIRING_CHAINS = 4;

/**
 * Free plugins named in the 2025-11-23 notes (`docs/recovered/…/2025-11-23_building-zotiak-project.md`).
 * The binaries are not in the repo, so each name drives the Web Audio effect with the same job.
 */
export const FREE_VST_EFFECTS = [
  { id: 'nova', name: 'TDR Nova', effect: 'eq', blurb: 'EQ' },
  { id: 'supermassive', name: 'Valhalla Supermassive', effect: 'reverb', blurb: 'Reverb' },
  { id: 'pancake', name: 'Pancake 2', effect: 'compressor', blurb: 'Limiter' },
  { id: 'dirt', name: 'Dirt', effect: 'distortion', blurb: 'Saturation' },
];

/** Drums are one module. Modular is the synth Tia can place on a chain. */
export const WIRING_INSTRUMENTS = [
  { id: 'drums', name: 'Drums', tracks: ['kick', 'snare', 'hat'], blurb: 'Kick, snare and hats' },
  { id: 'bass', name: 'Bass', tracks: ['bass'], blurb: 'Bass voice' },
  { id: 'modular', name: 'Modular', tracks: ['lead'], blurb: 'Oscillator, filter, envelope' },
];

export const MODULAR_WAVES = ['sawtooth', 'square', 'triangle', 'sine'];

export function defaultModular() {
  return { wave: 'sawtooth', cutoff: 55, decay: 40, drive: 18 };
}

export function sourceById(id) {
  return WIRING_INSTRUMENTS.find((source) => source.id === id) || null;
}

export function visibleEffects(chain) {
  return (chain || []).slice(0, MAX_GENERATOR_EFFECTS).map((node) => ({
    effect: node.effect,
    enabled: node.enabled !== false,
    params: { ...(node.params || {}) },
  }));
}

function copyModular(modular) {
  const base = defaultModular();
  return {
    wave: MODULAR_WAVES.includes(modular?.wave) ? modular.wave : base.wave,
    cutoff: clamp(modular?.cutoff ?? base.cutoff, 0, 100),
    decay: clamp(modular?.decay ?? base.decay, 0, 100),
    drive: clamp(modular?.drive ?? base.drive, 0, 100),
  };
}

export function emptyWiring() {
  return Array.from({ length: MAX_WIRING_CHAINS }, () => ({
    instrument: null,
    fx: [],
    gain: 80,
    modular: defaultModular(),
  }));
}

function copyWiring(wiring) {
  const slots = (wiring || []).slice(0, MAX_WIRING_CHAINS).map((slot) => ({
    instrument: sourceById(slot?.instrument) ? slot.instrument : null,
    fx: visibleEffects(slot?.fx),
    gain: clamp(slot?.gain ?? 80, 0, 100),
    modular: copyModular(slot?.modular),
  }));
  while (slots.length < MAX_WIRING_CHAINS) {
    slots.push({ instrument: null, fx: [], gain: 80, modular: defaultModular() });
  }
  return slots;
}

/** One instrument on one chain. Choosing it again on another chain moves it. */
export function assignInstrument(wiring, slotIndex, instrumentId) {
  const next = copyWiring(wiring);
  if (slotIndex < 0 || slotIndex >= MAX_WIRING_CHAINS) return next;
  const id = sourceById(instrumentId) ? instrumentId : null;
  if (id) {
    next.forEach((slot, i) => {
      if (i !== slotIndex && slot.instrument === id) slot.instrument = null;
    });
  }
  next[slotIndex] = { ...next[slotIndex], instrument: id };
  return next;
}

export function setSlotGain(wiring, slotIndex, gain) {
  const next = copyWiring(wiring);
  if (!next[slotIndex]) return next;
  next[slotIndex] = { ...next[slotIndex], gain: clamp(Number(gain), 0, 100) };
  return next;
}

export function setSlotParam(wiring, slotIndex, effectIndex, name, value) {
  const next = copyWiring(wiring);
  const slot = next[slotIndex];
  if (!slot) return next;
  slot.fx = slot.fx.map((node, i) => {
    if (i !== effectIndex) return node;
    const spec = EFFECT_BY_ID[node.effect]?.params?.[name];
    if (!spec) return node;
    return { ...node, params: { ...node.params, [name]: clamp(Number(value), spec.min, spec.max) } };
  });
  return next;
}

export function setModular(wiring, slotIndex, key, value) {
  const next = copyWiring(wiring);
  const slot = next[slotIndex];
  if (!slot) return next;
  const modular = { ...slot.modular };
  if (key === 'wave' && MODULAR_WAVES.includes(value)) modular.wave = value;
  if (key === 'cutoff' || key === 'decay' || key === 'drive') modular[key] = clamp(Number(value), 0, 100);
  slot.modular = modular;
  return next;
}

/** The lead voice follows the modular module, so the next note uses the panel. */
export function songWithModular(song, modular) {
  if (!song?.tracks?.lead) return song;
  const mod = copyModular(modular);
  return {
    ...song,
    tracks: {
      ...song.tracks,
      lead: { ...song.tracks.lead, tone: mod.cutoff, decay: mod.decay, drive: mod.drive, wave: mod.wave },
    },
  };
}

/**
 * Tia may move a plugin the person already loaded. A genre preset chain is ignored,
 * so she cannot fill an empty strip.
 */
export function applyTiaToSlot(slotFx, patchedChain) {
  const incoming = new Map((patchedChain || []).map((node) => [node.effect, node]));
  return visibleEffects(slotFx).map((node) => {
    const updated = incoming.get(node.effect);
    if (!updated) return node;
    return { ...node, params: { ...node.params, ...updated.params } };
  });
}

/** "hook up the modular synth" / "add dirt" places a module. Other sentences return null. */
export function moduleRequest(text) {
  const tokens = beatTokens(text);
  if (!tokens.length) return null;
  const instrument = WIRING_INSTRUMENTS.find((source) => (
    tokens.includes(source.id) || (source.id === 'modular' && tokens.includes('synth'))
  ))?.id || null;
  const effect = FREE_VST_EFFECTS.find((plugin) => (
    tokens.includes(plugin.id) || beatTokens(plugin.name).every((word) => tokens.includes(word))
  ))?.id || null;
  if (!instrument && !effect) return null;
  return { instrument, effect };
}

/** Add one of the free plugins. Refuses a fourth effect, an unknown plugin, or an empty chain. */
export function addWiringEffect(wiring, slotIndex, pluginId) {
  const plugin = FREE_VST_EFFECTS.find((p) => p.id === pluginId);
  const next = copyWiring(wiring);
  if (!plugin || slotIndex < 0 || slotIndex >= MAX_WIRING_CHAINS) return next;
  const slot = next[slotIndex];
  if (!slot.instrument || slot.fx.length >= MAX_GENERATOR_EFFECTS) return next;
  slot.fx = [
    ...slot.fx,
    { effect: plugin.effect, enabled: true, params: { ...defaultParams(plugin.effect) } },
  ];
  return next;
}

export function removeWiringEffect(wiring, slotIndex, effectIndex) {
  const next = copyWiring(wiring);
  const slot = next[slotIndex];
  if (!slot) return next;
  slot.fx = slot.fx.filter((_, i) => i !== effectIndex);
  return next;
}

function beatTokens(text) {
  return String(text || '')
    .toLowerCase()
    .replace(/&/g, ' and ')
    .split(/[^a-z0-9]+/i)
    .filter(Boolean);
}

function findPhrase(tokens, cue) {
  const cueTokens = beatTokens(cue);
  if (!cueTokens.length || cueTokens.length > tokens.length) return null;
  for (let i = 0; i + cueTokens.length <= tokens.length; i += 1) {
    if (cueTokens.every((word, k) => tokens[i + k] === word)) {
      return [i, i + cueTokens.length];
    }
  }
  return null;
}

function earliestCue(tokens, items) {
  let best = null;
  items.forEach((item) => {
    (item.cues || []).forEach((cue) => {
      const span = findPhrase(tokens, cue);
      if (!span) return;
      const [start, end] = span;
      if (!best || start < best.start || (start === best.start && end - start > best.end - best.start)) {
        best = { item, start, end };
      }
    });
  });
  return best;
}

function modifierWeight(token) {
  if (['more', 'really', 'super', 'very', 'extra', 'even', 'mad', 'properly'].includes(token)) return 2;
  if (['less', 'fewer', 'sparser', 'no', 'without'].includes(token)) return -1;
  return 0;
}

function bpmIn(tokens) {
  for (let i = 0; i < tokens.length; i += 1) {
    if (tokens[i] !== 'bpm' && tokens[i] !== 'tempo') continue;
    for (const at of [i + 1, i + 2, Math.max(0, i - 1)]) {
      const v = Number(tokens[at]);
      if (Number.isInteger(v) && v >= 40 && v <= 220 && String(v) === tokens[at]) return v;
    }
  }
  for (let i = 0; i < tokens.length - 1; i += 1) {
    if (['at', 'around', 'about', 'to'].includes(tokens[i])) {
      const v = Number(tokens[i + 1]);
      if (Number.isInteger(v) && v >= 40 && v <= 220 && String(v) === tokens[i + 1]) return v;
    }
  }
  return null;
}

/**
 * The same command the canister parks (`beat:v1;…`), read from the shared
 * vocabulary. `null` when the sentence is not about a beat.
 */
export function toBeatCommand(text) {
  const tokens = beatTokens(text);
  if (!tokens.length) return null;
  const genreHit = earliestCue(tokens, vocab.genres);
  const genre = genreHit?.item.id || null;
  let genreSpan = null;
  if (genre) {
    const entry = vocab.genres.find((g) => g.id === genre);
    (entry?.cues || []).forEach((cue) => {
      const span = findPhrase(tokens, cue);
      if (!span) return;
      if (!genreSpan || span[0] < genreSpan[0] || (span[0] === genreSpan[0] && span[1] - span[0] > genreSpan[1] - genreSpan[0])) {
        genreSpan = span;
      }
    });
  }
  const instHit = earliestCue(tokens, vocab.instruments);
  let instrument = null;
  if (instHit) {
    const inside = genreSpan && instHit.start >= genreSpan[0] && instHit.start < genreSpan[1];
    if (!inside) instrument = instHit.item.id;
  }
  const adjectives = [];
  const used = [];
  let tempoPct = null;
  vocab.adjectives.forEach((adj) => {
    for (const cue of adj.cues || []) {
      const span = findPhrase(tokens, cue);
      if (!span) continue;
      const [start, end] = span;
      if (used.some(([s, e]) => start < e && end > s)) continue;
      const prev = start > 0 ? modifierWeight(tokens[start - 1]) : 0;
      const weight = prev === 0 ? 1 : prev;
      if (typeof adj.tempo_pct === 'number') {
        tempoPct = weight < 0 ? 2 - adj.tempo_pct : adj.tempo_pct;
      } else if (weight < 0 && adj.id !== 'dry' && adj.id !== 'soft') {
        adjectives.push([adj.id, -1]);
      } else {
        adjectives.push([adj.id, Math.max(1, weight)]);
      }
      used.push([start, end]);
      break;
    }
  });
  let tempo = bpmIn(tokens);
  if (tempo != null) tempoPct = null;
  let density = 0;
  tokens.forEach((tok, i) => {
    const mod = modifierWeight(tok);
    if (!mod) return;
    if (used.some(([s]) => s === i + 1) || used.some(([s, e]) => i >= s && i < e)) return;
    if (instrument) density += mod > 0 ? 1 : -1;
  });
  density = Math.max(-3, Math.min(3, density));
  if (!genre && !instrument && !adjectives.length && tempo == null && tempoPct == null && !density) {
    return null;
  }
  const parts = ['beat:v1'];
  if (genre) parts.push(`genre=${genre}`);
  if (instrument) parts.push(`inst=${instrument}`);
  if (adjectives.length) parts.push(`adj=${adjectives.map(([id, w]) => `${id}:${w}`).join(',')}`);
  if (tempo != null) parts.push(`tempo=${tempo}`);
  if (tempoPct != null) parts.push(`tempopct=${tempoPct}`);
  if (density) parts.push(`density=${density}`);
  return parts.join(';');
}

// ---------------------------------------------------------------------------
// The adjective table — every word she understands maps to parameters
// ---------------------------------------------------------------------------

/**
 * target: 'tracks' moves the instrument's track parameters; 'chain' moves an
 * effect the genre loaded. `add` is in the parameter's own units, multiplied by
 * the adjective's weight (2 for "more filthy", -1 for "less filthy").
 */
export const ADJECTIVES = {
  filthy: { tracks: { drive: 22, tone: 12, volume: 3 } },
  saturated: { tracks: { drive: 16, tone: 6 } },
  warm: { tracks: { tone: -20, drive: -8 } },
  dark: { tracks: { tone: -26 }, chain: { effect: 'reverb', params: { mix: 8 } } },
  wide: { chain: { effect: 'delay', params: { mix: 12, feedback: 6 } } },
  punchy: { tracks: { decay: -14, volume: 6 }, chain: { effect: 'compressor', params: { ratio: 2 } } },
  hard: { tracks: { drive: 14, volume: 8, decay: -6 } },
  soft: { tracks: { drive: -12, decay: 10, volume: -6 } },
  big: { chain: { effect: 'reverb', params: { time: 1.2, mix: 8 } } },
  bright: { tracks: { tone: 16 } },
  clean: { tracks: { drive: -18, tone: 8 } },
  heavy: { tracks: { drive: 18, tone: -8, volume: 8 } },
  fat: { tracks: { drive: 10, tone: -14, volume: 6 } },
  loud: { tracks: { volume: 10 } },
  deep: { tracks: { tune: -10, tone: -10 } },
  crunch: { tracks: { drive: 20, tone: 4 } },
  reverby: { chain: { effect: 'reverb', params: { mix: 10, time: 0.4 } } },
  delayed: { chain: { effect: 'delay', params: { mix: 10, feedback: 8 } } },
  compressed: { chain: { effect: 'compressor', params: { ratio: 1.5, threshold: -3 } } },
  dry: { chain: { effect: 'reverb', params: { mix: -14 } } },
};

// ---------------------------------------------------------------------------
// Applying a patch command
// ---------------------------------------------------------------------------

function parseCommand(command) {
  if (!command || !command.startsWith('beat:')) return null;
  const out = { adjectives: [], density: 0 };
  command.split(';').forEach((part, i) => {
    if (i === 0) return; // beat:v1
    const at = part.indexOf('=');
    if (at < 0) return;
    const key = part.slice(0, at);
    const value = part.slice(at + 1);
    if (key === 'genre') out.genre = value;
    else if (key === 'inst') out.instrument = value;
    else if (key === 'tempo') out.tempo = Number(value);
    else if (key === 'tempopct') out.tempoPct = Number(value);
    else if (key === 'density') out.density = Number(value) || 0;
    else if (key === 'adj') {
      value.split(',').forEach((pair) => {
        const [id, weight] = pair.split(':');
        if (id && ADJECTIVES[id]) out.adjectives.push({ id, weight: Number(weight) || 1 });
      });
    }
  });
  return out;
}

const trackIdsFor = (instrument) => {
  if (!instrument) return TRACK_ORDER;
  const entry = vocab.instruments.find((i) => i.id === instrument);
  return entry ? entry.tracks : TRACK_ORDER;
};

/** Nudge the chain's effect, adding it if the kit does not have one yet. */
function adjustChain(chain, effect, params, weight) {
  const next = chain.map((n) => ({ ...n, params: { ...n.params } }));
  let node = next.find((n) => n.effect === effect);
  if (!node) {
    node = { effect, enabled: true, params: defaultParams(effect) };
    next.push(node);
  }
  const def = EFFECT_BY_ID[effect];
  Object.entries(params).forEach(([param, delta]) => {
    const spec = def?.params[param];
    if (!spec) return;
    node.params[param] = clamp(
      Number(node.params[param] ?? spec.default) + delta * weight,
      spec.min,
      spec.max
    );
  });
  return next;
}

/** Add or remove hits on one track, deterministically from the song's seed. */
function nudgeDensity(song, trackId, amount) {
  const track = song.tracks[trackId];
  if (!track) return 0;
  const random = rng((song.seed || 1) + trackId.length * 7919 + amount);
  let changed = 0;
  if (amount > 0) {
    for (let i = 0; i < amount; i += 1) {
      const empty = track.steps.map((v, idx) => (v ? -1 : idx)).filter((v) => v >= 0);
      if (!empty.length) break;
      // Prefer the back half of the bar so the fill is audible, not a new downbeat.
      const preferred = empty.filter((idx) => idx % 2 === 1);
      const pool = preferred.length ? preferred : empty;
      track.steps[pool[Math.floor(random() * pool.length)]] = 1;
      changed += 1;
    }
  } else {
    for (let i = 0; i < -amount; i += 1) {
      const on = track.steps.map((v, idx) => (v ? idx : -1)).filter((v) => v >= 0);
      if (on.length <= 1) break;
      // Weakest first: odd steps are the ones a genre adds last.
      const weak = on.filter((idx) => idx % 2 === 1);
      const pool = weak.length ? weak : on.slice(1);
      track.steps[pool[Math.floor(random() * pool.length)]] = 0;
      changed += 1;
    }
  }
  return changed;
}

const clone = (v) => JSON.parse(JSON.stringify(v));

/**
 * Turn one patch command into a song and a chain. Pure: same state + same
 * command, same result, so the numbers the UI shows are the numbers the export
 * renders.
 *
 * Returns `{ song, chain, said }` — `said` is the line the studio shows with the
 * values that were actually set.
 */
export function applyPatch(state, command) {
  const patch = parseCommand(command);
  if (!patch) return { song: state.song, chain: state.chain, said: 'That was not a beat command.' };

  let song = clone(state.song || emptySong());
  let chain = clone(state.chain || []);
  const changes = [];

  // 1. Genre — a new kit: pattern, tempo, swing, chain.
  if (patch.genre && GENRE_BY_ID_MAP[patch.genre]) {
    const seed = Math.floor(Math.random() * 1e9);
    song = generateSong(patch.genre, seed);
    chain = chainFor(patch.genre);
    changes.push(`${song.label} kit at ${song.tempo}`);
  }

  // 2. Tempo.
  if (Number.isFinite(patch.tempo)) {
    song.tempo = clamp(Math.round(patch.tempo), 40, 220);
    changes.push(`${song.tempo} BPM`);
  } else if (Number.isFinite(patch.tempoPct)) {
    song.tempo = clamp(Math.round(song.tempo * patch.tempoPct), 40, 220);
    changes.push(`${song.tempo} BPM`);
  }

  // 3. Which tracks the words are about.
  const targets = patch.instrument
    ? trackIdsFor(patch.instrument)
    : song.focus
      ? trackIdsFor(song.focus)
      : TRACK_ORDER;
  if (patch.instrument) {
    song.focus = patch.instrument;
    if (!targets.some((t) => song.tracks[t])) song.focus = '';
  }

  // 4. Adjectives.
  patch.adjectives.forEach(({ id, weight }) => {
    const row = ADJECTIVES[id];
    if (!row) return;
    if (row.tracks) {
      targets.forEach((id2) => {
        const track = song.tracks[id2];
        if (!track) return;
        const touched = {};
        Object.entries(row.tracks).forEach(([param, delta]) => {
          const before = Number(track[param] ?? 50);
          const next = clamp(Math.round(before + delta * weight), 0, 100);
          if (next !== before) {
            track[param] = next;
            touched[param] = next;
          }
        });
        if (Object.keys(touched).length) {
          changes.push(
            `${trackIdLabel(id2)} ${Object.entries(touched)
              .map(([p, v]) => `${p} ${v}`)
              .join(', ')}`
          );
        }
      });
    }
    if (row.chain) {
      const before = chain.find((n) => n.effect === row.chain.effect);
      chain = adjustChain(chain, row.chain.effect, row.chain.params, weight);
      const after = chain.find((n) => n.effect === row.chain.effect);
      if (after && before !== undefined) {
        changes.push(
          `${row.chain.effect} ${Object.keys(row.chain.params)
            .map((p) => `${p} ${Math.round(after.params[p])}`)
            .join(', ')}`
        );
      } else if (after) {
        changes.push(`${row.chain.effect} added`);
      }
    }
  });

  // 5. Density ("more hats", "less hats").
  if (patch.density) {
    let total = 0;
    targets.forEach((id) => {
      total += nudgeDensity(song, id, patch.density);
    });
    if (total) {
      changes.push(
        `${total} ${total === 1 ? 'step' : 'steps'} ${patch.density > 0 ? 'added' : 'removed'} on ${targets
          .map(trackIdLabel)
          .join('/')}`
      );
    }
  }

  const said = changes.length ? `${changes.join(' · ')}` : 'Nothing to change there.';
  return { song, chain, said };
}

export function trackIdLabel(id) {
  return TRACK_META[id]?.name || id;
}

// ---------------------------------------------------------------------------
// Voices — everything is synthesised, no samples
// ---------------------------------------------------------------------------

function noiseBuffer(ctx) {
  if (ctx.__beatNoise) return ctx.__beatNoise;
  const buffer = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 1.5), ctx.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < data.length; i += 1) data[i] = Math.random() * 2 - 1;
  ctx.__beatNoise = buffer;
  return buffer;
}

function driveCurve(amount) {
  const k = clamp(amount, 0, 100) * 1.6;
  const n = 1024;
  const curve = new Float32Array(n);
  for (let i = 0; i < n; i += 1) {
    const x = (i * 2) / n - 1;
    curve[i] = ((1 + k) * x) / (1 + k * Math.abs(x));
  }
  return curve;
}

/** The gain an instrument goes through: drive, then the track's level. */
function trackOut(ctx, dest, params) {
  const gain = ctx.createGain();
  gain.gain.value = clamp(params.volume, 0, 100) / 100;
  if (params.drive > 0) {
    const shaper = ctx.createWaveShaper();
    shaper.curve = driveCurve(params.drive);
    shaper.oversample = '2x';
    gain.connect(shaper);
    shaper.connect(dest);
  } else {
    gain.connect(dest);
  }
  return gain;
}

export const midiToFreq = (note) => 440 * 2 ** ((note - 69) / 12);

/**
 * Play one hit at `when`. `p` is the track's parameters (volume, tune, decay,
 * tone, drive); `note` is a MIDI number for the pitched tracks.
 */
export function trigger(ctx, dest, trackId, p, when, note = 60) {
  const t = Math.max(when, ctx.currentTime);
  const out = trackOut(ctx, dest, p);
  const decay = clamp(p.decay, 0, 100) / 100;
  const tune = clamp(p.tune, 0, 100) / 100;
  const tone = clamp(p.tone, 0, 100) / 100;
  const nodes = [];

  if (trackId === 'kick') {
    const osc = ctx.createOscillator();
    osc.type = 'sine';
    const top = 110 + tune * 90;
    const floor = 38 + tune * 22;
    const length = 0.09 + decay * 0.45;
    osc.frequency.setValueAtTime(top, t);
    osc.frequency.exponentialRampToValueAtTime(floor, t + Math.min(0.08, length * 0.4));
    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, t);
    env.gain.exponentialRampToValueAtTime(1, t + 0.005);
    env.gain.exponentialRampToValueAtTime(0.0001, t + length);
    osc.connect(env);
    env.connect(out);
    osc.start(t);
    osc.stop(t + length + 0.02);
    nodes.push(osc);

    // A short click gives the kick its beater — brighter tone, more of it.
    const click = ctx.createBufferSource();
    click.buffer = noiseBuffer(ctx);
    const clickFilter = ctx.createBiquadFilter();
    clickFilter.type = 'bandpass';
    clickFilter.frequency.value = 1200 + tone * 2600;
    const clickGain = ctx.createGain();
    clickGain.gain.setValueAtTime(0.35 * (0.2 + tone), t);
    clickGain.gain.exponentialRampToValueAtTime(0.0001, t + 0.012);
    click.connect(clickFilter);
    clickFilter.connect(clickGain);
    clickGain.connect(out);
    click.start(t, 0, 0.02);
    nodes.push(click);
  } else if (trackId === 'snare') {
    const noise = ctx.createBufferSource();
    noise.buffer = noiseBuffer(ctx);
    const band = ctx.createBiquadFilter();
    band.type = 'bandpass';
    band.frequency.value = 1200 + tune * 1800;
    band.Q.value = 0.7;
    const env = ctx.createGain();
    const length = 0.08 + decay * 0.45;
    env.gain.setValueAtTime(0.0001, t);
    env.gain.exponentialRampToValueAtTime(0.9, t + 0.003);
    env.gain.exponentialRampToValueAtTime(0.0001, t + length);
    noise.connect(band);
    band.connect(env);
    env.connect(out);
    noise.start(t, 0, length + 0.05);
    nodes.push(noise);

    const body = ctx.createOscillator();
    body.type = 'triangle';
    body.frequency.value = 150 + tune * 120;
    const bodyEnv = ctx.createGain();
    bodyEnv.gain.setValueAtTime(0.0001, t);
    bodyEnv.gain.exponentialRampToValueAtTime(0.45, t + 0.004);
    bodyEnv.gain.exponentialRampToValueAtTime(0.0001, t + 0.08 + decay * 0.12);
    body.connect(bodyEnv);
    bodyEnv.connect(out);
    body.start(t);
    body.stop(t + 0.3);
    nodes.push(body);
  } else if (trackId === 'hat') {
    const noise = ctx.createBufferSource();
    noise.buffer = noiseBuffer(ctx);
    const high = ctx.createBiquadFilter();
    high.type = 'highpass';
    high.frequency.value = 5000 + tune * 4200;
    const env = ctx.createGain();
    const length = 0.012 + decay * 0.12;
    env.gain.setValueAtTime(0.0001, t);
    env.gain.exponentialRampToValueAtTime(0.6, t + 0.002);
    env.gain.exponentialRampToValueAtTime(0.0001, t + length);
    noise.connect(high);
    high.connect(env);
    env.connect(out);
    noise.start(t, 0, length + 0.04);
    nodes.push(noise);
  } else {
    // bass / lead: a filtered saw with an envelope. Tone is the cutoff.
    const freq = midiToFreq(note);
    const osc = ctx.createOscillator();
    const waves = ['sawtooth', 'square', 'triangle', 'sine'];
    osc.type = waves.includes(p.wave) ? p.wave : (trackId === 'bass' ? 'sawtooth' : 'square');
    osc.frequency.setValueAtTime(freq, t);
    const sub = ctx.createOscillator();
    sub.type = 'sine';
    sub.frequency.setValueAtTime(freq / 2, t);

    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = 120 + tone * 3200;
    filter.Q.value = 7;

    const env = ctx.createGain();
    const length = 0.1 + decay * 0.9;
    env.gain.setValueAtTime(0.0001, t);
    env.gain.exponentialRampToValueAtTime(0.8, t + 0.008);
    env.gain.setValueAtTime(0.8, t + length * 0.45);
    env.gain.exponentialRampToValueAtTime(0.0001, t + length);

    const subEnv = ctx.createGain();
    subEnv.gain.setValueAtTime(0.0001, t);
    subEnv.gain.exponentialRampToValueAtTime(trackId === 'bass' ? 0.5 : 0.12, t + 0.01);
    subEnv.gain.exponentialRampToValueAtTime(0.0001, t + length);

    osc.connect(filter);
    filter.connect(env);
    env.connect(out);
    sub.connect(subEnv);
    subEnv.connect(out);
    osc.start(t);
    sub.start(t);
    osc.stop(t + length + 0.02);
    sub.stop(t + length + 0.02);
    nodes.push(osc, sub);
  }

  return {
    stop() {
      nodes.forEach((n) => {
        try {
          n.stop();
        } catch (e) {
          /* already finished */
        }
      });
    },
  };
}

function stepDuration(song) {
  return 60 / clamp(song.tempo, 40, 220) / 4;
}

function swingOffset(song, step) {
  const stepDur = stepDuration(song);
  return step % 2 === 1 ? stepDur * (clamp(song.swing, 0, 45) / 100) : 0;
}

/** Schedule one 16-step bar into any context at `startAt`. `routes` sends an instrument into its own chain. */
function scheduleBar(ctx, destination, song, startAt, trackFilter, onStep, routes) {
  const stepDur = stepDuration(song);
  for (let step = 0; step < STEPS; step += 1) {
    const when = startAt + step * stepDur + swingOffset(song, step);
    TRACK_ORDER.forEach((id) => {
      if (trackFilter && !trackFilter.includes(id)) return;
      const track = song.tracks[id];
      if (!track || !track.steps[step]) return;
      const note = (song.root || 33) + (track.notes ? track.notes[step] || 0 : 0);
      if (routes && !routes[id]) return;
      trigger(ctx, (routes && routes[id]) || destination, id, track, when, note);
    });
    onStep?.(step, when);
  }
  return STEPS * stepDur;
}

/**
 * Each loaded module chain: source → gain → its effects → destination.
 * Returns per-track inputs plus the live gain and effect handles.
 * A track with no module is absent, so the mixer does not play it.
 */
export function connectWiring(ctx, destination, wiring) {
  const routes = {};
  const gains = [];
  const graphs = [];
  copyWiring(wiring).forEach((slot, index) => {
    const source = sourceById(slot.instrument);
    gains[index] = null;
    graphs[index] = null;
    if (!source) return;
    const gain = ctx.createGain();
    gain.gain.value = slot.gain / 100;
    gains[index] = gain;
    if (slot.fx.length) {
      const graph = buildChain(ctx, slot.fx);
      gain.connect(graph.input);
      graph.output.connect(destination);
      graphs[index] = graph;
    } else {
      gain.connect(destination);
    }
    source.tracks.forEach((id) => {
      routes[id] = gain;
    });
  });
  return { routes, gains, graphs };
}

/**
 * The live loop. A 25 ms tick schedules 120 ms ahead, which is the standard
 * WebAudio lookahead: no drift, no gaps, and a tempo change takes effect on the
 * next step rather than restarting the bar.
 */
export function createTransport(ctx, destination, options = {}) {
  let song = null;
  let timer = null;
  let step = 0;
  let nextTime = 0;
  let running = false;
  const lookahead = 0.12;
  const interval = 25;

  const tick = () => {
    if (!running || !song) return;
    const stepDur = stepDuration(song);
    while (nextTime < ctx.currentTime + lookahead) {
      TRACK_ORDER.forEach((id) => {
        const track = song.tracks[id];
        if (!track || !track.steps[step]) return;
        const note = (song.root || 33) + (track.notes ? track.notes[step] || 0 : 0);
        if (options.routes && !options.routes[id]) return;
        const into = (options.routes && options.routes[id]) || destination;
        trigger(ctx, into, id, track, nextTime + swingOffset(song, step), note);
      });
      options.onStep?.(step);
      step = (step + 1) % STEPS;
      nextTime += stepDur;
    }
  };

  return {
    start(nextSong) {
      song = nextSong;
      step = 0;
      running = true;
      nextTime = ctx.currentTime + 0.06;
      options.onStep?.(0);
      clearInterval(timer);
      timer = setInterval(tick, interval);
      tick();
    },
    stop() {
      running = false;
      clearInterval(timer);
      timer = null;
      options.onStep?.(-1);
    },
    /** Live changes: tempo, swing and every knob take effect on the next tick. */
    setSong(nextSong) {
      song = nextSong;
    },
    get running() {
      return running;
    },
  };
}

/**
 * The master stage every beat goes through, live and offline: headroom, then a
 * limiter, so eight bars of kick, snare, hats and sub never clip the file. The
 * live loop uses it too, which is why what you hear and what you export match.
 */
export function masterBus(ctx) {
  const input = ctx.createGain();
  input.gain.value = MASTER_GAIN;
  const limiter = ctx.createDynamicsCompressor();
  limiter.threshold.value = -4;
  limiter.knee.value = 2;
  limiter.ratio.value = 12;
  limiter.attack.value = 0.002;
  limiter.release.value = 0.12;
  input.connect(limiter);
  return { input, output: limiter };
}

/**
 * Render bars of the loop offline — the same steps, the same voices, the same
 * chain. `tracks` limits the render to some instruments, which is a stem.
 * Without a chain (stems) the file is the instrument alone, ready to re-import.
 */
export async function renderSong(song, chain, options = {}) {
  const bars = Math.max(1, options.bars || 8);
  const sampleRate = options.sampleRate || 44100;
  const withChain = options.withChain !== false;
  const tracks = options.tracks || null;
  const stepDur = stepDuration(song);
  const barDur = stepDur * STEPS;
  const tail = withChain ? 2.5 : 0.6;
  const length = Math.ceil((bars * barDur + tail) * sampleRate);
  const OfflineCtor = window.OfflineAudioContext || window.webkitOfflineAudioContext;
  const ctx = new OfflineCtor(2, length, sampleRate);

  const master = masterBus(ctx);
  const destination = master.input;
  let routes = null;
  if (options.wiring) {
    routes = connectWiring(ctx, destination, options.wiring).routes;
    master.output.connect(ctx.destination);
  } else if (withChain && (chain || []).length) {
    const graph = buildChain(ctx, chain);
    master.output.connect(graph.input);
    graph.output.connect(ctx.destination);
  } else {
    master.output.connect(ctx.destination);
  }
  for (let bar = 0; bar < bars; bar += 1) {
    scheduleBar(ctx, destination, song, bar * barDur, tracks, null, routes);
  }
  return ctx.startRendering();
}

/** Peak and RMS of a render — the proof that it is not silence. */
export function levels(buffer) {
  let peak = 0;
  let sum = 0;
  let count = 0;
  for (let c = 0; c < buffer.numberOfChannels; c += 1) {
    const data = buffer.getChannelData(c);
    for (let i = 0; i < data.length; i += 1) {
      const v = Math.abs(data[i]);
      if (v > peak) peak = v;
      sum += data[i] * data[i];
      count += 1;
    }
  }
  return { peak, rms: count ? Math.sqrt(sum / count) : 0, seconds: buffer.duration };
}

export const GENRE_LIST = GENRES.map((g) => ({
  id: g.id,
  label: GENRE_BY_ID[g.id]?.label || g.id,
  bpm: GENRE_BY_ID[g.id]?.bpm || 120,
  icon: GENRE_BY_ID[g.id]?.icon || '🎛️',
  blurb: GENRE_BY_ID[g.id]?.blurb || '',
}));
