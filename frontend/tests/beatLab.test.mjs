/**
 * The beat engine, held to its promises.
 *
 * `npm test` (node --test). These are the things the UI and the export rely on:
 * four-plus genres that actually differ, a pattern that is sixteen steps per
 * track, seeds that reproduce and vary, and the patch language stacking follow-ups
 * on the current song instead of resetting it.
 *
 * The canister parses the sentence and emits the `beat:v1;…` command; these tests
 * feed it the exact strings it emits for Brent's own sentences.
 */

import { test } from 'node:test';
import assert from 'node:assert/strict';

import vocab from '../src/lib/beatVocabulary.json' with { type: 'json' };
import {
  GENRES,
  GENRE_LIST,
  STEPS,
  TRACK_ORDER,
  applyPatch,
  chainFor,
  emptySong,
  generateSong,
  rng,
  toBeatCommand,
  FREE_VST_EFFECTS,
  MAX_WIRING_CHAINS,
  addWiringEffect,
  applyTiaToSlot,
  assignInstrument,
  emptyWiring,
  moduleRequest,
  removeWiringEffect,
  setTrackVoice,
  sourceById,
  visibleEffects,
} from '../src/lib/beatLab.js';

const HIS = 'beat:v1;genre=drum-and-bass;inst=bass;adj=filthy:1,saturated:1';

test('every genre in the shared vocabulary has a kit, and every kit a genre', () => {
  const vocabIds = vocab.genres.map((g) => g.id).sort();
  const kitIds = GENRES.map((g) => g.id).sort();
  assert.deepEqual(kitIds, vocabIds);
  GENRE_LIST.forEach((g) => {
    assert.ok(g.label && g.label !== g.id, `${g.id} has a label`);
    assert.ok(g.bpm >= 40 && g.bpm <= 220, `${g.id} tempo`);
  });
});

test('every pattern is sixteen steps on every track', () => {
  GENRE_LIST.forEach(({ id }) => {
    const song = generateSong(id, 11);
    TRACK_ORDER.forEach((track) => {
      assert.equal(song.tracks[track].steps.length, STEPS, `${id}/${track} steps`);
      assert.ok(song.tracks[track].steps.every((s) => s === 0 || s === 1), `${id}/${track} hits`);
      if (song.tracks[track].notes) {
        assert.equal(song.tracks[track].notes.length, STEPS, `${id}/${track} notes`);
      }
    });
  });
});

test('the same seed reproduces a song, different seeds vary it', () => {
  const a = generateSong('drum-and-bass', 4242);
  const b = generateSong('drum-and-bass', 4242);
  assert.equal(JSON.stringify(a), JSON.stringify(b));

  const patterns = new Set();
  for (let seed = 1; seed <= 12; seed += 1) {
    const song = generateSong('drum-and-bass', seed);
    patterns.add(song.tracks.hat.steps.join('') + song.tracks.kick.steps.join('') + song.tracks.bass.notes.join(','));
  }
  assert.ok(patterns.size > 1, 'twelve seeds give more than one variation');
});

test('rng is seedable and stays in [0,1)', () => {
  const one = rng(9);
  const two = rng(9);
  for (let i = 0; i < 50; i += 1) {
    const v = one();
    assert.equal(v, two());
    assert.ok(v >= 0 && v < 1);
  }
});

test('the genres do not sound the same', () => {
  const at = (id) => generateSong(id, 3);
  const dnb = at('drum-and-bass');
  const trap = at('trap');
  const house = at('house');
  const downtempo = at('downtempo');

  assert.equal(dnb.tempo, 174);
  assert.equal(trap.tempo, 140);
  assert.equal(house.tempo, 124);
  assert.equal(downtempo.tempo, 88);

  // house: four on the floor
  [0, 4, 8, 12].forEach((step) => assert.equal(house.tracks.kick.steps[step], 1));
  // dnb: the second kick lands late — the broken two-step
  assert.equal(dnb.tracks.kick.steps[0], 1);
  assert.equal(dnb.tracks.kick.steps[10], 1);
  assert.equal(dnb.tracks.kick.steps[4], 0);
  // trap: rolling sixteenth hats
});

test('trap hats roll through the bar and dnb hats ride the eighths', () => {
  const trap = generateSong('trap', 3);
  assert.equal(trap.tracks.hat.steps.reduce((a, b) => a + b, 0), 16);
  const dnb = generateSong('drum-and-bass', 3);
  assert.ok(dnb.tracks.hat.steps.reduce((a, b) => a + b, 0) <= 10);
});

test('every pair of genres differs in pattern or tempo', () => {
  const songs = GENRE_LIST.map((g) => generateSong(g.id, 5));
  for (let i = 0; i < songs.length; i += 1) {
    for (let j = i + 1; j < songs.length; j += 1) {
      const a = songs[i];
      const b = songs[j];
      const samePattern = TRACK_ORDER.every(
        (t) => a.tracks[t].steps.join('') === b.tracks[t].steps.join('')
      );
      assert.ok(a.tempo !== b.tempo || !samePattern, `${a.genre} vs ${b.genre}`);
    }
  }
});

test('his sentence: a dnb kit, a filthy bassline, a chain with space in it', () => {
  const { song, chain, said } = applyPatch({ song: emptySong(), chain: [] }, HIS);
  assert.equal(song.genre, 'drum-and-bass');
  assert.equal(song.tempo, 174);
  assert.equal(song.focus, 'bass');
  assert.equal(song.tracks.bass.steps[0], 1);
  // 22 from the kit + 22 filthy + 16 saturated
  assert.equal(song.tracks.bass.drive, 60);
  assert.ok(song.tracks.bass.tone > 38, 'the low-pass opened');
  assert.ok(chain.some((n) => n.effect === 'reverb'));
  assert.ok(chain.length >= 3);
  assert.match(said, /174/);
});

test('follow-ups stack on the current song instead of resetting it', () => {
  let state = { song: emptySong(), chain: [] };
  state = applyPatch(state, HIS);
  const drive = state.song.tracks.bass.drive;
  const tempo = state.song.tempo;

  // "more filthy"
  state = applyPatch(state, 'beat:v1;adj=filthy:2');
  assert.equal(state.song.genre, 'drum-and-bass', 'still drum & bass');
  assert.equal(state.song.tempo, tempo, 'tempo untouched');
  assert.ok(state.song.tracks.bass.drive > drive, 'drive pushed up');

  // "slower"
  state = applyPatch(state, 'beat:v1;tempopct=0.94');
  assert.equal(state.song.tempo, 164);
  assert.equal(state.song.genre, 'drum-and-bass');
  assert.ok(state.song.tracks.bass.steps[0] === 1, 'the pattern survived');

  // "less reverb"
  const before = state.chain.find((n) => n.effect === 'reverb').params.mix;
  state = applyPatch(state, 'beat:v1;adj=dry:2');
  const after = state.chain.find((n) => n.effect === 'reverb').params.mix;
  assert.ok(after < before, 'reverb pulled back');

  // "make it a trap beat" — a new kit, and its own tempo
  state = applyPatch(state, 'beat:v1;genre=trap;inst=drums');
  assert.equal(state.song.genre, 'trap');
  assert.equal(state.song.tempo, 140);
});

test('more hats adds steps, less hats takes them away', () => {
  let state = { song: generateSong('house', 2), chain: [] };
  const start = state.song.tracks.hat.steps.reduce((a, b) => a + b, 0);
  state = applyPatch(state, 'beat:v1;inst=hat;density=1');
  const more = state.song.tracks.hat.steps.reduce((a, b) => a + b, 0);
  assert.equal(more, start + 1);
  state = applyPatch(state, 'beat:v1;inst=hat;density=-1');
  const fewer = state.song.tracks.hat.steps.reduce((a, b) => a + b, 0);
  assert.equal(fewer, start);
});

test('an instrument-scoped adjective leaves the other tracks alone', () => {
  const base = generateSong('trap', 8);
  const { song } = applyPatch({ song: base, chain: [] }, 'beat:v1;inst=kick;adj=hard:1');
  assert.ok(song.tracks.kick.drive > base.tracks.kick.drive);
  assert.equal(song.tracks.hat.drive, base.tracks.hat.drive);
  assert.equal(song.tracks.bass.drive, base.tracks.bass.drive);
});

test('no parameter can leave its range, however hard she is pushed', () => {
  let state = { song: generateSong('techno', 4), chain: [] };
  for (let i = 0; i < 8; i += 1) state = applyPatch(state, 'beat:v1;adj=filthy:2');
  for (let i = 0; i < 8; i += 1) state = applyPatch(state, 'beat:v1;adj=clean:2;tempopct=0.7');
  TRACK_ORDER.forEach((t) => {
    const track = state.song.tracks[t];
    ['volume', 'tune', 'decay', 'tone', 'drive'].forEach((p) => {
      assert.ok(track[p] >= 0 && track[p] <= 100, `${t}.${p}=${track[p]}`);
    });
  });
  assert.ok(state.song.tempo >= 40 && state.song.tempo <= 220);
});

test('a command that is not a beat command changes nothing', () => {
  const song = generateSong('house', 1);
  const { song: after, said } = applyPatch({ song, chain: [] }, 'vst:add:reverb:40');
  assert.equal(JSON.stringify(after), JSON.stringify(song));
  assert.match(said, /not a beat command/);
});

test('a genre with no chain still builds a usable kit', () => {
  assert.deepEqual(chainFor('nonsense'), []);
  const { song } = applyPatch({ song: emptySong(), chain: [] }, 'beat:v1;genre=nonsense');
  assert.equal(song.genre, 'empty');
});

test('a sentence becomes the command the studio applies', () => {
  assert.equal(toBeatCommand('more filthy'), 'beat:v1;adj=filthy:2');
  assert.equal(toBeatCommand('slower'), 'beat:v1;tempopct=0.94');
  assert.equal(toBeatCommand('more hats'), 'beat:v1;inst=hat;density=1');
  assert.equal(toBeatCommand('make it a trap beat'), 'beat:v1;genre=trap;inst=drums');
  assert.equal(
    toBeatCommand('make a filthy trap bassline, bpm 150'),
    'beat:v1;genre=trap;inst=bass;adj=filthy:1;tempo=150',
  );
  assert.equal(toBeatCommand('what time is my dentist appointment'), null);
});

test('chains start empty, drums are one module, and Tia cannot load a preset', () => {
  const blank = emptyWiring();
  assert.equal(blank.length, MAX_WIRING_CHAINS);
  blank.forEach((slot) => {
    assert.equal(slot.instrument, null);
    assert.deepEqual(slot.fx, []);
  });
  assert.deepEqual(sourceById('drums').tracks, ['kick', 'snare', 'hat']);
  assert.deepEqual(sourceById('modular').tracks, ['lead']);

  let wiring = assignInstrument(blank, 0, 'modular');
  wiring = assignInstrument(wiring, 1, 'modular');
  assert.equal(wiring[0].instrument, null);
  assert.equal(wiring[1].instrument, 'modular');
  assert.equal(assignInstrument(wiring, 2, 'kick')[2].instrument, null);

  wiring = assignInstrument(emptyWiring(), 0, 'drums');
  FREE_VST_EFFECTS.forEach((plugin) => {
    wiring = addWiringEffect(wiring, 0, plugin.id);
  });
  assert.equal(wiring[0].fx.length, 3);
  wiring = addWiringEffect(wiring, 0, 'dirt');
  assert.equal(wiring[0].fx.length, 3);
  wiring = removeWiringEffect(wiring, 0, 0);
  assert.equal(wiring[0].fx[0].effect, 'reverb');

  const kept = applyTiaToSlot(wiring[0].fx, chainFor('trap'));
  assert.deepEqual(kept.map((node) => node.effect), wiring[0].fx.map((node) => node.effect));
  assert.deepEqual(moduleRequest('hook up the modular synth'), { instrument: 'modular', effect: null });
  assert.deepEqual(moduleRequest('add dirt'), { instrument: null, effect: 'dirt' });
  assert.equal(moduleRequest('more filthy'), null);
});

test('a generator shows at most three chained effects', () => {
  GENRE_LIST.forEach(({ id }) => {
    const shown = visibleEffects(chainFor(id));
    assert.ok(shown.length >= 1 && shown.length <= 3, id);
  });
  assert.ok(chainFor('lo-fi').length > 3);
  assert.equal(visibleEffects(chainFor('lo-fi')).length, 3);
  assert.equal(visibleEffects(chainFor('lo-fi'))[0].effect, chainFor('lo-fi')[0].effect);
});

test('emptySong is playable and silent', () => {
  const song = emptySong();
  TRACK_ORDER.forEach((t) => {
    assert.equal(song.tracks[t].steps.reduce((a, b) => a + b, 0), 0);
  });
  assert.equal(song.tempo, 120);
});

test('setTrackVoice edits kit knobs and leaves other tracks alone', () => {
  const song = generateSong('trap', 3);
  const snareBefore = song.tracks.snare.volume;
  const next = setTrackVoice(song, 'kick', 'decay', 12);
  assert.equal(next.tracks.kick.decay, 12);
  assert.equal(next.tracks.snare.volume, snareBefore);
  assert.equal(setTrackVoice(song, 'kick', 'nope', 50), song);
  assert.equal(setTrackVoice(song, 'missing', 'volume', 10), song);
});
