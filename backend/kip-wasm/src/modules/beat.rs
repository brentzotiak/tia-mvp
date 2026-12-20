//! Beats — the patch language Tia understands, and the song the studio plays.
//!
//! Brent's ask (2026-12-13): "you just tell her genre or settings and she dials it
//! in.. Like make a saturated filthy synth bassline with some dope drum and bass
//! beats." So this is not a handful of fixed commands; it is a small language of
//! three parts, applied together:
//!
//! 1. **genre** — drum & bass, downtempo, trap, house, lo-fi, techno. Sets tempo,
//!    groove and kit feel.
//! 2. **instrument** — kick, snare, hats, bassline, lead, or all the drums. Says
//!    which tracks the adjectives land on.
//! 3. **adjectives** — filthy, warm, dark, wide, punchy, harder, softer, faster,
//!    slower, bigger, more hats … each one a row in a table, not a special case.
//!
//! The *words* live in one shared file, `frontend/src/lib/beatVocabulary.json`,
//! included here at compile time and read by the tab (`beatLab.js`) for its
//! labels — so the canister and the browser cannot disagree about what "filthy"
//! is called or which genre "jungle" means.
//!
//! What this module does NOT do is make the sound. The pattern, the voices and the
//! numbers behind each adjective live in the tab, where WebAudio is. So a patch is
//! *parked* here (`beat:pending:<principal>`) and the Music Studio applies and
//! saves it — on the panel message that produced it, or within a few seconds while
//! it is open. Her reply is written from the patch, and the studio prints the
//! resulting values, so the numbers you see are always the ones that were set.

use super::store;
use super::workstations;
use serde_json::Value;

/// The vocabulary file, compiled in. One table, two readers.
pub const VOCABULARY: &str = include_str!("../../../../frontend/src/lib/beatVocabulary.json");

static VOCAB: std::sync::OnceLock<Value> = std::sync::OnceLock::new();

pub fn vocabulary() -> Value {
    VOCAB
        .get_or_init(|| serde_json::from_str(VOCABULARY).unwrap_or_else(|_| serde_json::json!({})))
        .clone()
}

/// One parsed sentence.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    pub genre: Option<String>,
    /// kick | snare | hat | bass | lead | drums
    pub instrument: Option<String>,
    /// (adjective id, weight). Weight 2 for "more filthy", -1 for "less filthy".
    pub adjectives: Vec<(String, i32)>,
    /// Absolute BPM, when the sentence names a number.
    pub tempo: Option<i32>,
    /// Multiplier on the current tempo, for "slower" / "faster".
    pub tempo_pct: Option<f64>,
    /// "more hats" / "less hats" — step density on the instrument's tracks.
    pub density: i32,
    /// True when nothing in the sentence is a music noun — a follow-up like
    /// "slower" that only means something on the open Music Studio.
    pub bare: bool,
}

impl Patch {
    pub fn is_empty(&self) -> bool {
        self.genre.is_none()
            && self.instrument.is_none()
            && self.adjectives.is_empty()
            && self.tempo.is_none()
            && self.tempo_pct.is_none()
            && self.density == 0
    }

    /// The command string the Music Studio applies. Stable and one-line so it can
    /// be logged, tested and quoted:
    /// `beat:v1;genre=trap;inst=bass;adj=filthy:2,saturated:1;tempo=150;density=1`
    pub fn command(&self) -> String {
        let mut parts = vec!["beat:v1".to_string()];
        if let Some(g) = &self.genre {
            parts.push(format!("genre={g}"));
        }
        if let Some(i) = &self.instrument {
            parts.push(format!("inst={i}"));
        }
        if !self.adjectives.is_empty() {
            let list = self
                .adjectives
                .iter()
                .map(|(id, w)| format!("{id}:{w}"))
                .collect::<Vec<_>>()
                .join(",");
            parts.push(format!("adj={list}"));
        }
        if let Some(t) = self.tempo {
            parts.push(format!("tempo={t}"));
        }
        if let Some(p) = self.tempo_pct {
            parts.push(format!("tempopct={p}"));
        }
        if self.density != 0 {
            parts.push(format!("density={}", self.density));
        }
        parts.join(";")
    }
}

// ---------------------------------------------------------------------------
// Tokenising
// ---------------------------------------------------------------------------

/// Lowercase words, with `&` read as "and" and punctuation as a separator, so
/// "d&b", "DnB!" and "drum & bass" all tokenise the way a person meant them.
pub fn tokens(text: &str) -> Vec<String> {
    let lowered = text.to_lowercase().replace('&', " and ");
    lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect()
}

/// Where a cue phrase sits in the token list, if it sits there at all.
fn find_phrase(tokens: &[String], cue: &str) -> Option<(usize, usize)> {
    let cue_tokens = self::tokens(cue);
    if cue_tokens.is_empty() || cue_tokens.len() > tokens.len() {
        return None;
    }
    let mut i = 0;
    while i + cue_tokens.len() <= tokens.len() {
        if tokens[i..i + cue_tokens.len()] == cue_tokens[..] {
            return Some((i, i + cue_tokens.len()));
        }
        i += 1;
    }
    None
}

fn touches(tokens: &[String], cue: &str) -> bool {
    find_phrase(tokens, cue).is_some()
}

/// The one thing in `text` a person is talking about, if anything: the earliest
/// cue wins, so "a filthy bassline with some drum and bass beats" is a bassline.
fn earliest<'a>(tokens: &[String], items: &'a [Value]) -> Option<(&'a Value, usize, usize)> {
    let mut best: Option<(&Value, usize, usize)> = None;
    for item in items {
        for cue in item.get("cues").and_then(|c| c.as_array()).into_iter().flatten() {
            let Some(cue) = cue.as_str() else { continue };
            if let Some((start, end)) = find_phrase(tokens, cue) {
                let better = match best {
                    None => true,
                    Some((_, s, e)) => start < s || (start == s && (end - start) > (e - s)),
                };
                if better {
                    best = Some((item, start, end));
                }
            }
        }
    }
    best
}

const MUSIC_NOUNS: &[&str] = &[
    "beat", "beats", "track", "song", "loop", "music", "bass", "bassline", "drum", "drums",
    "synth", "tempo", "bpm", "groove", "tune", "tunes", "kick", "snare", "hats", "pattern",
    "genre", "instrumental", "riff", "jam", "kit", "grid",
];

/// Words that mean "push it further" / "pull it back" when they sit in front of an
/// adjective, and a density change when they stand on their own in front of an
/// instrument ("more hats").
fn modifier(token: &str) -> i32 {
    match token {
        "more" | "really" | "super" | "very" | "extra" | "even" | "mad" | "properly" => 2,
        "less" | "fewer" | "sparser" | "no" | "without" => -1,
        _ => 0,
    }
}

/// The integer a sentence says next to "bpm"/"tempo", or just bare ("at 174").
fn bpm_in(tokens: &[String]) -> Option<i32> {
    for (i, tok) in tokens.iter().enumerate() {
        if tok == "bpm" || tok == "tempo" {
            // "bpm 174", "tempo to 150", "174 bpm"
            for window in [i + 1, i + 2, i.saturating_sub(1)] {
                if let Some(v) = tokens.get(window).and_then(|t| t.parse::<i32>().ok()) {
                    if (40..=220).contains(&v) {
                        return Some(v);
                    }
                }
            }
        }
    }
    // "at 174", "around 90"
    for window in tokens.windows(2) {
        if matches!(window[0].as_str(), "at" | "around" | "about" | "to") {
            if let Ok(v) = window[1].parse::<i32>() {
                if (40..=220).contains(&v) {
                    return Some(v);
                }
            }
        }
    }
    None
}

/// Parse one sentence into a patch. `None` when it is not about a beat at all.
pub fn parse(text: &str) -> Option<Patch> {
    // Rack commands own the turn. "set reverb decay" / "add delay" must not
    // become adjective patches because old cues used the same strip names.
    if workstations::command_from_text(text).is_some() {
        return None;
    }

    let vocab = vocabulary();
    let empty = Vec::new();
    let genres = vocab.get("genres").and_then(|v| v.as_array()).unwrap_or(&empty);
    let instruments = vocab.get("instruments").and_then(|v| v.as_array()).unwrap_or(&empty);
    let adjectives = vocab.get("adjectives").and_then(|v| v.as_array()).unwrap_or(&empty);

    let tokens = tokens(text);
    if tokens.is_empty() {
        return None;
    }

    let mut patch = Patch::default();

    // 1. Genre — the longest cue wins ("drum and bass" beats "bass").
    if let Some((genre, _, _)) = earliest(&tokens, genres) {
        patch.genre = genre.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
    }

    // 2. Instrument — the earliest cue, skipping words that were part of the
    //    genre phrase ("bass" inside "drum and bass" is not the bassline).
    let genre_span = patch
        .genre
        .as_ref()
        .and_then(|id| genres.iter().find(|g| g.get("id").and_then(|v| v.as_str()) == Some(id)))
        .and_then(|g| {
            g.get("cues").and_then(|c| c.as_array()).into_iter().flatten()
                .filter_map(|c| c.as_str())
                .filter_map(|c| find_phrase(&tokens, c))
                .min_by_key(|(s, e)| (*s, std::cmp::Reverse(*e)))
        });
    if let Some((inst, start, _)) = earliest(&tokens, instruments) {
        let inside_genre = genre_span.map(|(gs, ge)| start >= gs && start < ge).unwrap_or(false);
        if !inside_genre {
            patch.instrument = inst.get("id").and_then(|v| v.as_str()).map(|s| s.to_string());
        }
    }

    // 3. Adjectives, with their weight from the word in front of them.
    let mut used: Vec<(usize, usize)> = Vec::new();
    for adj in adjectives {
        let id = adj.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let Some(cues) = adj.get("cues").and_then(|v| v.as_array()) else { continue };
        for cue in cues.iter().filter_map(|c| c.as_str()) {
            let Some((start, end)) = find_phrase(&tokens, cue) else { continue };
            if used.iter().any(|(s, e)| start < *e && end > *s) {
                continue;
            }
            let weight = start
                .checked_sub(1)
                .and_then(|i| tokens.get(i))
                .map(|t| modifier(t))
                .filter(|w| *w != 0)
                .unwrap_or(1);
            if adj.get("tempo_pct").and_then(|v| v.as_f64()).is_some() {
                let pct = adj["tempo_pct"].as_f64().unwrap_or(1.0);
                patch.tempo_pct = Some(if weight < 0 { 2.0 - pct } else { pct });
            } else if weight < 0 && id != "dry" && id != "soft" {
                // "less filthy" pulls the same knobs back the other way; the tab
                // applies a negative weight, so nothing is invented here.
                patch.adjectives.push((id.to_string(), -1));
            } else {
                patch.adjectives.push((id.to_string(), weight.max(1)));
            }
            used.push((start, end));
            break;
        }
    }

    // 4. Tempo: an explicit number beats a relative nudge.
    if let Some(bpm) = bpm_in(&tokens) {
        patch.tempo = Some(bpm);
        patch.tempo_pct = None;
    }

    // 5. Density: "more hats", "less hats" — a modifier that was not used as an
    //    adjective weight, pointing at an instrument.
    for (i, tok) in tokens.iter().enumerate() {
        if modifier(tok) == 0 {
            continue;
        }
        if used.iter().any(|(s, _)| *s == i + 1) || used.iter().any(|(s, e)| i >= *s && i < *e) {
            continue;
        }
        if patch.instrument.is_some() {
            patch.density += if modifier(tok) > 0 { 1 } else { -1 };
        }
    }
    if patch.density > 3 {
        patch.density = 3;
    }
    if patch.density < -3 {
        patch.density = -3;
    }

    patch.bare = !MUSIC_NOUNS.iter().any(|n| tokens.iter().any(|t| t == n));

    if patch.is_empty() {
        return None;
    }
    Some(patch)
}

// ---------------------------------------------------------------------------
// What she says back, and the patch she parks for the studio
// ---------------------------------------------------------------------------

fn genre_entry(id: &str) -> Option<Value> {
    let vocab = vocabulary();
    vocab
        .get("genres")?
        .as_array()?
        .iter()
        .find(|g| g.get("id").and_then(|v| v.as_str()) == Some(id))
        .cloned()
}

fn label_of(kind: &str, id: &str) -> String {
    let vocab = vocabulary();
    let list = vocab.get(kind).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    list.iter()
        .find(|g| g.get("id").and_then(|v| v.as_str()) == Some(id))
        .and_then(|g| g.get("label").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .unwrap_or_else(|| id.replace('-', " "))
}

/// The tempo the patch will leave the song at: the genre's own, an explicit
/// number, or the current tempo nudged. Used only for her one-line reply — the
/// studio still computes what it applies.
pub fn projected_tempo(patch: &Patch, current: i64) -> i64 {
    let base = match &patch.genre {
        Some(g) => genre_entry(g).and_then(|e| e.get("bpm").and_then(|v| v.as_i64())).unwrap_or(current),
        None => current,
    } as f64;
    let with_pct = patch.tempo_pct.map(|p| base * p).unwrap_or(base);
    let final_tempo = patch.tempo.map(|t| t as f64).unwrap_or(with_pct);
    final_tempo.round().clamp(40.0, 220.0) as i64
}

fn unknown_adjective(tokens: &[String]) -> Option<String> {
    // "make it fluffy", "sounds like paper" — an adjective slot holding a word we
    // do not know. Only this shape triggers the menu, so ordinary sentences don't.
    let markers = ["make", "sound", "sounds", "soundin", "bit", "really"];
    for (i, tok) in tokens.iter().enumerate() {
        let Some(word) = tokens.get(i + 1) else { continue };
        let near_marker = i
            .checked_sub(1)
            .and_then(|j| tokens.get(j))
            .map(|t| markers.contains(&t.as_str()))
            .unwrap_or(false);
        if tok == "it" && near_marker && word.len() > 3 {
            return Some(word.clone());
        }
        if (tok == "sounds" || tok == "sound") && word.len() > 3 {
            return Some(word.clone());
        }
    }
    None
}

fn describe(patch: &Patch, tempo: i64, current_genre: &str, focus: &str) -> String {
    let positive: Vec<String> = patch
        .adjectives
        .iter()
        .filter(|(_, w)| *w > 0)
        .map(|(id, _)| label_of("adjectives", id))
        .collect();
    // ARC r15: "less filthy" used to reply ". 💙" because negatives were dropped.
    let negative: Vec<String> = patch
        .adjectives
        .iter()
        .filter(|(_, w)| *w < 0)
        .map(|(id, _)| label_of("adjectives", id))
        .collect();
    // Which instrument the words are about: this sentence's, or the one the last
    // patch left in front ("more filthy" straight after a bassline is about the
    // bassline).
    let instrument = patch
        .instrument
        .clone()
        .or_else(|| if focus.is_empty() { None } else { Some(focus.to_string()) });
    let inst_label = |id: &Option<String>| match id {
        Some(i) => label_of("instruments", i),
        None => "kit".to_string(),
    };

    let mut out = String::new();
    let mut push = false;

    match &patch.genre {
        Some(g) => {
            out.push_str(&format!("{} at {tempo}", label_of("genres", g)));
            if !positive.is_empty() {
                out.push_str(&format!(", {} {} on top", positive.join(" "), inst_label(&instrument)));
                push = true;
            } else if !negative.is_empty() {
                out.push_str(&format!(
                    ", less {} {}",
                    negative.join(" "),
                    inst_label(&instrument)
                ));
            } else if patch.density != 0 {
                out.push_str(&format!(", {}", if patch.density > 0 { "more" } else { "fewer" }));
                out.push_str(&format!(" {}", inst_label(&instrument)));
            } else {
                let blurb = genre_entry(g)
                    .and_then(|e| e.get("blurb").and_then(|v| v.as_str()).map(|s| s.to_string()))
                    .unwrap_or_default();
                if !blurb.is_empty() {
                    let mut chars = blurb.chars();
                    let blurb = match chars.next() {
                        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
                        None => blurb,
                    };
                    out.push_str(&format!(" — {blurb}"));
                }
            }
            out.push_str(". ");
        }
        None => {
            // An exact tempo she can name. A relative one ("slower") she only
            // names in words: the studio prints the number it actually set, so
            // there is never a figure here that the tab disagrees with.
            if patch.tempo.is_some() {
                out.push_str(&format!("{tempo} BPM"));
            } else if let Some(pct) = patch.tempo_pct {
                out.push_str(if pct < 1.0 { "Slower" } else { "Faster" });
            }
            if !positive.is_empty() {
                let joiner = if out.is_empty() { "" } else { " — " };
                out.push_str(&format!("{joiner}{} {}", positive.join(", "), inst_label(&instrument)));
                push = true;
            } else if !negative.is_empty() {
                let joiner = if out.is_empty() { "" } else { " — " };
                out.push_str(&format!(
                    "{joiner}less {} {}",
                    negative.join(", "),
                    inst_label(&instrument)
                ));
            }
            if patch.density != 0 {
                let joiner = if out.is_empty() { "" } else { " — " };
                out.push_str(&format!(
                    "{joiner}{} {}",
                    if patch.density > 0 { "more" } else { "fewer" },
                    inst_label(&instrument)
                ));
            }
            out.push_str(". ");
        }
    }

    if push {
        out.push_str("Say \"more\" to push it. ");
    } else if patch.genre.as_deref() == Some(current_genre) {
        out.push_str("Fresh variation. ");
    }
    out.push_str("💙");
    let mut chars = out.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => out,
    }
}

// ---------------------------------------------------------------------------
// Parking the patch for the studio
// ---------------------------------------------------------------------------

fn pending_key(principal: &str) -> String {
    format!("beat:pending:{principal}")
}

/// Store the patch the studio should apply, and say what it is. `at` lets the tab
/// tell a new patch from one it already applied.
pub fn park(principal: &str, patch: &Patch) -> Result<String, String> {
    let current = workstations::vst_state(principal);
    let current_tempo = current
        .get("song")
        .and_then(|s| s.get("tempo"))
        .and_then(|v| v.as_i64())
        .unwrap_or(120);
    let current_genre = current
        .get("song")
        .and_then(|s| s.get("genre"))
        .and_then(|v| v.as_str())
        .unwrap_or("empty")
        .to_string();

    let focus = current
        .get("song")
        .and_then(|s| s.get("focus"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let tempo = projected_tempo(patch, current_tempo);
    let entry = serde_json::json!({
        "command": patch.command(),
        "at": crate::now(),
        "tempo": tempo,
        "genre": patch.genre.clone(),
        "instrument": patch.instrument.clone(),
    });
    workstations::put_pending_patch(principal, &entry.to_string());
    Ok(describe(patch, tempo, &current_genre, &focus))
}

/// The line she says when the word is not one she knows.
pub fn vocabulary_menu(word: &str) -> String {
    format!(
        "I don't do \"{word}\" yet — I can do {}. 💙",
        vocabulary()
            .get("unknown_adjective_note")
            .and_then(|v| v.as_str())
            .unwrap_or("filthy, warm, dark, wide, punchy, harder, softer, faster, slower")
    )
}

/// Named genre she does not ship yet (afrobeat / ambient / boom bap…).
fn unsupported_genre(tokens: &[String]) -> Option<String> {
    let vocab = vocabulary();
    let empty = Vec::new();
    let cues = vocab
        .get("unsupported_genre_cues")
        .and_then(|v| v.as_array())
        .unwrap_or(&empty);
    let mut best: Option<(String, usize, usize)> = None;
    for cue in cues.iter().filter_map(|c| c.as_str()) {
        let Some((start, end)) = find_phrase(tokens, cue) else {
            continue;
        };
        let better = match &best {
            None => true,
            Some((_, s, e)) => start < *s || (start == *s && (end - start) > (*e - *s)),
        };
        if better {
            best = Some((cue.to_string(), start, end));
        }
    }
    best.map(|(cue, _, _)| cue)
}

fn genre_menu(word: &str) -> String {
    format!(
        "I don't have a \"{word}\" kit yet — I can do {}. 💙",
        vocabulary()
            .get("unknown_genre_note")
            .and_then(|v| v.as_str())
            .unwrap_or("trap, house, techno, lo-fi, downtempo, drum & bass")
    )
}

/// Clean refuse for a named unsupported genre — used before parse parks anything.
pub fn unsupported_genre_reply(text: &str) -> Option<String> {
    unsupported_genre(&tokens(text)).map(|w| genre_menu(&w))
}

pub fn studio_open(principal: &str) -> bool {
    workstations::active(principal)
        .map(|s| s.workstation == "music_studio")
        .unwrap_or(false)
}

/// Parse and park in one step — what a message and the tab's fallback both use.
/// `None` means "this is not a beat instruction", so the caller routes it as
/// ordinary talk.
pub fn apply_text(principal: &str, text: &str) -> Result<Option<String>, String> {
    let toks = tokens(text);
    // ARC r11: unsupported genre kits (afrobeat / ambient / boom bap) must not
    // invent-refuse or park an empty ". 💙" / kick-only pending — name what she
    // can do instead, and do not park.
    if let Some(word) = unsupported_genre(&toks) {
        return Ok(Some(genre_menu(&word)));
    }
    let Some(patch) = parse(text) else {
        // Nothing matched, but the shape is "make it fluffy": say what she does
        // have instead of ignoring it. Only on the open studio, where those words
        // are about music.
        if studio_open(principal) {
            if let Some(word) = unknown_adjective(&toks) {
                return Ok(Some(vocabulary_menu(&word)));
            }
        }
        return Ok(None);
    };
    if patch.bare && !studio_open(principal) {
        // "slower" with nothing open has nothing to slow down.
        return Ok(None);
    }
    // Instrument-only with nothing to say (no genre/adj/tempo/density) used to
    // reply ". 💙" and park a weak pending — refuse with the genre menu instead.
    if patch.genre.is_none()
        && patch.adjectives.is_empty()
        && patch.tempo.is_none()
        && patch.tempo_pct.is_none()
        && patch.density == 0
        && patch.instrument.is_some()
    {
        return Ok(Some(genre_menu("that")));
    }
    let line = park(principal, &patch)?;
    Ok(Some(line))
}

/// The patch waiting to be applied, as `{"command":…,"at":…}` — or nothing.
pub fn pending(principal: &str) -> Option<String> {
    workstations::pending_patch(principal)
}

/// The patch as the sentence parser sees it, for the route preview and tests.
pub fn explain(text: &str) -> String {
    match parse(text) {
        Some(p) => format!("{} (bare={})", p.command(), p.bare),
        None => "not a beat patch".to_string(),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(text: &str) -> String {
        parse(text).map(|p| p.command()).unwrap_or_else(|| "none".into())
    }

    #[test]
    fn the_sentence_he_actually_used() {
        let p = parse(
            "make me a saturated filthy synth bassline with some dope drum and bass beats",
        )
        .expect("his sentence parses");
        assert_eq!(p.genre.as_deref(), Some("drum-and-bass"));
        assert_eq!(p.instrument.as_deref(), Some("bass"));
        let ids: Vec<&str> = p.adjectives.iter().map(|(id, _)| id.as_str()).collect();
        assert!(ids.contains(&"saturated"), "got {ids:?}");
        assert!(ids.contains(&"filthy"), "got {ids:?}");
        assert!(!p.bare, "it names music nouns");
    }

    #[test]
    fn genre_words_do_not_become_instruments() {
        // "bass" inside "drum and bass" is the genre, not the bassline.
        let p = parse("make me a drum and bass beat").unwrap();
        assert_eq!(p.genre.as_deref(), Some("drum-and-bass"));
        assert_ne!(p.instrument.as_deref(), Some("bass"));
    }

    #[test]
    fn follow_ups_are_bare_and_carry_their_move() {
        let slower = parse("slower").unwrap();
        assert!(slower.bare);
        assert_eq!(slower.tempo_pct, Some(0.94));
        let p = parse("more filthy").unwrap();
        assert!(p.bare);
        assert_eq!(p.adjectives, vec![("filthy".to_string(), 2)]);
        let p = parse("more hats").unwrap();
        assert_eq!(p.instrument.as_deref(), Some("hat"));
        assert_eq!(p.density, 1);
    }

    #[test]
    fn less_filthy_names_the_step_back_not_a_blank_line() {
        // ARC r15: negative adjectives were filtered out → ". 💙".
        let p = parse("less filthy").unwrap();
        assert_eq!(p.adjectives, vec![("filthy".to_string(), -1)]);
        let said = describe(&p, 120, "empty", "");
        assert!(said.to_lowercase().contains("less filthy"), "{said}");
        assert!(!said.trim_start().starts_with('.'), "{said}");
    }

    #[test]
    fn genres_and_aliases() {
        assert_eq!(parse("make it a trap beat").unwrap().genre.as_deref(), Some("trap"));
        assert_eq!(parse("give me some jungle").unwrap().genre.as_deref(), Some("drum-and-bass"));
        assert_eq!(parse("a lofi study beat").unwrap().genre.as_deref(), Some("lo-fi"));
        assert_eq!(parse("make a house track").unwrap().genre.as_deref(), Some("house"));
        assert_eq!(parse("acid techno loop").unwrap().genre.as_deref(), Some("techno"));
        assert_eq!(parse("chill beat").unwrap().genre.as_deref(), Some("downtempo"));
    }

    #[test]
    fn trap_kit_is_not_a_bare_follow_up() {
        // "kit" / "grid" count as music nouns so known genre kits route even
        // when Music Studio is not already open.
        let p = parse("lay down a trap kit").unwrap();
        assert_eq!(p.genre.as_deref(), Some("trap"));
        assert!(!p.bare);
    }

    #[test]
    fn unsupported_genres_get_a_clean_menu_not_empty_or_kick() {
        // ARC r11: afrobeat invent-refused; ambient/boom-bap parked ". 💙" / kick.
        let afro = unsupported_genre_reply("put an afrobeat kit on").expect("afrobeat");
        assert!(afro.contains("afrobeat"), "{afro}");
        assert!(afro.contains("trap"), "{afro}");
        let ambient = unsupported_genre_reply("load ambient drums").expect("ambient");
        assert!(ambient.contains("ambient"), "{ambient}");
        let boom = unsupported_genre_reply("boom bap on the grid").expect("boom bap");
        assert!(boom.contains("boom bap"), "{boom}");
        assert!(unsupported_genre_reply("make a trap beat").is_none());
    }

    #[test]
    fn an_exact_tempo_wins_over_a_relative_one() {
        let p = parse("set the tempo to 160").unwrap();
        assert_eq!(p.tempo, Some(160));
        assert_eq!(p.tempo_pct, None);
        assert_eq!(projected_tempo(&p, 120), 160);
    }

    #[test]
    fn projected_tempo_follows_genre_then_percent() {
        let p = parse("slower").unwrap();
        assert_eq!(projected_tempo(&p, 174), 164);
        let p = parse("make a trap beat").unwrap();
        assert_eq!(projected_tempo(&p, 120), 140);
    }

    #[test]
    fn ordinary_talk_is_not_a_patch() {
        assert!(parse("what time is my dentist appointment").is_none());
        assert!(parse("book me a table for two").is_none());
        // "house" is a genre word but this is not music; the music noun is missing
        // so it is bare, and bare patches only count on the open studio.
        let p = parse("sell the house");
        assert!(p.is_none() || p.unwrap().bare);
    }

    #[test]
    fn open_music_studio_is_not_a_bright_kit_patch() {
        // "open" used to be a bright cue — surface opens must not park adj=bright.
        assert!(parse("open the music studio").is_none());
        assert!(parse("open music studio").is_none());
        // Bright still works via its remaining cues.
        let p = parse("make it brighter").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "bright"));
    }

    #[test]
    fn track_voice_knobs_are_rack_commands_not_instrument_focus() {
        assert!(parse("set the kick volume to seventy").is_none());
        assert!(parse("set snare tune to forty").is_none());
        assert!(parse("set hat decay to twenty-five").is_none());
        assert!(parse("set bass drive to thirty").is_none());
    }

    #[test]
    fn rack_effect_words_do_not_become_kit_adjectives() {
        // Strip names belong to vst:set / vst:add — not reverby/saturated/delayed.
        assert!(parse("set reverb decay to 3").is_none());
        assert!(parse("add reverb 40%").is_none());
        assert!(parse("set Pancake threshold to minus eighteen").is_none());
        assert!(parse("load Dirt").is_none());
        // Bare "more reverb" used to match adj=reverby via the "reverb" cue.
        let more_reverb = parse("more reverb");
        assert!(
            more_reverb.is_none()
                || !more_reverb
                    .unwrap()
                    .adjectives
                    .iter()
                    .any(|(id, _)| id == "reverby"),
            "bare reverb must not steal as reverby"
        );
        // Real kit adjectives still work.
        let p = parse("make it more reverby").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "reverby"));
        let p = parse("more saturated bassline").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "saturated"));
        // ARC r24: "snap"/"punch" are punchy cues — named free-unit loads win.
        assert!(parse("snap on Dirt").is_none());
        assert!(parse("punch Dirt in").is_none());
        let p = parse("make it more punchy").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "punchy"));
        // ARC r27: named free-unit loud/quiet/hard/soft stay on the rack path.
        assert!(parse("quiet Dirt").is_none());
        assert!(parse("make Dirt louder").is_none());
        assert!(parse("make Pancake harder").is_none());
        assert!(parse("glue Dirt onto the rack").is_none());
        let p = parse("make it quieter").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "soft"));
        let p = parse("make it more glued").unwrap();
        assert!(p.adjectives.iter().any(|(id, _)| id == "compressed"));
    }

    #[test]
    fn the_command_round_trips_through_the_grammar() {
        let p = parse("make a filthy trap bassline, bpm 150").unwrap();
        assert_eq!(
            p.command(),
            "beat:v1;genre=trap;inst=bass;adj=filthy:1;tempo=150"
        );
    }

    #[test]
    fn every_vocabulary_genre_has_a_unique_id_and_a_tempo() {
        let vocab = vocabulary();
        let genres = vocab["genres"].as_array().unwrap();
        assert!(genres.len() >= 6);
        let mut ids: Vec<&str> = genres.iter().filter_map(|g| g["id"].as_str()).collect();
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count, "genre ids must be unique");
        for g in genres {
            let bpm = g["bpm"].as_i64().expect("every genre states a tempo");
            assert!((40..=220).contains(&bpm), "{:?} bpm {bpm}", g["id"]);
            assert!(!g["cues"].as_array().unwrap().is_empty());
        }
    }

    #[test]
    fn her_reply_names_what_she_set() {
        let cases = [
            ("make me a saturated filthy synth bassline with some dope drum and bass beats", 120),
            ("make it a trap beat", 174),
            ("more filthy", 174),
            ("slower", 174),
            ("more hats", 174),
            ("make it fluffy", 174),
        ];
        for (text, tempo) in cases {
            let Some(p) = parse(text) else {
                eprintln!("{text:?} -> none");
                continue;
            };
            let line = describe(&p, projected_tempo(&p, tempo), "drum-and-bass", "bass");
            eprintln!("{text:?}\n   cmd={}\n   -> {line}", p.command());
            assert!(line.ends_with('💙'), "every line ends in her mark");
        }
        let p = parse("make me a saturated filthy synth bassline with some dope drum and bass beats").unwrap();
        let line = describe(&p, projected_tempo(&p, 120), "empty", "");
        assert!(line.contains("Drum & bass"), "{line}");
        assert!(line.contains("174"), "{line}");
        assert!(line.contains("bassline"), "{line}");
        assert!(line.to_lowercase().contains("filthy"), "{line}");
    }

    #[test]
    fn no_two_vocabulary_cues_are_the_same_word() {
        let vocab = vocabulary();
        let mut seen = std::collections::HashMap::new();
        for kind in ["genres", "instruments", "adjectives"] {
            for item in vocab[kind].as_array().unwrap() {
                for cue in item["cues"].as_array().unwrap() {
                    let cue = cue.as_str().unwrap().to_string();
                    if let Some(prev) = seen.insert(cue.clone(), item["id"].as_str().unwrap().to_string()) {
                        panic!("cue \"{cue}\" is used by both {prev} and {}", item["id"]);
                    }
                }
            }
        }
    }
}
