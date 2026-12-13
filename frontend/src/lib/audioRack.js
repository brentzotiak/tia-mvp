/**
 * The Music Studio's audio engine.
 *
 * Every node here is a real WebAudio node: the rack builds
 * `source → enabled effects in order → analyser → destination`, parameter
 * changes are applied to live `AudioParam`s, and Export renders the same chain
 * through an `OfflineAudioContext` into a 16-bit WAV.
 *
 * The effect table is the contract with the canister: `modules/workstations.rs`
 * validates the same ids and clamps the same ranges, so a chain the tab saves is
 * a chain the canister accepts, and one Tia changes by message is one this file
 * can build. Ranges are duplicated there on purpose (the canister cannot import
 * JS); `EFFECT_DEFS` and `VST_EFFECTS` are kept in step by the tests in both.
 */

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, Number.isFinite(v) ? v : lo));

/** id, icon, and the parameter table the UI renders and the canister validates. */
export const EFFECT_DEFS = [
  {
    id: 'reverb',
    name: 'Reverb',
    icon: '🌊',
    blurb: 'Room size and tail',
    params: {
      mix: { min: 0, max: 100, step: 1, default: 50, unit: '%', label: 'Mix' },
      time: { min: 0.1, max: 8, step: 0.1, default: 2, unit: 's', label: 'Length' },
      decay: { min: 0.1, max: 6, step: 0.1, default: 2, unit: '', label: 'Decay' },
    },
  },
  {
    id: 'delay',
    name: 'Delay',
    icon: '⏱️',
    blurb: 'Echo with feedback',
    params: {
      mix: { min: 0, max: 100, step: 1, default: 50, unit: '%', label: 'Mix' },
      time: { min: 0.01, max: 2, step: 0.01, default: 0.5, unit: 's', label: 'Time' },
      feedback: { min: 0, max: 90, step: 1, default: 30, unit: '%', label: 'Feedback' },
    },
  },
  {
    id: 'distortion',
    name: 'Distortion',
    icon: '⚡',
    blurb: 'Waveshaper drive',
    params: {
      amount: { min: 0, max: 100, step: 1, default: 50, unit: '%', label: 'Drive' },
      level: { min: 0, max: 100, step: 1, default: 50, unit: '%', label: 'Level' },
    },
  },
  {
    id: 'eq',
    name: 'EQ',
    icon: '🎚️',
    blurb: 'Low, mid, high',
    params: {
      low: { min: -24, max: 24, step: 0.5, default: 0, unit: 'dB', label: 'Low' },
      mid: { min: -24, max: 24, step: 0.5, default: 0, unit: 'dB', label: 'Mid' },
      high: { min: -24, max: 24, step: 0.5, default: 0, unit: 'dB', label: 'High' },
    },
  },
  {
    id: 'compressor',
    name: 'Compressor',
    icon: '🔨',
    blurb: 'Tame the peaks',
    params: {
      threshold: { min: -60, max: 0, step: 1, default: -24, unit: 'dB', label: 'Threshold' },
      ratio: { min: 1, max: 20, step: 0.5, default: 12, unit: ':1', label: 'Ratio' },
      attack: { min: 0, max: 100, step: 1, default: 3, unit: 'ms', label: 'Attack' },
      release: { min: 10, max: 1000, step: 10, default: 250, unit: 'ms', label: 'Release' },
    },
  },
  {
    id: 'filter',
    name: 'Filter',
    icon: '🔊',
    blurb: 'Low-pass sweep',
    params: {
      frequency: { min: 20, max: 20000, step: 10, default: 1000, unit: 'Hz', label: 'Cutoff' },
      resonance: { min: 0.1, max: 20, step: 0.1, default: 1, unit: 'Q', label: 'Resonance' },
    },
  },
];

export const EFFECT_BY_ID = Object.fromEntries(EFFECT_DEFS.map((d) => [d.id, d]));

/** The starting chain for a template — what "make me a beat" actually loads. */
export const TEMPLATES = [
  {
    id: 'loop',
    name: 'A loop to build on',
    icon: '🔁',
    blurb: 'Filter → compressor → a little room',
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 6000, resonance: 1 } },
      { effect: 'compressor', enabled: true, params: { threshold: -24, ratio: 4, attack: 5, release: 200 } },
      { effect: 'reverb', enabled: true, params: { mix: 18, time: 1.6, decay: 2 } },
    ],
  },
  {
    id: 'vocals',
    name: 'Vocals up front',
    icon: '🎤',
    blurb: 'EQ, compression, short plate',
    chain: [
      { effect: 'eq', enabled: true, params: { low: -3, mid: 2, high: 1.5 } },
      { effect: 'compressor', enabled: true, params: { threshold: -28, ratio: 6, attack: 3, release: 250 } },
      { effect: 'reverb', enabled: true, params: { mix: 22, time: 1.2, decay: 3 } },
    ],
  },
  {
    id: 'lofi',
    name: 'Lo-fi sketch',
    icon: '📼',
    blurb: 'Filter, drive, wobble of an echo',
    chain: [
      { effect: 'filter', enabled: true, params: { frequency: 3200, resonance: 2 } },
      { effect: 'distortion', enabled: true, params: { amount: 18, level: 60 } },
      { effect: 'delay', enabled: true, params: { mix: 24, time: 0.28, feedback: 28 } },
    ],
  },
  {
    id: 'mix',
    name: 'Mastering-ish',
    icon: '🎛️',
    blurb: 'Gentle EQ, glue compression, EQ again',
    chain: [
      { effect: 'eq', enabled: true, params: { low: 2, mid: -1, high: 3 } },
      { effect: 'compressor', enabled: true, params: { threshold: -20, ratio: 2.5, attack: 20, release: 250 } },
      { effect: 'eq', enabled: true, params: { low: 0, mid: 0.5, high: 1 } },
    ],
  },
];

export function defaultParams(effectId) {
  const def = EFFECT_BY_ID[effectId];
  if (!def) return {};
  return Object.fromEntries(Object.entries(def.params).map(([k, p]) => [k, p.default]));
}

/** One effect as a node graph with a single input and output. */
function buildEffect(ctx, node) {
  const id = node.effect;
  const params = { ...defaultParams(id), ...(node.params || {}) };
  const input = ctx.createGain();
  const output = ctx.createGain();
  const cleanup = [];
  const paramsToSet = [];

  if (id === 'reverb') {
    const dry = ctx.createGain();
    const wet = ctx.createGain();
    const convolver = ctx.createConvolver();
    const seconds = clamp(params.time, 0.1, 8);
    const decay = clamp(params.decay, 0.1, 6);
    convolver.buffer = impulseResponse(ctx, seconds, decay);
    input.connect(dry);
    input.connect(convolver);
    convolver.connect(wet);
    dry.connect(output);
    wet.connect(output);
    paramsToSet.push((name, value) => {
      if (name === 'mix') {
        wet.gain.value = clamp(value, 0, 100) / 100;
        dry.gain.value = 1 - clamp(value, 0, 100) / 100;
      } else if (name === 'time' || name === 'decay') {
        convolver.buffer = impulseResponse(
          ctx,
          name === 'time' ? clamp(value, 0.1, 8) : clamp(params.time, 0.1, 8),
          name === 'decay' ? clamp(value, 0.1, 6) : clamp(params.decay, 0.1, 6)
        );
      }
    });
    cleanup.push(() => [dry, wet, convolver].forEach((n) => n.disconnect()));
  } else if (id === 'delay') {
    const dry = ctx.createGain();
    const wet = ctx.createGain();
    const delay = ctx.createDelay(2);
    const feedback = ctx.createGain();
    delay.delayTime.value = clamp(params.time, 0.01, 2);
    feedback.gain.value = clamp(params.feedback, 0, 90) / 100;
    input.connect(dry);
    input.connect(delay);
    delay.connect(feedback);
    feedback.connect(delay);
    delay.connect(wet);
    dry.connect(output);
    wet.connect(output);
    paramsToSet.push((name, value) => {
      if (name === 'mix') {
        wet.gain.value = clamp(value, 0, 100) / 100;
        dry.gain.value = 1 - clamp(value, 0, 100) / 100;
      } else if (name === 'time') {
        delay.delayTime.value = clamp(value, 0.01, 2);
      } else if (name === 'feedback') {
        feedback.gain.value = clamp(value, 0, 90) / 100;
      }
    });
    cleanup.push(() => [dry, wet, delay, feedback].forEach((n) => n.disconnect()));
    paramsToSet.forEach((fn) => fn('mix', params.mix));
  } else if (id === 'distortion') {
    const pre = ctx.createGain();
    const post = ctx.createGain();
    const shaper = ctx.createWaveShaper();
    shaper.oversample = '4x';
    const curve = (amount) => {
      const k = (clamp(amount, 0, 100) / 100) * 120 + 0.01;
      const n = 1024;
      const out = new Float32Array(n);
      for (let i = 0; i < n; i += 1) {
        const x = (i * 2) / n - 1;
        out[i] = ((1 + k) * x) / (1 + k * Math.abs(x));
      }
      return out;
    };
    shaper.curve = curve(params.amount);
    pre.gain.value = 1;
    post.gain.value = clamp(params.level, 0, 100) / 100;
    input.connect(pre);
    pre.connect(shaper);
    shaper.connect(post);
    post.connect(output);
    paramsToSet.push((name, value) => {
      if (name === 'amount') shaper.curve = curve(value);
      else if (name === 'level') post.gain.value = clamp(value, 0, 100) / 100;
    });
    cleanup.push(() => [pre, post, shaper].forEach((n) => n.disconnect()));
  } else if (id === 'eq') {
    const low = ctx.createBiquadFilter();
    low.type = 'lowshelf';
    low.frequency.value = 320;
    const mid = ctx.createBiquadFilter();
    mid.type = 'peaking';
    mid.frequency.value = 1000;
    mid.Q.value = 0.9;
    const high = ctx.createBiquadFilter();
    high.type = 'highshelf';
    high.frequency.value = 3200;
    low.gain.value = clamp(params.low, -24, 24);
    mid.gain.value = clamp(params.mid, -24, 24);
    high.gain.value = clamp(params.high, -24, 24);
    input.connect(low);
    low.connect(mid);
    mid.connect(high);
    high.connect(output);
    paramsToSet.push((name, value) => {
      const v = clamp(value, -24, 24);
      if (name === 'low') low.gain.value = v;
      else if (name === 'mid') mid.gain.value = v;
      else if (name === 'high') high.gain.value = v;
    });
    cleanup.push(() => [low, mid, high].forEach((n) => n.disconnect()));
  } else if (id === 'compressor') {
    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = clamp(params.threshold, -60, 0);
    comp.ratio.value = clamp(params.ratio, 1, 20);
    comp.attack.value = clamp(params.attack, 0, 100) / 1000;
    comp.release.value = clamp(params.release, 10, 1000) / 1000;
    input.connect(comp);
    comp.connect(output);
    paramsToSet.push((name, value) => {
      if (name === 'threshold') comp.threshold.value = clamp(value, -60, 0);
      else if (name === 'ratio') comp.ratio.value = clamp(value, 1, 20);
      else if (name === 'attack') comp.attack.value = clamp(value, 0, 100) / 1000;
      else if (name === 'release') comp.release.value = clamp(value, 10, 1000) / 1000;
    });
    cleanup.push(() => comp.disconnect());
  } else if (id === 'filter') {
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = clamp(params.frequency, 20, 20000);
    filter.Q.value = clamp(params.resonance, 0.1, 20);
    input.connect(filter);
    filter.connect(output);
    paramsToSet.push((name, value) => {
      if (name === 'frequency') filter.frequency.value = clamp(value, 20, 20000);
      else if (name === 'resonance') filter.Q.value = clamp(value, 0.1, 20);
    });
    cleanup.push(() => filter.disconnect());
  } else {
    // Dashed tile, not a silent drop: an id this engine cannot build is passed
    // through dry so the rest of the chain still plays.
    input.connect(output);
  }

  // Set everything once so the node starts where the UI says it is.
  Object.entries(params).forEach(([name, value]) => {
    paramsToSet.forEach((fn) => fn(name, value));
  });

  return {
    id,
    input,
    output,
    setParam(name, value) {
      paramsToSet.forEach((fn) => fn(name, value));
    },
    dispose() {
      cleanup.forEach((fn) => fn());
      input.disconnect();
      output.disconnect();
    },
  };
}

/** A decaying-noise impulse, which is a room as far as a convolver is concerned. */
function impulseResponse(ctx, seconds, decay) {
  const rate = ctx.sampleRate;
  const length = Math.max(1, Math.floor(rate * seconds));
  const buffer = ctx.createBuffer(2, length, rate);
  for (let channel = 0; channel < 2; channel += 1) {
    const data = buffer.getChannelData(channel);
    for (let i = 0; i < length; i += 1) {
      data[i] = (Math.random() * 2 - 1) * (1 - i / length) ** decay;
    }
  }
  return buffer;
}

/**
 * Chain the enabled effects in order. Returns the graph plus a live handle so a
 * slider move is heard while it plays.
 */
export function buildChain(ctx, chain) {
  const input = ctx.createGain();
  const output = ctx.createGain();
  const effects = [];
  let cursor = input;
  (chain || []).forEach((node) => {
    if (!node || node.enabled === false) return;
    const built = buildEffect(ctx, node);
    cursor.connect(built.input);
    cursor = built.output;
    effects.push(built);
  });
  cursor.connect(output);
  return {
    input,
    output,
    effects,
    /** Apply a param change to the Nth built effect (same order as the chain). */
    setParam(index, name, value) {
      if (effects[index]) effects[index].setParam(name, value);
    },
    dispose() {
      effects.forEach((e) => e.dispose());
      input.disconnect();
      output.disconnect();
    },
  };
}

/**
 * Render a source buffer through the chain offline. This is what Export does, so
 * the file and the speakers come from the same graph.
 */
export async function renderOffline(chain, buffer) {
  const sampleRate = buffer.sampleRate || 44100;
  const seconds = Math.max(0.5, buffer.duration);
  const OfflineCtor = window.OfflineAudioContext || window.webkitOfflineAudioContext;
  const ctx = new OfflineCtor(2, Math.ceil(seconds * sampleRate), sampleRate);
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  const graph = buildChain(ctx, chain);
  source.connect(graph.input);
  graph.output.connect(ctx.destination);
  source.start(0);
  return ctx.startRendering();
}

/** 16-bit PCM WAV — the format every player opens. */
export function encodeWav(audioBuffer) {
  const channels = Math.min(2, audioBuffer.numberOfChannels);
  const frames = audioBuffer.length;
  const rate = audioBuffer.sampleRate;
  const bytes = frames * channels * 2;
  const buffer = new ArrayBuffer(44 + bytes);
  const view = new DataView(buffer);
  const write = (offset, text) => {
    for (let i = 0; i < text.length; i += 1) view.setUint8(offset + i, text.charCodeAt(i));
  };
  write(0, 'RIFF');
  view.setUint32(4, 36 + bytes, true);
  write(8, 'WAVE');
  write(12, 'fmt ');
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, channels, true);
  view.setUint32(24, rate, true);
  view.setUint32(28, rate * channels * 2, true);
  view.setUint16(32, channels * 2, true);
  view.setUint16(34, 16, true);
  write(36, 'data');
  view.setUint32(40, bytes, true);

  const data = [];
  for (let c = 0; c < channels; c += 1) data.push(audioBuffer.getChannelData(c));
  let offset = 44;
  for (let i = 0; i < frames; i += 1) {
    for (let c = 0; c < channels; c += 1) {
      const s = Math.max(-1, Math.min(1, data[c][i]));
      view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7fff, true);
      offset += 2;
    }
  }
  return new Blob([view], { type: 'audio/wav' });
}

/** A two-second A-minor arpeggio, so Export has something to render before a file. */
export function makeTestBuffer(ctx, seconds = 2) {
  const rate = ctx.sampleRate;
  const buffer = ctx.createBuffer(1, Math.floor(rate * seconds), rate);
  const data = buffer.getChannelData(0);
  const notes = [220, 261.63, 329.63, 440];
  const per = Math.floor(rate * (seconds / notes.length));
  for (let n = 0; n < notes.length; n += 1) {
    for (let i = 0; i < per; i += 1) {
      const idx = n * per + i;
      if (idx >= data.length) break;
      const env = Math.min(1, i / (rate * 0.01)) * (1 - i / per) ** 0.6;
      data[idx] = Math.sin((2 * Math.PI * notes[n] * i) / rate) * 0.35 * env;
    }
  }
  return buffer;
}

/**
 * The four synths the rack lists as sources (not effects): each returns a node
 * that plays a short phrase into `destination` and stops itself.
 */
export function playSynth(ctx, id, destination, params = {}) {
  const now = ctx.currentTime;
  const gain = ctx.createGain();
  gain.gain.value = clamp(params.volume ?? 50, 0, 100) / 100;
  gain.connect(destination);
  const stopAfter = 1.6;
  const oscillators = [];

  const note = (type, freq, start, length, detune = 0) => {
    const osc = ctx.createOscillator();
    osc.type = type;
    osc.frequency.value = freq;
    osc.detune.value = detune;
    const env = ctx.createGain();
    env.gain.setValueAtTime(0.0001, start);
    env.gain.exponentialRampToValueAtTime(0.5, start + 0.01);
    env.gain.exponentialRampToValueAtTime(0.0001, start + length);
    osc.connect(env);
    env.connect(gain);
    osc.start(start);
    osc.stop(start + length + 0.02);
    oscillators.push(osc);
    return env;
  };

  if (id === 'fm-synth') {
    const notes = [440, 523.25, 659.25];
    notes.forEach((f, i) => {
      const carrier = ctx.createOscillator();
      const modulator = ctx.createOscillator();
      const modGain = ctx.createGain();
      const env = ctx.createGain();
      carrier.frequency.value = f;
      modulator.frequency.value = f / 2;
      modGain.gain.value = f * clamp(params.modIndex ?? 10, 0, 50) / 2;
      const start = now + i * 0.35;
      modulator.connect(modGain);
      modGain.connect(carrier.frequency);
      carrier.connect(env);
      env.connect(gain);
      env.gain.setValueAtTime(0.0001, start);
      env.gain.exponentialRampToValueAtTime(0.4, start + 0.01);
      env.gain.exponentialRampToValueAtTime(0.0001, start + 0.8);
      carrier.start(start);
      modulator.start(start);
      carrier.stop(start + 0.85);
      modulator.stop(start + 0.85);
      oscillators.push(carrier, modulator);
    });
  } else if (id === 'bass-synth') {
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = clamp(params.filter ?? 500, 40, 4000);
    filter.Q.value = clamp(params.resonance ?? 8, 0.1, 20);
    filter.connect(gain);
    [55, 55, 73.42, 82.41].forEach((f, i) => {
      note('sawtooth', f, now + i * 0.4, 0.36);
      oscillators[oscillators.length - 1].disconnect();
      oscillators[oscillators.length - 1].connect(filter);
    });
  } else if (id === 'modular') {
    // Two detuned oscillators through a filter with an LFO on the cutoff.
    const filter = ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = clamp(params.vcf ?? 1000, 60, 12000);
    filter.Q.value = 6;
    filter.connect(gain);
    const lfo = ctx.createOscillator();
    const lfoGain = ctx.createGain();
    lfo.frequency.value = clamp(params.lfo ?? 2, 0.1, 12);
    lfoGain.gain.value = 400;
    lfo.connect(lfoGain);
    lfoGain.connect(filter.frequency);
    lfo.start(now);
    lfo.stop(now + stopAfter);
    oscillators.push(lfo);
    [110, 110.4].forEach((f, i) => {
      const osc = ctx.createOscillator();
      osc.type = 'sawtooth';
      osc.frequency.value = f;
      const env = ctx.createGain();
      env.gain.setValueAtTime(0.0001, now);
      env.gain.exponentialRampToValueAtTime(0.25, now + 0.05);
      env.gain.exponentialRampToValueAtTime(0.0001, now + 1.4);
      osc.connect(env);
      env.connect(filter);
      osc.start(now + i * 0.01);
      osc.stop(now + 1.5);
      oscillators.push(osc);
    });
  } else {
    // osc-synth: a plain arpeggio, the default pad.
    [261.63, 329.63, 392, 523.25].forEach((f, i) => {
      note('sawtooth', f, now + i * 0.3, 0.28);
    });
  }

  return {
    stop() {
      oscillators.forEach((o) => {
        try {
          o.stop();
        } catch (e) {
          /* already stopped */
        }
      });
      gain.disconnect();
    },
    endsAt: now + stopAfter,
  };
}

export const SYNTHS = [
  { id: 'osc-synth', name: 'Oscillator', icon: '🎹' },
  { id: 'fm-synth', name: 'FM', icon: '🎛️' },
  { id: 'modular', name: 'Modular', icon: '🔌' },
  { id: 'bass-synth', name: 'Bass', icon: '🔊' },
];
