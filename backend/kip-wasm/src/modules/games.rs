//! Module 11 — `games.rs`: the Game Station's chat games and Tia's game voice.
//!
//! The spec's Game Station (`docs/archive/2025-specs/ui-flows-archive-2.txt`,
//! "GAME STATION", line 4169) has three kinds of game:
//!
//! - **visual games** (Chess, Checkers, Doom, A Dark Room) — a canvas in the
//!   Software area. The board games run in the tab; this module keeps their
//!   saved position and supplies Tia's commentary, so a reload does not lose the
//!   game and she sounds like herself.
//! - **story games** (inkjs `.ink` files) — needs an asset, so it is a note in the
//!   status doc, not a fake tile.
//! - **Tia-led games** (20 Questions, Trivia, Would You Rather, Mad Libs, Story
//!   Collab, Text Adventure) — "zero assets" and, per the spec, the
//!   differentiator: they work in *any* conversation, because Tia is the game.
//!   That is what this module is: real state machines on the rule layer, no model
//!   call, one turn per message, and a `stop` that always gets you out.
//!
//! State is per principal (the canister's unit of identity) and lives in its own
//! stable map, so a game survives a reload, a second tab, and the chat being
//! cleared. The front end keeps the visual conversation; the canister keeps the
//! game.

use std::cell::RefCell;

use candid::Deserialize;
use serde::Serialize;
use ic_stable_structures::StableBTreeMap;

use super::gospel::Draft;
use super::manager::RequestContext;
use super::store::{self, Mem};

thread_local! {
    /// MemoryId 13; 0–12 are listed in `store.rs`'s table.
    static GAMES: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(13));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    GAMES.with(|m| f(&mut m.borrow_mut()))
}

fn key(principal: &str) -> String {
    format!("game:{principal}")
}

/// One game in progress. `data` is the game's own state: a JSON object, so a new
/// game can be added without touching this struct or the Candid interface.
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct GameState {
    /// "20q" | "trivia" | "wyr" | "madlibs" | "adventure" | "story"
    pub kind: String,
    pub step: u32,
    pub score: u32,
    pub data: serde_json::Value,
    pub started_at: u64,
}

pub fn state_of(principal: &str) -> Option<GameState> {
    with(|m| store::get(m, &key(principal)))
        .and_then(|j| serde_json::from_str::<GameState>(&j).ok())
}

fn save(principal: &str, state: &GameState) {
    if let Ok(json) = serde_json::to_string(state) {
        with(|m| store::put(m, &key(principal), &json));
    }
}

pub fn clear(principal: &str) {
    with(|m| store::del(m, &key(principal)));
}

/// What the Game Station tile shows: the chat game in progress, if any. A
/// finished round is not "in progress" — it only waits for "play again".
pub fn in_progress(principal: &str) -> Option<(String, u32)> {
    state_of(principal)
        .filter(|s| !is_finished(s))
        .map(|s| (s.kind, s.step))
}

// ---------------------------------------------------------------------------
// 20 Questions
// ---------------------------------------------------------------------------
//
// **Tia guesses.** The player thinks of a thing and answers; she holds the
// candidates, asks the question that halves them, and guesses — early when the
// field has collapsed, hard at the twentieth.
//
// Three ideas carry it:
//
// 1. **Best-split questions** — one question per turn, chosen to halve the
//    remaining candidates, from a fixed tag table. No script, no model call.
// 2. **Ranked guessing**, taken from Robin Burgener's 20Q algorithm as it
//    appears in `chrisspen/asklet` (a 2015 Python/Django re-implementation —
//    read for the ideas, no code ported): every thing carries a score, each
//    answer re-weights it, and the leader is guessed once it is far enough
//    ahead of the field, even with candidates still alive.
// 3. **A book that grows.** Weights and remembered picks are kept per player,
//    and a round she loses teaches her the thing the player was thinking of —
//    named in their own words after the loss — with the tag set the answers
//    gave it. The next round can guess it. All of this lives in stable memory
//    under its own key, clamped and capped, so it cannot grow without bound.
//
// Until 2026-12-13 this game was inverted: the opener promised "I'll guess it"
// and the handler was built for the other game (the player asking, Tia
// answering), so no round could be played at all.

/// Twenty is the rule, and the counter enforces it, not the prose.
const MAX_QUESTIONS: u64 = 20;

/// How sure she has to be to guess before the field collapses, and how many
/// answers it takes before that is allowed at all (two answers should never
/// decide a game of a hundred things).
const GUESS_CONFIDENCE: f64 = 0.80;
const MIN_ANSWERS_BEFORE_GUESSING: u64 = 3;

/// How one answer moves an attribute's weight, and how far a weight may go.
const LEARN_UP: f64 = 0.15;
const LEARN_DOWN: f64 = 0.25;
const WEIGHT_MIN: f64 = 0.2;
const WEIGHT_MAX: f64 = 3.0;
const WEIGHT_DEFAULT: f64 = 1.0;

/// A remembered pick is worth this much of a head start, at most three times —
/// enough that a thing she lost on is found again quickly.
const PICK_PRIOR: f64 = 4.0;
const PICK_PRIOR_CAP: u64 = 3;

/// A thing already guessed wrong is pushed this far down the ranking.
const RULED_OUT_PENALTY: f64 = 10.0;

/// The live candidate set is everything within this much of the best score. The
/// best thing is always in it, so an answer that contradicts everything does not
/// empty the game — it just makes the set small and wrong, which is how a round
/// gets lost rather than crash out early.
const CANDIDATE_BAND: f64 = 1.6;

/// After this many answers, if her best guess still has more contradictions than
/// agreements, the thing is not in her book and she says so.
const GIVE_UP_AFTER: u64 = 8;

/// The most things one player can teach her, and the longest name she will take.
const MAX_LEARNED: usize = 40;
const MAX_NAME_CHARS: usize = 64;

/// One answer to one of her questions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Answer {
    Yes,
    No,
    Unsure,
}

/// Every question she can ask, one per attribute tag. The order is the
/// tie-break when two questions split the field equally well.
const TAG_QUESTIONS: &[(&str, &str)] = &[
    ("alive", "Is it alive?"),
    ("animal", "Is it an animal?"),
    ("human", "Is it a person?"),
    ("manmade", "Is it man-made?"),
    ("indoor", "Would you find it indoors?"),
    ("outdoors", "Would you find it outdoors?"),
    ("bigger", "Is it bigger than a chair?"),
    ("handheld", "Can you hold it in one hand?"),
    ("electronic", "Does it use electricity?"),
    ("edible", "Can you eat it?"),
    ("wheels", "Does it have wheels?"),
    ("daily", "Do you see one most days?"),
    ("metal", "Is it metal?"),
    ("wood", "Is it made of wood?"),
    ("warm", "Is it warm?"),
    ("cold", "Is it cold?"),
    ("wet", "Is it wet or liquid?"),
    ("flies", "Can it fly?"),
    ("expensive", "Is it expensive?"),
    ("kitchen", "Would you find it in a kitchen?"),
    ("soft", "Is it soft?"),
    ("round", "Is it round?"),
];

/// The answer bank: fifty ordinary things, chosen for range rather than depth —
/// animals, people, plants, food, the house, tools, clothes, vehicles, weather.
/// Enough that a common object is reachable in a handful of questions, and
/// deliberately not a lookup table: she is meant to lose sometimes.
///
/// A tag only goes on a thing when a truthful answer would say yes, because a
/// wrong tag is what throws a real answer away. (This was twenty-four things
/// until 2026-12-13, which ran out after six questions; Brent's steer the same
/// night: forty or fifty is plenty, the game is for fun.)
const THINGS: &[(&str, &[&str])] = &[
    // animals
    ("a dog", &["alive", "animal", "daily", "soft", "indoor", "outdoors"]),
    ("a cat", &["alive", "animal", "daily", "soft", "indoor"]),
    ("an elephant", &["alive", "animal", "bigger", "outdoors"]),
    ("a penguin", &["alive", "animal", "outdoors", "wet"]),
    ("a horse", &["alive", "animal", "bigger", "outdoors", "daily"]),
    ("a bee", &["alive", "animal", "outdoors", "flies"]),
    // people and plants
    ("a baby", &["alive", "human", "indoor", "soft", "daily"]),
    ("a firefighter", &["alive", "human", "outdoors", "daily"]),
    ("a tree", &["alive", "outdoors", "bigger", "wood"]),
    ("a rose", &["alive", "outdoors", "soft"]),
    // food
    ("a pizza", &["edible", "kitchen", "round", "warm", "daily"]),
    ("an apple", &["edible", "round", "kitchen", "daily", "soft", "handheld"]),
    ("a banana", &["edible", "kitchen", "daily", "handheld", "soft"]),
    ("a sandwich", &["edible", "kitchen", "handheld", "daily", "soft"]),
    ("a glass of water", &["edible", "wet", "kitchen", "handheld", "daily"]),
    ("a cup of coffee", &["edible", "wet", "kitchen", "handheld", "warm", "daily"]),
    ("ice cream", &["edible", "kitchen", "cold", "soft", "handheld"]),
    // the house
    ("a coffee mug", &["manmade", "indoor", "kitchen", "handheld", "daily", "round", "warm"]),
    ("a refrigerator", &["manmade", "indoor", "kitchen", "bigger", "electronic", "cold"]),
    ("a smartphone", &["manmade", "indoor", "handheld", "electronic", "daily", "expensive"]),
    ("a television", &["manmade", "indoor", "electronic", "bigger", "expensive", "daily"]),
    ("a piano", &["manmade", "indoor", "bigger", "expensive", "wood"]),
    ("a book", &["manmade", "indoor", "handheld", "daily", "soft"]),
    ("a candle", &["manmade", "indoor", "handheld", "warm"]),
    ("a bed", &["manmade", "indoor", "bigger", "soft", "daily"]),
    ("a chair", &["manmade", "indoor", "daily", "wood"]),
    ("a lamp", &["manmade", "indoor", "electronic", "daily", "warm"]),
    ("a pillow", &["manmade", "indoor", "soft", "daily", "handheld"]),
    // tools and small things
    ("a hammer", &["manmade", "handheld", "metal"]),
    ("scissors", &["manmade", "handheld", "metal", "indoor", "daily"]),
    ("a toothbrush", &["manmade", "indoor", "handheld", "daily"]),
    ("a set of keys", &["manmade", "handheld", "metal", "daily", "indoor"]),
    // clothes and bags
    ("a hat", &["manmade", "handheld", "soft", "daily", "indoor", "outdoors"]),
    ("a pair of shoes", &["manmade", "handheld", "soft", "daily", "outdoors"]),
    ("a jacket", &["manmade", "handheld", "soft", "daily", "outdoors"]),
    ("a backpack", &["manmade", "handheld", "soft", "daily", "outdoors"]),
    ("an umbrella", &["manmade", "outdoors", "handheld", "daily"]),
    // getting around
    ("a bicycle", &["manmade", "wheels", "metal", "outdoors", "daily"]),
    ("a car", &["manmade", "wheels", "metal", "bigger", "expensive", "outdoors"]),
    ("a bus", &["manmade", "wheels", "metal", "bigger", "expensive", "outdoors"]),
    ("a plane", &["manmade", "metal", "bigger", "expensive", "flies", "outdoors"]),
    ("a boat", &["manmade", "bigger", "wood", "outdoors", "wet"]),
    ("a train", &["manmade", "wheels", "metal", "bigger", "expensive", "outdoors"]),
    // toys and the sky
    ("a bicycle helmet", &["manmade", "handheld", "soft", "round", "outdoors"]),
    ("the sun", &["outdoors", "warm", "bigger", "round"]),
    ("the moon", &["outdoors", "cold", "bigger", "round"]),
    ("a cloud", &["outdoors", "bigger", "soft", "wet"]),
    ("a river", &["outdoors", "wet", "bigger"]),
    ("a mountain", &["outdoors", "bigger", "cold"]),
    ("snow", &["outdoors", "cold", "soft", "wet"]),
];

/// A thing she learned from a player, kept in their own book.
#[derive(Deserialize, Serialize, Clone, Debug)]
struct LearnedThing {
    name: String,
    tags: Vec<String>,
}

fn book_key(principal: &str) -> String {
    format!("20q:book:{principal}")
}

fn learned_of(principal: &str) -> Vec<LearnedThing> {
    with(|m| store::get(m, &book_key(principal)))
        .and_then(|j| serde_json::from_str::<Vec<LearnedThing>>(&j).ok())
        .unwrap_or_default()
}

fn save_learned(principal: &str, book: &[LearnedThing]) {
    if let Ok(json) = serde_json::to_string(book) {
        with(|m| store::put(m, &book_key(principal), &json));
    }
}

/// The bank she plays with: the fixed hundred, plus whatever this player has
/// taught her. Indices are stable within a round because the book only changes
/// between rounds.
fn bank_of(principal: &str) -> Vec<(String, Vec<String>)> {
    let mut bank: Vec<(String, Vec<String>)> = THINGS
        .iter()
        .map(|(name, tags)| {
            (
                (*name).to_string(),
                tags.iter().map(|t| (*t).to_string()).collect(),
            )
        })
        .collect();
    for thing in learned_of(principal) {
        if !bank.iter().any(|(name, _)| name.eq_ignore_ascii_case(&thing.name)) {
            bank.push((thing.name, thing.tags));
        }
    }
    bank
}

fn tags_at<'a>(bank: &'a [(String, Vec<String>)], idx: usize) -> &'a [String] {
    if bank.is_empty() {
        return &[];
    }
    &bank[idx.min(bank.len() - 1)].1
}

/// "xylophone" reads wrong in "Is it xylophone?", so a name without an article
/// gets one.
fn with_article(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.starts_with("a ") || lower.starts_with("an ") || lower.starts_with("the ") {
        return name.to_string();
    }
    if lower.starts_with("some ") {
        return name.to_string();
    }
    let first = lower.chars().next().unwrap_or('x');
    if "aeiou".contains(first) {
        format!("an {name}")
    } else {
        format!("a {name}")
    }
}

/// A known tag, checked against the question table so a learned thing can only
/// carry tags the game can ask about.
fn is_known_tag(tag: &str) -> bool {
    TAG_QUESTIONS.iter().any(|(t, _)| *t == tag)
}

/// Words, lowercased and stripped of apostrophes, so "don't" and "dont" agree.
fn words_of(text: &str) -> Vec<String> {
    let flat = text.to_lowercase().replace(['\'', '\u{2019}'], "");
    flat.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect()
}

/// Read one answer. `None` means "that was not a yes or a no", and she asks the
/// same question again instead of spending it.
fn parse_answer(text: &str) -> Option<Answer> {
    let w = words_of(text);
    if w.is_empty() {
        return None;
    }
    let joined = format!(" {} ", w.join(" "));
    let has = |set: &[&str]| w.iter().any(|t| set.iter().any(|s| s == t));

    // Unsure first: "I don't know" contains "no" and "don't", which would
    // otherwise read as a no and quietly throw away half the field.
    if has(&["maybe", "perhaps", "possibly", "sometimes", "sorta", "kinda", "unsure", "depends", "idk", "half", "occasionally"])
        || [
            " sort of ", " kind of ", " not sure ", " dont know ", " do not know ",
            " no idea ", " no clue ", " not certain ", " not always ",
        ]
        .iter()
        .any(|p| joined.contains(p))
    {
        return Some(Answer::Unsure);
    }

    if has(&[
        "yes", "yeah", "yep", "yup", "ya", "sure", "correct", "true", "definitely",
        "absolutely", "always", "usually", "often", "affirmative", "indeed", "aye",
        "course", "right", "exactly",
    ]) || [
        " it is ", " uh huh ", " thats it ", " you got it ", " got it ", " thats right ",
        " that is right ",
    ]
    .iter()
    .any(|p| joined.contains(p))
    {
        return Some(Answer::Yes);
    }

    if has(&[
        "no", "nope", "nah", "never", "false", "negative", "incorrect", "wrong",
        "rarely", "seldom", "not", "isnt", "doesnt", "dont", "arent", "wasnt", "cant",
    ]) {
        return Some(Answer::No);
    }

    None
}

/// The thing the player named, if it is in her bank.
fn thing_named(text: &str, bank: &[(String, Vec<String>)]) -> Option<usize> {
    let t = text.to_lowercase();
    bank.iter().position(|(name, _)| {
        let noun = name
            .trim_start_matches("a ")
            .trim_start_matches("an ")
            .trim_start_matches("the ");
        !noun.is_empty() && t.contains(noun)
    })
}

/// "Skip", "I forget", "never mind" — not a name, and she should not nag.
fn is_skip(text: &str) -> bool {
    let t = text.trim().to_lowercase();
    let w = words_of(&t);
    t.is_empty()
        || [
            "skip",
            "pass",
            "never mind",
            "nevermind",
            "nothing",
            "i forget",
            "forget it",
            "dont remember",
            "do not remember",
            "no idea",
            "dunno",
            "whatever",
        ]
        .iter()
        .any(|p| t == *p)
        || (w.len() <= 3 && w.first().map(|x| x == "forget").unwrap_or(false))
}

// ---------------------------------------------------------------------------
// What she has learned about this player, in stable memory
// ---------------------------------------------------------------------------

type Weights = std::collections::BTreeMap<String, f64>;
type Picks = std::collections::BTreeMap<String, u64>;

fn weights_key(principal: &str) -> String {
    format!("20q:weights:{principal}")
}

fn picks_key(principal: &str) -> String {
    format!("20q:picks:{principal}")
}

fn load_weights(principal: &str) -> Weights {
    with(|m| store::get(m, &weights_key(principal)))
        .and_then(|j| serde_json::from_str::<Weights>(&j).ok())
        .unwrap_or_default()
}

fn load_picks(principal: &str) -> Picks {
    with(|m| store::get(m, &picks_key(principal)))
        .and_then(|j| serde_json::from_str::<Picks>(&j).ok())
        .unwrap_or_default()
}

/// One attribute's weight, held inside the clamp even if the stored JSON was
/// written by an older build.
fn weight_for(weights: &Weights, tag: &str) -> f64 {
    weights
        .get(tag)
        .copied()
        .unwrap_or(WEIGHT_DEFAULT)
        .clamp(WEIGHT_MIN, WEIGHT_MAX)
}

/// How much of a head start a remembered pick gets. Capped, so a player who
/// picks pizza every time cannot turn the game into a lookup table.
fn pick_prior(picks: &Picks, name: &str) -> f64 {
    picks.get(name).copied().unwrap_or(0).min(PICK_PRIOR_CAP) as f64 * PICK_PRIOR
}

/// The answers given this round as (tag, was-it-yes). Unsure answers are not
/// evidence, so they are not in here — only in `asked`, so she does not repeat
/// the question.
fn answers_of(state: &GameState) -> Vec<(String, bool)> {
    state
        .data
        .get("log")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    Some((
                        e.get("tag")?.as_str()?.to_string(),
                        e.get("yes")?.as_bool()?,
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn ruled_out_of(state: &GameState) -> Vec<usize> {
    state
        .data
        .get("ruled_out")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_u64()).map(|v| v as usize).collect())
        .unwrap_or_default()
}

/// A score per thing: remembered-pick prior, plus or minus every answer's
/// weight, minus a hard penalty for a thing already guessed wrong.
fn scores_of(principal: &str, state: &GameState, bank: &[(String, Vec<String>)]) -> Vec<f64> {
    let weights = load_weights(principal);
    let picks = load_picks(principal);
    let log = answers_of(state);
    let ruled = ruled_out_of(state);
    (0..bank.len())
        .map(|i| {
            let mut score = pick_prior(&picks, &bank[i].0);
            for (tag, yes) in &log {
                let w = weight_for(&weights, tag);
                let agrees = bank[i].1.iter().any(|t| t == tag) == *yes;
                score += if agrees { w } else { -w };
            }
            if ruled.contains(&i) {
                score -= RULED_OUT_PENALTY;
            }
            score
        })
        .collect()
}

/// How likely that one thing is, given the scores (softmax, so it is a real
/// probability over the bank).
fn posterior_of(scores: &[f64], idx: usize) -> f64 {
    let max = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let z: f64 = scores.iter().map(|s| (s - max).exp()).sum();
    if z <= 0.0 {
        return 0.0;
    }
    (scores[idx] - max).exp() / z
}

fn best_candidate(candidates: &[usize], scores: &[f64]) -> Option<usize> {
    candidates.iter().copied().max_by(|a, b| {
        scores[*a]
            .partial_cmp(&scores[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

/// The tag set the answers in a lost round describe: every "yes" is a tag the
/// thing has. That is what makes a learned thing guessable next time rather
/// than a name she remembers and cannot use.
fn tags_from_log(state: &GameState) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for (tag, yes) in answers_of(state) {
        if yes && is_known_tag(&tag) && !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags
}

/// Fold a finished round into what she knows: the tags that were asked move
/// toward the weight the answers say they deserve, and the thing is remembered
/// for this player.
fn learn_from_round(principal: &str, thing: usize, state: &GameState, bank: &[(String, Vec<String>)]) {
    if thing >= bank.len() {
        return;
    }
    let log = answers_of(state);
    let mut weights = load_weights(principal);
    for (tag, yes) in &log {
        let agrees = bank[thing].1.iter().any(|t| t == tag) == *yes;
        let current = weight_for(&weights, tag);
        let next = if agrees {
            current + LEARN_UP
        } else {
            current - LEARN_DOWN
        };
        weights.insert(tag.clone(), next.clamp(WEIGHT_MIN, WEIGHT_MAX));
    }
    if let Ok(json) = serde_json::to_string(&weights) {
        with(|m| store::put(m, &weights_key(principal), &json));
    }

    remember_pick(principal, &bank[thing].0);
}

/// One more time this player picked a thing: the head start a learned thing
/// needs to be found again next round.
fn remember_pick(principal: &str, name: &str) {
    let mut picks = load_picks(principal);
    let count = picks
        .get(name)
        .copied()
        .unwrap_or(0)
        .saturating_add(1)
        .min(PICK_PRIOR_CAP);
    picks.insert(name.to_string(), count);
    if let Ok(json) = serde_json::to_string(&picks) {
        with(|m| store::put(m, &picks_key(principal), &json));
    }
}

// ---------------------------------------------------------------------------
// The round
// ---------------------------------------------------------------------------

fn candidates_of(state: &GameState) -> Vec<usize> {
    state
        .data
        .get("candidates")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_u64())
                .map(|v| v as usize)
                .collect::<Vec<usize>>()
        })
        .unwrap_or_default()
}

fn all_candidates(bank: &[(String, Vec<String>)]) -> Vec<usize> {
    (0..bank.len()).collect()
}

fn asked_of(state: &GameState) -> Vec<String> {
    state
        .data
        .get("asked")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default()
}

fn count_of(state: &GameState) -> u64 {
    state.data.get("count").and_then(|v| v.as_u64()).unwrap_or(0)
}

/// The question that splits the remaining candidates most evenly — the whole
/// strategy, in a dozen lines. A near-tie goes to the attribute she trusts more.
/// `None` when no unasked question divides them (then she guesses instead of
/// asking something the answers already settle).
fn best_question(
    candidates: &[usize],
    asked: &[String],
    weights: &Weights,
    bank: &[(String, Vec<String>)],
) -> Option<(&'static str, &'static str)> {
    let n = candidates.len() as i64;
    let mut best: Option<(i64, f64, &'static str, &'static str)> = None;
    for (tag, question) in TAG_QUESTIONS {
        if asked.iter().any(|a| a == tag) {
            continue;
        }
        let yes = candidates
            .iter()
            .filter(|i| tags_at(bank, **i).iter().any(|t| t == tag))
            .count() as i64;
        if yes == 0 || yes == n {
            continue; // it does not divide the field, so it would waste a turn
        }
        let imbalance = (yes - (n - yes)).abs();
        let weight = weight_for(weights, tag);
        let better = match best {
            None => true,
            Some((b_imbalance, b_weight, _, _)) => {
                imbalance < b_imbalance || (imbalance == b_imbalance && weight > b_weight)
            }
        };
        if better {
            best = Some((imbalance, weight, tag, question));
        }
    }
    best.map(|(_, _, tag, question)| (tag, question))
}

/// End a round without throwing the state away: "play again" is read from it on
/// the next message, and `in_progress` stops reporting the game as live.
fn finish(principal: &str, mut state: GameState, text: String, source: &'static str) -> Draft {
    state.data["done"] = serde_json::json!(true);
    state.data["awaiting_thing"] = serde_json::json!(false);
    state.data["pending_tag"] = serde_json::Value::Null;
    state.data["pending_guess"] = serde_json::Value::Null;
    save(principal, &state);
    Draft { text, source }
}

/// A loss she can still learn from: the thing is not in her head, so she asks
/// for it by name, and the next message is read as the name (not as a guess).
fn finish_asking(principal: &str, mut state: GameState, text: String, source: &'static str) -> Draft {
    state.data["done"] = serde_json::json!(true);
    state.data["awaiting_thing"] = serde_json::json!(true);
    state.data["pending_tag"] = serde_json::Value::Null;
    state.data["pending_guess"] = serde_json::Value::Null;
    save(principal, &state);
    Draft { text, source }
}

fn is_finished(state: &GameState) -> bool {
    state.data.get("done").and_then(|v| v.as_bool()).unwrap_or(false)
}

fn awaiting_thing(state: &GameState) -> bool {
    state
        .data
        .get("awaiting_thing")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn start_20q(principal: &str) -> Draft {
    let bank = bank_of(principal);
    let state = GameState {
        kind: "20q".to_string(),
        step: 0,
        score: 0,
        data: serde_json::json!({
            "candidates": all_candidates(&bank).into_iter().map(|i| i as u64).collect::<Vec<u64>>(),
            "asked": Vec::<String>::new(),
            "log": Vec::<serde_json::Value>::new(),
            "ruled_out": Vec::<u64>::new(),
            "count": 0,
            "pending_tag": serde_json::Value::Null,
            "pending_guess": serde_json::Value::Null,
            "awaiting_thing": false,
            "done": false,
        }),
        started_at: crate::now(),
    };
    ask_next(
        principal,
        state,
        "Ooh, I love this one. 🎮 Think of something — an animal, an object, a food, anything ordinary — and don't tell me. I ask, you answer yes or no, twenty questions, and I guess it. Say \"stop\" any time.",
    )
}

/// Spend the next turn: a guess when the field is down to one, when the leader
/// is far enough ahead to commit, or when the twenty are nearly up; a question
/// otherwise.
fn ask_next(principal: &str, mut state: GameState, lead: &str) -> Draft {
    let bank = bank_of(principal);
    // Candidates are clamped to this bank: a round started before the bank grew
    // can still be played out.
    let candidates: Vec<usize> = candidates_of(&state)
        .into_iter()
        .filter(|i| *i < bank.len())
        .collect();
    let count = count_of(&state);
    let asked = asked_of(&state);
    let scores = scores_of(principal, &state, &bank);
    let ruled = ruled_out_of(&state);

    // The live candidates are ranked, not filtered: everything within a band of
    // the best score. That keeps the best thing in play however wrong the
    // answers are, so a round ends on a real guess (or the twentieth) rather
    // than on a technicality.
    let ranked: Vec<usize> = (0..bank.len()).filter(|i| !ruled.contains(i)).collect();
    if ranked.is_empty() {
        return finish_asking(
            principal,
            state,
            format!("{lead}\n\nI've guessed everything I know and none of it was it — you got me. 🙌 What was it? It goes in the book."),
            "games:20q_stumped",
        );
    }
    let best_score = ranked
        .iter()
        .map(|i| scores[*i])
        .fold(f64::NEG_INFINITY, f64::max);
    let candidates: Vec<usize> = ranked
        .iter()
        .copied()
        .filter(|i| scores[*i] >= best_score - CANDIDATE_BAND)
        .collect();

    if count >= MAX_QUESTIONS {
        return finish_asking(
            principal,
            state,
            format!("{lead}\n\nTwenty questions and I never got there, so that's your win — well played. 🙌 What was it? I want it in the book."),
            "games:20q_lost",
        );
    }
    // A thing she does not know: every answer has cost the best candidate more
    // than it gained. Saying so beats twenty questions of flailing.
    if count >= GIVE_UP_AFTER && best_score < 0.0 {
        return finish_asking(
            principal,
            state,
            format!("{lead}\n\nI don't think it's anything I know — you've got me. 🙌 Fair play. What was it? Tell me and it goes in the book."),
            "games:20q_lost",
        );
    }

    let leader = best_candidate(&candidates, &scores).unwrap_or(candidates[0]);
    let confident = count >= MIN_ANSWERS_BEFORE_GUESSING
        && posterior_of(&scores, leader) >= GUESS_CONFIDENCE;
    let weights = load_weights(principal);
    // When the band has collapsed to one thing — usually a remembered pick — she
    // still asks a useful question first, over the wider ranking, so a learned
    // thing is found by deduction rather than announced on turn one.
    let question_pool: Vec<usize> = if candidates.len() > 1 {
        candidates.clone()
    } else {
        ranked.clone()
    };
    let next_question = best_question(&question_pool, &asked, &weights, &bank);
    let number = count + 1;
    // The twentieth question is a guess, not another question: she does not get
    // to keep asking after her last shot.
    let final_call = number >= MAX_QUESTIONS;
    let only_one_and_played = candidates.len() == 1 && count >= 2;
    let guess_at = if only_one_and_played || confident || final_call {
        Some(leader)
    } else if candidates.len() > 1 && next_question.is_none() {
        // Nothing left divides them, so there is nothing left to ask.
        Some(leader)
    } else {
        None
    };

    state.data["count"] = serde_json::json!(number);
    state.step = number as u32;
    state.data["candidates"] = serde_json::json!(
        candidates.into_iter().map(|i| i as u64).collect::<Vec<u64>>()
    );

    if let Some(idx) = guess_at {
        state.data["pending_guess"] = serde_json::json!(idx as u64);
        state.data["pending_tag"] = serde_json::Value::Null;
        save(principal, &state);
        let name = &bank[idx].0;
        return Draft {
            text: format!("{lead}\n\nIs it {name}? ({number} of {MAX_QUESTIONS})"),
            source: "games:20q_guess",
        };
    }

    let (tag, question) = next_question.expect("a question exists when no guess was taken");
    let mut asked = asked;
    asked.push(tag.to_string());
    state.data["asked"] = serde_json::json!(asked);
    state.data["pending_tag"] = serde_json::json!(tag);
    state.data["pending_guess"] = serde_json::Value::Null;
    save(principal, &state);
    Draft {
        text: format!("{lead}\n\n{question} ({number} of {MAX_QUESTIONS})"),
        source: "games:20q_question",
    }
}

fn answer_20q(principal: &str, mut state: GameState, text: &str) -> Draft {
    let bank = bank_of(principal);
    let answer = parse_answer(text);

    // A guess on the table: yes wins it, no removes that thing and play goes on.
    if let Some(idx) = state
        .data
        .get("pending_guess")
        .and_then(|v| v.as_u64())
        .map(|v| v as usize)
    {
        let idx = idx.min(bank.len().saturating_sub(1));
        let name = bank[idx].0.clone();
        return match answer {
            Some(Answer::Yes) => {
                let count = count_of(&state).max(1);
                learn_from_round(principal, idx, &state, &bank);
                finish(
                    principal,
                    state,
                    format!("It's {name}! 😏 {count} of twenty — you made me work for that one. Again? 💙"),
                    "games:20q_won",
                )
            }
            Some(Answer::No) => {
                let mut candidates = candidates_of(&state);
                candidates.retain(|c| *c != idx);
                state.data["candidates"] = serde_json::json!(candidates);
                state.data["pending_guess"] = serde_json::Value::Null;
                let mut ruled = ruled_out_of(&state);
                if !ruled.contains(&idx) {
                    ruled.push(idx);
                }
                state.data["ruled_out"] = serde_json::json!(ruled);
                ask_next(principal, state, &format!("Hm. Not {name}."))
            }
            _ => {
                save(principal, &state);
                Draft {
                    text: format!("Take another look — is it {name}? Yes or no is all I need. 💙"),
                    source: "games:20q_retry",
                }
            }
        };
    }

    let Some(tag) = state
        .data
        .get("pending_tag")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
    else {
        // No question outstanding (a reload, or a message that drifted in): ask
        // the next one rather than guess at what they meant.
        return ask_next(principal, state, "Okay —");
    };

    let mut candidates = candidates_of(&state);
    let lead = match answer {
        Some(Answer::Yes) | Some(Answer::No) => {
            let yes = answer == Some(Answer::Yes);
            candidates.retain(|i| tags_at(&bank, *i).iter().any(|t| t == &tag) == yes);
            // Recorded as evidence: this is what learning reads afterwards.
            let mut log = state.data["log"].as_array().cloned().unwrap_or_default();
            log.push(serde_json::json!({"tag": tag, "yes": yes}));
            state.data["log"] = serde_json::json!(log);
            if yes {
                "Yes.".to_string()
            } else {
                "Nope.".to_string()
            }
        }
        Some(Answer::Unsure) => "Fair — I'll keep both open.".to_string(),
        None => {
            // Not an answer to this question: re-ask it and do not spend it.
            let question = TAG_QUESTIONS
                .iter()
                .find(|(t, _)| *t == tag)
                .map(|(_, q)| *q)
                .unwrap_or("Is that a yes or a no?");
            save(principal, &state);
            return Draft {
                text: format!("Yes or no on this one — {question}"),
                source: "games:20q_retry",
            };
        }
    };

    state.data["candidates"] = serde_json::json!(
        candidates.into_iter().map(|i| i as u64).collect::<Vec<u64>>()
    );
    state.data["pending_tag"] = serde_json::Value::Null;
    ask_next(principal, state, &lead)
}

/// The turn after a loss: whatever they type is the name of the thing, unless
/// it is a bare yes/no (they are answering the last question again) or a skip.
/// A name she does not know goes into their book with the tags the round's
/// answers gave it, so the next round can guess it.
fn name_thing(principal: &str, mut state: GameState, text: &str) -> Draft {
    let bank = bank_of(principal);
    let raw = text.trim().trim_matches(['"', '\'', '.', '!']).trim();

    if is_skip(raw) {
        state.data["awaiting_thing"] = serde_json::json!(false);
        save(principal, &state);
        return Draft {
            text: "Fair enough — that one stays a mystery. Say \"play again\" any time. 💙".to_string(),
            source: "games:20q_reveal_skipped",
        };
    }

    // "yes" / "no" is not a name: they are still answering the last question.
    if parse_answer(raw).is_some() {
        return Draft {
            text: "Just the name — what was it? 💙".to_string(),
            source: "games:20q_name_again",
        };
    }

    if raw.chars().count() > MAX_NAME_CHARS {
        return Draft {
            text: "Shorter — what was it, in a word or two? 💙".to_string(),
            source: "games:20q_name_again",
        };
    }

    // A thing she already knows: learn from it, no new entry.
    if let Some(idx) = thing_named(raw, &bank) {
        learn_from_round(principal, idx, &state, &bank);
        let name = bank[idx].0.clone();
        state.data["awaiting_thing"] = serde_json::json!(false);
        save(principal, &state);
        return Draft {
            text: format!(
                "{name} — of course it was. You had me, and I'm glad you did. Rematch? 💙"
            ),
            source: "games:20q_learned",
        };
    }

    // A new one: keep it, with the tags the answers gave it.
    let name = with_article(raw);
    let tags = tags_from_log(&state);
    let mut book = learned_of(principal);
    let already = book.iter().position(|t| t.name.eq_ignore_ascii_case(&name));
    let learned = tags.len();
    match already {
        Some(i) => book[i].tags = tags,
        None if book.len() < MAX_LEARNED => book.push(LearnedThing {
            name: name.clone(),
            tags,
        }),
        None => {
            // The book is full: she confirms and says so rather than growing
            // without a bound.
            state.data["awaiting_thing"] = serde_json::json!(false);
            save(principal, &state);
            return Draft {
                text: format!(
                    "{name} — got it. Fair play, you beat me with that one. My book is full for now, so I'll hold it in my head rather than in writing. Rematch? 💙"
                ),
                source: "games:20q_learned",
            };
        }
    }
    save_learned(principal, &book);
    remember_pick(principal, &name);
    state.data["awaiting_thing"] = serde_json::json!(false);
    save(principal, &state);
    Draft {
        text: format!(
            "{name}. Good one — you win that round, no argument. It goes in the book{}, so rematch and I'll know it. 💙",
            if learned > 0 {
                " with what you just told me about it"
            } else {
                ""
            }
        ),
        source: "games:20q_learned_new",
    }
}

// ---------------------------------------------------------------------------
// Trivia
// ---------------------------------------------------------------------------

const TRIVIA: &[(&str, &[&str], &str)] = &[
    ("Which planet is known as the Red Planet?", &["mars"], "Mars — iron oxide dust, basically rust."),
    ("What is the capital of Iceland?", &["reykjavik", "reykjavík"], "Reykjavík, the northernmost capital of a sovereign state."),
    ("How many strings does a standard violin have?", &["4", "four"], "Four — G, D, A, E."),
    ("What year did the Berlin Wall fall?", &["1989"], "1989, on 9 November."),
    ("What is the largest ocean on Earth?", &["pacific"], "The Pacific — bigger than all the land put together."),
    ("Who painted the Mona Lisa?", &["da vinci", "leonardo"], "Leonardo da Vinci, around 1503."),
    ("What gas do plants take in for photosynthesis?", &["carbon dioxide", "co2"], "Carbon dioxide — and they give back oxygen."),
    ("How many minutes are in a full day?", &["1440", "1,440"], "1,440 — 24 × 60."),
    ("What is the hardest natural substance on Earth?", &["diamond"], "Diamond — 10 on the Mohs scale."),
    ("Which country has the most time zones?", &["france"], "France, thanks to its overseas territories — twelve."),
    ("What does HTTP stand for?", &["hypertext transfer protocol"], "HyperText Transfer Protocol."),
    ("Which element has the chemical symbol Fe?", &["iron"], "Iron."),
];

/// Five rounds, in bank order from a caller-specific start, so two people do not
/// get the same five.
fn start_trivia(principal: &str) -> Draft {
    let start = (crate::now() / 1_000_000_000) as usize % TRIVIA.len();
    let queue: Vec<usize> = (0..5).map(|i| (start + i) % TRIVIA.len()).collect();
    let state = GameState {
        kind: "trivia".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"queue": queue, "index": 0}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!(
            "Quiz time! 🎮 Five questions, no pressure. Question 1 of 5:\n\n{}",
            TRIVIA[queue[0]].0
        ),
        source: "games:trivia_start",
    }
}

fn answer_trivia(principal: &str, mut state: GameState, text: &str) -> Draft {
    let t = text.to_lowercase();
    let queue: Vec<usize> = state
        .data
        .get("queue")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_u64()).map(|v| v as usize).collect())
        .unwrap_or_default();
    let index = state
        .data
        .get("index")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    if queue.is_empty() {
        clear(principal);
        return Draft {
            text: "That quiz went sideways on my side — say \"trivia\" and I'll deal a fresh one. 💙".to_string(),
            source: "games:trivia_lost",
        };
    }
    let qi = queue[index.min(queue.len() - 1)];
    let (question, answers, fact) = TRIVIA[qi];
    let _ = question;
    let correct = answers.iter().any(|a| t.contains(a));
    if correct {
        state.score += 1;
    }
    let next = index + 1;
    state.step = (next + 1) as u32;
    state.data["index"] = serde_json::json!(next);

    if next >= queue.len() {
        let score = state.score;
        let verdict = match score {
            5 => "Five for five — okay, show-off 😏",
            4 => "Four out of five, that's strong!",
            0 | 1 => "Rough round — rematch?",
            _ => "Solid. Rematch?",
        };
        let prefix = if correct {
            "Yes!".to_string()
        } else {
            format!("Close — it was {}.", answers[0])
        };
        return finish(
            principal,
            state,
            format!(
                "{prefix}\n\n{fact}\n\nFinal score: {score}/{}. {verdict} 💙",
                queue.len()
            ),
            "games:trivia_end",
        );
    }
    let score = state.score;
    save(principal, &state);
    Draft {
        text: format!(
            "{}\n\n{fact}\n\nScore {score}/{}. Question {} of {}:\n\n{}",
            if correct { "Yes! ✅" } else { "Nope." },
            queue.len(),
            next + 1,
            queue.len(),
            TRIVIA[queue[next]].0
        ),
        source: "games:trivia_next",
    }
}

// ---------------------------------------------------------------------------
// Would You Rather
// ---------------------------------------------------------------------------

const WYR: &[(&str, &str)] = &[
    ("never be late again", "never be bored again"),
    ("have a rewind button for your life", "a pause button"),
    ("only listen to music from before 1990", "only music released after 2020"),
    ("always know what people really think", "never know"),
    ("work four long days", "five short ones"),
    ("live somewhere it snows", "somewhere it never does"),
    ("have perfect memory", "perfect intuition"),
    ("be able to fly slowly", "teleport once a day"),
];

fn start_wyr(principal: &str) -> Draft {
    let start = (crate::now() / 1_000_000_000) as usize % WYR.len();
    let state = GameState {
        kind: "wyr".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"next": start, "seen": []}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!(
            "Ooh I love these. 🎮 Would you rather {} — or {}?",
            WYR[start].0, WYR[start].1
        ),
        source: "games:wyr_start",
    }
}

/// Which side of a pair an answer picked: 0 for the first, 1 for the second,
/// `None` when she genuinely cannot tell (and then she asks, instead of
/// pretending the answer was the second one).
fn wyr_pick(t: &str, first: &str, second: &str) -> Option<usize> {
    let w = words_of(t);
    let has = |set: &[&str]| w.iter().any(|x| set.iter().any(|s| s == x));
    if has(&["second", "latter", "two", "2"]) {
        return Some(1);
    }
    // "one" is left out on purpose: "the one where I can fly" describes the
    // second side, and only the content words know that.
    if has(&["first", "former", "1"]) {
        return Some(0);
    }
    // Otherwise go by the words that belong to only one side.
    let score = |option: &str| {
        let words = words_of(option);
        words
            .iter()
            .filter(|x| x.len() > 3 && !["have", "with", "your", "that", "never", "only", "some"].contains(&x.as_str()))
            .filter(|x| w.contains(x))
            .count()
    };
    let a = score(first);
    let b = score(second);
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

fn answer_wyr(principal: &str, mut state: GameState, text: &str) -> Draft {
    let next = state
        .data
        .get("next")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize
        % WYR.len();
    let (first, second) = WYR[next];
    let Some(pick) = wyr_pick(text, first, second) else {
        return Draft {
            text: format!("I need a side — {first}, or {second}? 💙"),
            source: "games:wyr_retry",
        };
    };
    let chosen = if pick == 0 { first } else { second };

    let seen = state
        .data
        .get("seen")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        + 1;
    state.data["seen"] = serde_json::json!(seen);
    state.data["last"] = serde_json::json!(chosen);
    state.step = seen as u32;

    // Five rounds, then she lets it go.
    if seen >= 5 {
        return finish(
            principal,
            state,
            format!(
                "{chosen}. Noted. Five rounds — you're more decisive than most people I ask. Another five, or something else? 💙"
            ),
            "games:wyr_end",
        );
    }

    let next_idx = (next + 1) % WYR.len();
    state.data["next"] = serde_json::json!(next_idx);
    save(principal, &state);
    let reaction = match (seen + pick as u64) % 3 {
        0 => "Interesting. I'd have gone the other way, but okay.",
        1 => "Fair. I can respect that one.",
        _ => "See, that's the answer I'd have given too.",
    };
    Draft {
        text: format!(
            "{chosen} — {reaction}\n\nWould you rather {} — or {}?",
            WYR[next_idx].0, WYR[next_idx].1
        ),
        source: "games:wyr_next",
    }
}

// ---------------------------------------------------------------------------
// Mad Libs
// ---------------------------------------------------------------------------

struct MadLib {
    title: &'static str,
    parts: &'static [&'static str],
    /// The page, with one `{}` per part, in order. A test checks the count, so
    /// the round cannot promise five words and use three again.
    story: &'static str,
}

/// Five words in, five words on the page. (Until 2026-12-13 the stories had
/// three blank slots for five parts, so two words the player gave were silently
/// dropped — the opener promised a page it could not fill.)
const MADLIBS: &[MadLib] = &[
    MadLib {
        title: "The Standup",
        parts: &["a plural noun", "an adjective", "a verb ending in -ing", "a body part", "a number"],
        story: "Every morning the whole team gathers around the {}, and our manager, who is {}, spends ten minutes {} before pointing at the {} on the whiteboard. By the end we have {} action items and no idea what happened.",
    },
    MadLib {
        title: "Moving Day",
        parts: &["a noun", "a verb", "an adjective", "a piece of furniture", "an animal"],
        story: "Moving day started with a {} that nobody could {}. By noon the truck was {} and the {} was stuck in the doorway, with a {} watching from the yard.",
    },
];

fn start_madlibs(principal: &str) -> Draft {
    let idx = ((crate::now() / 1_000_000_000) as usize) % MADLIBS.len();
    let state = GameState {
        kind: "madlibs".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"lib": idx, "filled": [], "need": 0}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!(
            "Mad Libs! 🎮 \"{}\" — give me a word each time and I'll assemble the mess.\n\nFirst: {}.",
            MADLIBS[idx].title, MADLIBS[idx].parts[0]
        ),
        source: "games:madlibs_start",
    }
}

fn answer_madlibs(principal: &str, mut state: GameState, text: &str) -> Draft {
    let idx = state
        .data
        .get("lib")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    let lib = &MADLIBS[idx.min(MADLIBS.len() - 1)];
    let mut filled: Vec<String> = state
        .data
        .get("filled")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default();
    let word = text.trim().trim_matches(|c: char| c == '"' || c == '\'').to_string();
    if word.is_empty() {
        return Draft {
            text: "I need a word for that one. 💙".to_string(),
            source: "games:madlibs_retry",
        };
    }
    filled.push(word);
    state.data["filled"] = serde_json::json!(filled);
    state.step = filled.len() as u32 + 1;

    if filled.len() < lib.parts.len() {
        save(principal, &state);
        return Draft {
            text: format!("Got it. Next: {}.", lib.parts[filled.len()]),
            source: "games:madlibs_next",
        };
    }

    // Assemble: one filled word per `{}`, in the order they were given.
    let mut out = String::new();
    for (i, chunk) in lib.story.split("{}").enumerate() {
        out.push_str(chunk);
        if let Some(word) = filled.get(i) {
            out.push('*');
            out.push_str(word);
            out.push('*');
        }
    }
    finish(
        principal,
        state,
        format!(
            "Here it is — \"{}\":\n\n{}\n\nAnother one? Say \"mad libs\" 💙",
            lib.title, out
        ),
        "games:madlibs_end",
    )
}

// ---------------------------------------------------------------------------
// Text Adventure
// ---------------------------------------------------------------------------

struct Room {
    id: &'static str,
    name: &'static str,
    text: &'static str,
    exits: &'static [(&'static str, &'static str)],
    item: Option<&'static str>,
}

const ROOMS: &[Room] = &[
    Room {
        id: "porch",
        name: "the porch",
        text: "A screen door hangs open. There is a keypad by the door and a path north into a garden.",
        exits: &[("north", "garden"), ("in", "hall")],
        item: Some("a bent key"),
    },
    Room {
        id: "garden",
        name: "the garden",
        text: "Tomato plants gone wild, and a shed with a padlock. The path runs south back to the porch.",
        exits: &[("south", "porch"), ("shed", "shed")],
        item: None,
    },
    Room {
        id: "shed",
        name: "the shed",
        text: "It smells of gasoline and old rope. A storm lantern sits on the bench.",
        exits: &[("out", "garden")],
        item: Some("a storm lantern"),
    },
    Room {
        id: "hall",
        name: "the hall",
        text: "A dark hallway. On the keypad by the front door, four digits are worn smooth. The stairs go up.",
        exits: &[("out", "porch"), ("up", "attic")],
        item: None,
    },
    Room {
        id: "attic",
        name: "the attic",
        text: "Dust, a trunk, and a window that looks out over the garden. The stairs go down.",
        exits: &[("down", "hall")],
        item: Some("a brass telescope"),
    },
];

fn room(id: &str) -> &'static Room {
    ROOMS.iter().find(|r| r.id == id).unwrap_or(&ROOMS[0])
}

const ADVENTURE_OPEN: &str = "You're on the porch of a house that shouldn't be empty. The door is open.\n\nYou can look, go north/south/up/down/out/in, take something, or check your inventory. Say \"stop\" when you've had enough.";

fn start_adventure(principal: &str) -> Draft {
    let state = GameState {
        kind: "adventure".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"room": "porch", "inventory": [], "taken": []}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!("🏚️ {ADVENTURE_OPEN}\n\n{}", room("porch").text),
        source: "games:adventure_start",
    }
}

fn answer_adventure(principal: &str, mut state: GameState, text: &str) -> Draft {
    let t = text.to_lowercase().trim().to_string();
    let here_id = state
        .data
        .get("room")
        .and_then(|v| v.as_str())
        .unwrap_or("porch")
        .to_string();
    let here = room(&here_id);
    let mut inventory: Vec<String> = state
        .data
        .get("inventory")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default();
    state.step += 1;

    // Look / inventory: no movement, always free.
    if t.contains("look") || t == "l" {
        save(principal, &state);
        return Draft {
            text: format!("{} — {}", here.name, here.text),
            source: "games:adventure_look",
        };
    }
    if t.contains("inventory") || t == "i" || t.contains("what do i have") {
        save(principal, &state);
        return Draft {
            text: if inventory.is_empty() {
                "Your pockets are empty.".to_string()
            } else {
                format!("You're carrying: {}.", inventory.join(", "))
            },
            source: "games:adventure_inventory",
        };
    }

    // Take.
    if t.starts_with("take ") || t.starts_with("get ") || t.starts_with("grab ") {
        let Some(item) = here.item else {
            save(principal, &state);
            return Draft {
                text: "There's nothing here worth carrying.".to_string(),
                source: "games:adventure_nothing",
            };
        };
        if inventory.iter().any(|i| i == item) {
            save(principal, &state);
            return Draft {
                text: format!("You already have {item}."),
                source: "games:adventure_have",
            };
        }
        inventory.push(item.to_string());
        state.data["inventory"] = serde_json::json!(inventory.clone());
        save(principal, &state);
        return Draft {
            text: format!("Taken: {item}."),
            source: "games:adventure_take",
        };
    }

    // Movement, in any of the shapes people type ("go north", "north", "n").
    let dir = ["north", "south", "east", "west", "up", "down", "out", "in", "shed"]
        .iter()
        .find(|d| t.contains(*d) || t == &d[..1])
        .copied();
    let Some(dir) = dir else {
        save(principal, &state);
        return Draft {
            text: format!(
                "I didn't catch that as an action. From {}, you can go {}.",
                here.name,
                here.exits.iter().map(|(d, _)| *d).collect::<Vec<_>>().join(", ")
            ),
            source: "games:adventure_unknown",
        };
    };
    match here.exits.iter().find(|(d, _)| *d == dir) {
        Some((_, to)) => {
            let next = room(to);
            state.data["room"] = serde_json::json!(next.id);
            save(principal, &state);
            Draft {
                text: format!("You go {dir}.\n\n{} — {}", next.name, next.text),
                source: "games:adventure_move",
            }
        }
        None => {
            save(principal, &state);
            Draft {
                text: format!(
                    "You can't go {dir} from {}. Exits: {}.",
                    here.name,
                    here.exits.iter().map(|(d, _)| *d).collect::<Vec<_>>().join(", ")
                ),
                source: "games:adventure_blocked",
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Story Collab
// ---------------------------------------------------------------------------

const STORY_OPEN: &[&str] = &[
    "The elevator stopped between floors and the lights went amber.",
    "The radio crackled, and the voice on it knew her name.",
    "Every clock in the house struck the same wrong hour.",
];

const STORY_TURNS: &[&str] = &[
    "Then the door opened on a room that wasn't there a minute ago.",
    "Nobody said anything for a while, which was the loudest thing that could have happened.",
    "She wrote down the first word that came to mind, and the paper got warm.",
    "Outside, the street lights went out one by one, in order, toward the house.",
    "The dog came back with something in its mouth that it had definitely not found in the yard.",
];

fn start_story(principal: &str) -> Draft {
    let idx = ((crate::now() / 1_000_000_000) as usize) % STORY_OPEN.len();
    let state = GameState {
        kind: "story".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"lines": [STORY_OPEN[idx]]}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!(
            "Story time 🎮 You write a line, I write the next one, no plot allowed to make sense early.\n\n{}\n\nYour turn.",
            STORY_OPEN[idx]
        ),
        source: "games:story_start",
    }
}

fn answer_story(principal: &str, mut state: GameState, text: &str) -> Draft {
    // Her half of a collaboration: she answers *their* line, so the reply has to
    // carry what they wrote. (Until 2026-12-13 she ignored it and wrote blind,
    // which made "collab" a monologue with two authors.)
    let theirs = text.trim().trim_end_matches(['.', '!', '?']).to_string();
    let turn = state.step as usize;
    let mine = STORY_TURNS[(turn - 1) % STORY_TURNS.len()];
    let mut lines = state
        .data
        .get("lines")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    lines.push(serde_json::json!(theirs));
    let written = lines.len() + 1; // hers is not stored, only counted
    state.data["lines"] = serde_json::json!(lines);
    state.step += 1;
    save(principal, &state);

    let mut reply = String::new();
    if !theirs.is_empty() {
        reply.push_str(&format!("\"{theirs}.\" That's a good turn.\n\n"));
    }
    reply.push_str(mine);
    if written >= 12 {
        reply.push_str("\n\nWe've got a story going. Keep writing, or say \"stop\" and I'll leave it where it is. 💙");
    }
    Draft {
        text: reply,
        source: "games:story_turn",
    }
}

// ---------------------------------------------------------------------------
// D&D Lite
// ---------------------------------------------------------------------------

/// Three doors and a boss: short, always losable, and every outcome is a roll the
/// test can pin down.
const DND_SCENES: &[&str] = &[
    "The tavern door swings shut behind you. A hooded figure slides a map across the table: three marks, no explanation.",
    "A bridge over a black river. Something under it is breathing in time with the water.",
    "The keep's lower hall. Torches, and a door that is already open.",
    "The vault. Whatever has been waiting here has been waiting a long time.",
];

/// Hit points after a roll of `roll` (1–20) against `danger` (a DC).
fn resolve(roll: u32, danger: u32) -> (i64, &'static str) {
    if roll >= danger + 5 {
        (1, "Clean. Whatever it was, it isn't now.")
    } else if roll >= danger {
        (0, "You get through, but it costs you something.")
    } else {
        (-2, "That went badly. You're hurt.")
    }
}

fn start_dnd(principal: &str) -> Draft {
    let state = GameState {
        kind: "dnd".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"hp": 10, "max_hp": 10, "scene": 0}),
        started_at: crate::now(),
    };
    save(principal, &state);
    Draft {
        text: format!(
            "🎲 Dungeon master hat on. You're a level-one adventurer with 10 hit points — pick a class: fighter, rogue, or wizard.\n\n{}",
            DND_SCENES[0]
        ),
        source: "games:dnd_start",
    }
}

fn answer_dnd(principal: &str, mut state: GameState, text: &str, roll: u32) -> Draft {
    let t = text.to_lowercase();
    let scene = state.data.get("scene").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let mut hp = state.data.get("hp").and_then(|v| v.as_i64()).unwrap_or(10);
    let max_hp = state.data.get("max_hp").and_then(|v| v.as_i64()).unwrap_or(10);

    // The first answer is the class, not an action. Anything else is taken as
    // the fighter, and she says so rather than silently deciding.
    if state.data.get("class").is_none() {
        let class = if t.contains("rogue") {
            "rogue"
        } else if t.contains("wizard") || t.contains("mage") {
            "wizard"
        } else {
            "fighter"
        };
        state.data["class"] = serde_json::json!(class);
        save(principal, &state);
        return Draft {
            text: format!(
                "A {class}, then. Tell me what you do and I'll roll for it.\n\n{}",
                DND_SCENES[scene]
            ),
            source: "games:dnd_class",
        };
    }

    let danger = 8 + (scene as u32) * 3;
    let d20 = roll % 20 + 1;
    let (delta, outcome) = resolve(d20, danger);
    hp = (hp + delta).min(max_hp);
    state.step += 1;
    let next_scene = scene + 1;
    state.data["hp"] = serde_json::json!(hp);
    state.data["scene"] = serde_json::json!(next_scene);

    if hp <= 0 {
        return finish(
            principal,
            state,
            format!(
                "You rolled {d20} against {danger} — {outcome}\n\nThat's it, you're down, and the dice did that, not you. New character? 💙"
            ),
            "games:dnd_defeat",
        );
    }
    if next_scene >= DND_SCENES.len() {
        return finish(
            principal,
            state,
            format!(
                "You rolled {d20} against {danger} — {outcome}\n\nThat's the vault, and that's the end of it. {hp}/{max_hp} hit points left. 🎲 Well run — again? 💙"
            ),
            "games:dnd_victory",
        );
    }
    save(principal, &state);
    Draft {
        text: format!(
            "You rolled {d20} against {danger} — {outcome}\n\nHP {hp}|{max_hp}. {}",
            DND_SCENES[next_scene]
        ),
        source: "games:dnd_turn",
    }
}

// ---------------------------------------------------------------------------
// Board games: the saved position and the play counts
// ---------------------------------------------------------------------------
//
// Chess and Checkers are drawn in the tab (a real move generator there gives
// legality); the canister keeps the position so a reload does not lose the game,
// and the counts the Game Station shows ("12 games, 5 won").

const MAX_BOARD_BYTES: usize = 16 * 1024;

pub fn save_position(principal: &str, kind: &str, state: &str) -> Result<String, String> {
    let kind = kind.trim().to_lowercase();
    if !matches!(kind.as_str(), "chess" | "checkers") {
        return Err("That is not a board game I keep.".to_string());
    }
    if state.len() > MAX_BOARD_BYTES {
        return Err("That position is too large to keep.".to_string());
    }
    // It has to be JSON: a malformed blob would break the tab on reload.
    serde_json::from_str::<serde_json::Value>(state)
        .map_err(|_| "That position is not valid JSON.".to_string())?;
    let doc = serde_json::json!({
        "kind": kind,
        "state": state,
        "updated_at": crate::now(),
    });
    with(|m| store::put(m, &format!("board:{principal}"), &doc.to_string()));
    Ok(doc.to_string())
}

pub fn load_position(principal: &str) -> Option<String> {
    with(|m| store::get(m, &format!("board:{principal}")))
}

/// One finished game, as the Game Station's counters see it.
pub fn record_result(principal: &str, kind: &str, result: &str) -> Result<String, String> {
    let kind = kind.trim().to_lowercase();
    if !matches!(kind.as_str(), "chess" | "checkers" | "20q" | "trivia" | "wyr" | "madlibs" | "adventure" | "story" | "dnd") {
        return Err("That is not a game I track.".to_string());
    }
    if !matches!(result, "win" | "loss" | "draw") {
        return Err("A result is win, loss or draw.".to_string());
    }
    let key = format!("stats:{principal}");
    let mut stats: serde_json::Value = with(|m| store::get(m, &key))
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    let games = stats
        .get(&kind)
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        + 1;
    let wins = stats
        .get(&format!("{kind}_wins"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        + if result == "win" { 1 } else { 0 };
    stats[&kind] = serde_json::json!(games);
    stats[&format!("{kind}_wins")] = serde_json::json!(wins);
    with(|m| store::put(m, &key, &stats.to_string()));
    Ok(stats.to_string())
}

pub fn stats(principal: &str) -> String {
    with(|m| store::get(m, &format!("stats:{principal}")))
        .unwrap_or_else(|| "{}".to_string())
}

// ---------------------------------------------------------------------------
// Entry, exit, dispatch
// ---------------------------------------------------------------------------

/// Games a message can start, and the phrases that start them. Checked only when
/// no game is already running.
fn game_to_start(t: &str) -> Option<&'static str> {
    let table: &[(&str, &[&str])] = &[
        ("20q", &["20 questions", "twenty questions", "guess what i'm thinking", "guess what im thinking"]),
        ("trivia", &["trivia", "quiz me", "quiz game", "ask me questions"]),
        ("wyr", &["would you rather"]),
        ("madlibs", &["mad libs", "madlibs", "mad lib"]),
        ("adventure", &["adventure game", "text adventure", "play an adventure", "let's adventure", "zork"]),
        ("story", &["story collab", "write a story", "let's write a story", "story game", "collab story"]),
        ("dnd", &["dungeon master", "d&d", "dnd", "be my dm", "play d and d"]),
    ];
    table
        .iter()
        .find(|(_, cues)| cues.iter().any(|c| t.contains(c)))
        .map(|(kind, _)| *kind)
}

/// Out of the game, in any of the ways people actually say it — and at any
/// point, because the check runs before every turn is dispatched. A longer
/// sentence only counts when the whole sentence is an exit ("stop the deploy"
/// still belongs to the brain, not the game).
fn is_exit(raw: &str) -> bool {
    let cleaned = raw
        .trim()
        .trim_end_matches(['.', '!', '?', ','])
        .to_lowercase();
    let t = cleaned.trim();
    if matches!(
        t,
        "stop" | "done" | "quit" | "end game" | "exit" | "back to normal" | "back to chat"
            | "i'm done" | "im done" | "i am done" | "we're done" | "were done"
            | "end it" | "stop it" | "quit it" | "no more game" | "no more games"
            | "let's stop" | "lets stop" | "stop the game" | "quit the game" | "end the game"
            | "stop playing" | "quit playing" | "i quit" | "i'm out" | "im out"
            | "that's enough" | "thats enough" | "enough" | "stop game" | "cancel game"
    ) {
        return true;
    }
    // Filler around a single exit word still counts ("i want to stop",
    // "okay, stop the game"), but a sentence with content does not ("stop the
    // deploy", "stop by the store later").
    const FILLER: &[&str] = &[
        "please", "just", "ok", "okay", "i", "want", "to", "let", "lets", "can", "we", "now",
        "tia", "the", "game", "this", "that", "playing", "it", "already", "be", "very",
        "much", "for", "and", "go", "back", "fine", "no", "more", "a", "is", "im",
    ];
    let core: Vec<String> = words_of(t)
        .into_iter()
        .filter(|w| !FILLER.contains(&w.as_str()))
        .collect();
    matches!(
        core.join(" ").as_str(),
        "stop" | "quit" | "done" | "end" | "exit" | "enough"
    )
}

/// "Play again" after a finished round, whatever the game was.
fn is_restart(raw: &str) -> bool {
    let t = raw.trim().to_lowercase();
    t.contains("again")
        || t.contains("rematch")
        || t.contains("another one")
        || t.contains("one more")
        || t.contains("new game")
        || t.contains("another round")
        || t.contains("play another")
}

fn start(principal: &str, kind: &str) -> Draft {
    match kind {
        "20q" => start_20q(principal),
        "trivia" => start_trivia(principal),
        "wyr" => start_wyr(principal),
        "madlibs" => start_madlibs(principal),
        "adventure" => start_adventure(principal),
        "story" => start_story(principal),
        "dnd" => start_dnd(principal),
        _ => Draft {
            text: "Pick one: 20 questions, trivia, would you rather, mad libs, text adventure, or a story. 💙".to_string(),
            source: "games:unknown",
        },
    }
}

/// The one entry point `process()` calls before routing: a game start, a game
/// turn, or nothing (in which case the normal brain answers).
pub fn intercept(ctx: &RequestContext, text: &str) -> Option<Draft> {
    let principal = ctx.caller.to_text();
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return None;
    }

    if let Some(state) = state_of(&principal) {
        if is_finished(&state) {
            // After a loss she asks what it was; the answer is what she learns
            // from, so it is read before "play again" or anything else.
            if awaiting_thing(&state) && state.kind == "20q"
                && !is_restart(&t)
            {
                return Some(name_thing(&principal, state, text));
            }
            // A finished round is kept only so "play again" knows what to
            // restart and so an exit still gets a clean goodbye; anything else
            // ends it and goes back to the brain.
            if is_exit(&t) {
                clear(&principal);
                return Some(Draft {
                    text: "That was fun — done! What else can I help with? 💙".to_string(),
                    source: "games:exit",
                });
            }
            if is_restart(&t) {
                return Some(start(&principal, &state.kind));
            }
            clear(&principal);
        } else {
            if is_restart(&t) && t.contains("play") {
                return Some(start(&principal, &state.kind));
            }
            // Asking for a game by name during a round switches to it: "let's
            // play trivia" in the middle of 20 Questions should not be read as
            // a bad yes/no answer.
            if let Some(kind) = game_to_start(&t) {
                return Some(start(&principal, kind));
            }
            if is_exit(&t) {
                clear(&principal);
                return Some(Draft {
                    text: "That was fun — done! What else can I help with? 💙".to_string(),
                    source: "games:exit",
                });
            }
            return Some(match state.kind.as_str() {
                "20q" => answer_20q(&principal, state, text),
                "trivia" => answer_trivia(&principal, state, text),
                "wyr" => answer_wyr(&principal, state, text),
                "madlibs" => answer_madlibs(&principal, state, text),
                "adventure" => answer_adventure(&principal, state, text),
                "story" => answer_story(&principal, state, text),
                "dnd" => answer_dnd(&principal, state, text, (crate::now() % 20) as u32),
                _ => {
                    clear(&principal);
                    Draft {
                        text: "That game got lost in a reload — want to start a new one? 💙".to_string(),
                        source: "games:lost",
                    }
                }
            });
        }
    }

    // "stop" outside a game is not ours to swallow.
    let kind = game_to_start(&t)?;
    Some(start(&principal, kind))
}

/// Tia's voice for the board games (Chess, Checkers). Called by the tab after a
/// move; a query, so it costs no update cycles.
pub fn line(kind: &str, situation: &str) -> String {
    let kind = kind.to_lowercase();
    let s = situation.to_lowercase();
    let table: &[(&[&str], &str)] = match kind.as_str() {
        "checkers" => &[
            (&["win"], "GG! You got me this time 😤"),
            (&["lose", "checkmate"], "Got you 😏 Rematch?"),
            (&["capture"], "Ooh, taking pieces. Didn't see that coming 👀"),
            (&["king"], "Crowned. That's trouble for me."),
            (&["hint", "stuck"], "Look two moves ahead — the back row is where I'm thin."),
            (&["move"], "Okay, your move. I'm watching 😏"),
        ],
        _ => &[
            (&["win"], "GG! You got me this time 😤"),
            (&["lose", "checkmate"], "Checkmate! Better luck next time 😏"),
            (&["check"], "Careful — you're in check. That's not a suggestion 👀"),
            (&["capture"], "Ooh nice! Didn't see that coming 👀"),
            (&["hint", "stuck"], "Pro tip: control the center early game."),
            (&["blunder", "hanging"], "Uhh, you sure about that? Your queen is hanging…"),
            (&["move"], "Okay. Your move — I'm watching 😏"),
        ],
    };
    table
        .iter()
        .find(|(cues, _)| cues.iter().any(|c| s.contains(c)))
        .map(|(_, line)| (*line).to_string())
        .unwrap_or_else(|| "Your move 😏".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(kind: &str, data: serde_json::Value) -> GameState {
        GameState {
            kind: kind.into(),
            step: 1,
            score: 0,
            data,
            started_at: 0,
        }
    }

    /// What a player holding `thing` would answer to the question on the table.
    fn honest_answer(state: &GameState, bank: &[(String, Vec<String>)], thing: usize) -> String {
        if let Some(g) = state.data.get("pending_guess").and_then(|v| v.as_u64()) {
            return if g as usize == thing {
                "yes".to_string()
            } else {
                "no".to_string()
            };
        }
        let tag = state
            .data
            .get("pending_tag")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        if bank[thing].1.iter().any(|t| t == tag) {
            "yes".to_string()
        } else {
            "no".to_string()
        }
    }

    fn index_of(principal: &str, name: &str) -> usize {
        bank_of(principal)
            .iter()
            .position(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is not in the bank"))
    }

    /// Play a whole round headlessly, answering as the thing called `name`, and
    /// hand back the last thing she said plus the questions she spent.
    fn play_20q(principal: &str, name: &str) -> (Draft, u64) {
        clear(principal);
        let mut d = start_20q(principal);
        let bank = bank_of(principal);
        let thing = index_of(principal, name);
        let mut guard = 0;
        loop {
            guard += 1;
            assert!(guard <= 30, "the round never concluded: {}", d.text);
            let state = match state_of(principal) {
                Some(s) if !is_finished(&s) => s,
                _ => break,
            };
            let answer = honest_answer(&state, &bank, thing);
            d = answer_20q(principal, state, &answer);
        }
        let asked = state_of(principal).map(|s| count_of(&s)).unwrap_or(0);
        (d, asked)
    }

    #[test]
    fn the_bank_is_wide_and_every_tag_is_real() {
        assert!(
            (40..=60).contains(&THINGS.len()),
            "the bank is {} things; forty to sixty is the range that plays well",
            THINGS.len()
        );
        let mut names: Vec<&str> = THINGS.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        let unique = names.len();
        names.dedup();
        assert_eq!(unique, names.len(), "the bank has a duplicate name");
        for (name, tags) in THINGS {
            assert!(
                tags.len() >= 2,
                "{name} has {} tags; a thing needs at least two to be findable",
                tags.len()
            );
            assert!(!name.is_empty());
            for tag in *tags {
                assert!(is_known_tag(tag), "{name} carries the unknown tag {tag}");
            }
            let mut sorted = tags.to_vec();
            sorted.sort_unstable();
            let before = sorted.len();
            sorted.dedup();
            assert_eq!(before, sorted.len(), "{name} repeats a tag");
        }
        // Every question she can ask has something to land on.
        for (tag, _) in TAG_QUESTIONS {
            assert!(
                THINGS.iter().any(|(_, tags)| tags.contains(tag)),
                "no thing carries the tag {tag}, so that question can never be asked"
            );
        }
    }

    #[test]
    fn a_common_thing_is_guessed_well_inside_the_twenty() {
        // One round per thing, answered honestly. She does not have to win every
        // round in life — but a thing in her book must be reachable, and not by
        // burning all twenty.
        for name in [
            "a dog", "an apple", "the sun", "a bicycle helmet", "a refrigerator", "a penguin",
            "a jacket", "a lamp", "a river", "a television", "a pillow", "a train",
            "a baby", "a hat", "a tree", "a smartphone", "snow", "a chair",
        ] {
            let principal = format!("test-20q-wide-{}", name.replace(' ', "-"));
            let (d, asked) = play_20q(&principal, name);
            assert!(d.text.contains(&format!("It's {name}")), "{name}: {}", d.text);
            assert!(asked <= 15, "{name} took {asked} questions");
        }
    }

    #[test]
    fn she_rarely_runs_out_of_things_that_fit() {
        // A sweep across the bank: no round should end in "you win" — that used
        // to be the normal ending with twenty-four things.
        let mut names: Vec<String> = THINGS
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 4 == 0)
            .map(|(_, (n, _))| (*n).to_string())
            .collect();
        names.push("a pizza".to_string());
        for name in names {
            let principal = format!("test-20q-sweep-{}", name.replace(' ', "-"));
            let (d, _) = play_20q(&principal, &name);
            assert!(
                d.text.contains(&format!("It's {name}")),
                "{name} ended without a guess: {}",
                d.text
            );
        }
    }

    #[test]
    fn twenty_questions_asks_one_question_and_narrows() {
        let principal = "test-20q-narrow";
        clear(principal);
        let d = start_20q(principal);
        // The opener promises she guesses, and the first question is already on
        // the table with a counter.
        assert!(d.text.contains("I guess it"), "{}", d.text);
        assert!(d.text.contains("(1 of 20)"), "{}", d.text);
        let bank = bank_of(principal);
        let state = state_of(principal).expect("a round started");
        let before = candidates_of(&state).len();
        assert_eq!(before, bank.len());

        // "Yes" keeps only the things that carry the tag she asked about.
        let tag = state.data["pending_tag"].as_str().unwrap_or_default().to_string();
        assert!(!tag.is_empty(), "the first question carried no tag: {tag}");
        let d = answer_20q(principal, state, "yes");
        let state = state_of(principal).expect("still playing");
        let after = candidates_of(&state).len();
        assert!(after < before, "a yes did not narrow the field");
        assert!(
            candidates_of(&state)
                .iter()
                .all(|i| tags_at(&bank, *i).iter().any(|t| t == &tag)),
            "a yes kept things that do not have \"{tag}\""
        );
        assert!(d.text.contains("(2 of 20)"), "{}", d.text);
    }

    #[test]
    fn a_second_round_on_the_same_thing_takes_fewer_questions() {
        // The learning claim, measured: same player, same secret, second round.
        for name in ["a bicycle", "a pizza", "an apple", "a jacket", "a refrigerator"] {
            let principal = format!("test-20q-learn-{}", name.replace(' ', "-"));
            clear(&principal);
            let (_, first) = play_20q(&principal, name);
            let (second_text, second) = play_20q(&principal, name);
            assert!(
                second_text.text.contains(&format!("It's {name}")),
                "{name} second round: {}",
                second_text.text
            );
            assert!(
                second < first,
                "{name}: the second round took {second} questions, the first {first}"
            );
        }
    }

    #[test]
    fn a_loss_asks_for_the_name_and_the_name_is_not_yes_or_no() {
        let c = ctx("test-name-bare-yes");
        let principal = c.caller.to_text();
        clear(&principal);
        let state = st(
            "20q",
            serde_json::json!({"candidates": [], "asked": ["alive"], "count": 12,
                "log": [{"tag": "alive", "yes": false}], "ruled_out": [3u64],
                "pending_guess": serde_json::Value::Null, "pending_tag": serde_json::Value::Null,
                "awaiting_thing": true, "done": true}),
        );
        save(&principal, &state);
        for answer in ["yes", "no", "maybe"] {
            let d = intercept(&c, answer).expect("the naming turn is handled");
            assert!(d.text.contains("Just the name"), "{answer} -> {}", d.text);
            assert!(
                awaiting_thing(&state_of(&principal).expect("state kept")),
                "the naming prompt was lost on {answer}"
            );
        }
        // And "yes" did not become a thing in the book.
        assert!(learned_of(&principal).is_empty());
    }

    #[test]
    fn a_named_thing_is_learned_and_guessed_next_round() {
        let c = ctx("test-name-new");
        let principal = c.caller.to_text();
        clear(&principal);
        let state = st(
            "20q",
            serde_json::json!({"candidates": [], "asked": ["indoor", "wood", "alive", "round"], "count": 12,
                "log": [{"tag": "indoor", "yes": true}, {"tag": "wood", "yes": true},
                        {"tag": "alive", "yes": false}, {"tag": "round", "yes": false}],
                "ruled_out": [], "pending_guess": serde_json::Value::Null,
                "pending_tag": serde_json::Value::Null, "awaiting_thing": true, "done": true}),
        );
        save(&principal, &state);

        // The name is taken as given, with the tags the answers gave it.
        let d = intercept(&c, "xylophone").expect("the name is read");
        assert!(d.text.contains("goes in the book"), "{}", d.text);
        let book = learned_of(&principal);
        assert_eq!(book.len(), 1);
        assert_eq!(book[0].name, "a xylophone");
        assert_eq!(book[0].tags, vec!["indoor".to_string(), "wood".to_string()]);

        // It is in play on the next round, and she can actually find it.
        assert!(bank_of(&principal).iter().any(|(n, _)| n == "a xylophone"));
        let (d, asked) = play_20q(&principal, "a xylophone");
        assert!(d.text.contains("It's a xylophone"), "{}", d.text);
        assert!(asked <= 10, "the learned thing took {asked} questions");
    }

    #[test]
    fn naming_an_old_thing_learns_instead_of_adding_it_again() {
        let c = ctx("test-name-known");
        let principal = c.caller.to_text();
        clear(&principal);
        let state = st(
            "20q",
            serde_json::json!({"candidates": [], "asked": ["wheels"], "count": 9,
                "log": [{"tag": "wheels", "yes": true}], "ruled_out": [],
                "pending_guess": serde_json::Value::Null, "pending_tag": serde_json::Value::Null,
                "awaiting_thing": true, "done": true}),
        );
        save(&principal, &state);
        let d = intercept(&c, "it was a bicycle").expect("the name is read");
        assert!(d.text.contains("a bicycle"), "{}", d.text);
        assert!(learned_of(&principal).is_empty(), "a known thing was added to the book");
        assert!(load_picks(&principal).contains_key("a bicycle"));
    }

    #[test]
    fn naming_skips_when_they_do_not_know_either() {
        let c = ctx("test-name-skip");
        let principal = c.caller.to_text();
        clear(&principal);
        let state = st(
            "20q",
            serde_json::json!({"candidates": [], "asked": [], "count": 6, "log": [],
                "ruled_out": [], "pending_guess": serde_json::Value::Null,
                "pending_tag": serde_json::Value::Null, "awaiting_thing": true, "done": true}),
        );
        save(&principal, &state);
        let d = intercept(&c, "never mind").expect("the skip is handled");
        assert!(d.text.contains("stays a mystery"), "{}", d.text);
        assert!(!awaiting_thing(&state_of(&principal).expect("state kept")));
        assert!(learned_of(&principal).is_empty());
    }

    #[test]
    fn asking_for_another_game_mid_round_switches_to_it() {
        let c = ctx("test-switch");
        let principal = c.caller.to_text();
        clear(&principal);
        intercept(&c, "let's play 20 questions").expect("a round starts");
        let d = intercept(&c, "quiz me").expect("the switch is handled");
        assert_eq!(d.source, "games:trivia_start", "{}", d.text);
        assert_eq!(state_of(&principal).map(|s| s.kind), Some("trivia".to_string()));
    }

    #[test]
    fn would_you_rather_hears_which_side_was_chosen() {
        let (first, second) = WYR[6]; // perfect memory / perfect intuition
        assert_eq!(wyr_pick("the first one", first, second), Some(0));
        assert_eq!(wyr_pick("second, obviously", first, second), Some(1));
        // Content, not position: this describes the second side.
        assert_eq!(
            wyr_pick("the one where intuition is perfect", first, second),
            Some(1)
        );
        assert_eq!(wyr_pick("hmm, no idea", first, second), None);

        // The live round: her reply says the chosen side back and deals the next pair.
        clear("test-wyr-heard");
        start_wyr("test-wyr-heard");
        let state = state_of("test-wyr-heard").expect("a round started");
        let asked = WYR[state.data["next"].as_u64().unwrap_or(0) as usize % WYR.len()].1;
        let d = answer_wyr("test-wyr-heard", state, "I'd take the second one");
        assert!(
            d.text.starts_with(asked),
            "she did not say the chosen side back ({asked}): {}",
            d.text
        );
        assert!(d.text.contains("Would you rather"), "{}", d.text);
    }

    #[test]
    fn a_lost_round_ends_asking_what_it_was() {
        let principal = "test-20q-reveal";
        clear(principal);
        let state = st(
            "20q",
            serde_json::json!({"candidates": [0u64, 1, 2], "asked": ["alive"], "count": 20,
                "log": [{"tag": "alive", "yes": false}], "ruled_out": [],
                "pending_guess": 2u64, "pending_tag": serde_json::Value::Null,
                "awaiting_thing": false, "done": false}),
        );
        let d = answer_20q(principal, state, "no");
        assert!(d.text.contains("What was it"), "{}", d.text);
        let state = state_of(principal).expect("the round is kept for the answer");
        assert!(is_finished(&state));
        assert!(awaiting_thing(&state));
    }

    #[test]
    fn twenty_questions_hears_maybe_and_does_not_throw_the_field_away() {
        clear("test-20q-unsure");
        start_20q("test-20q-unsure");
        let state = state_of("test-20q-unsure").expect("a round started");
        let before = candidates_of(&state).len();
        let d = answer_20q("test-20q-unsure", state, "sort of, maybe");
        let state = state_of("test-20q-unsure").expect("still playing");
        assert_eq!(candidates_of(&state).len(), before, "an unsure answer narrowed the field");
        assert!(d.text.contains("keep both open"), "{}", d.text);
    }

    #[test]
    fn twenty_questions_asks_again_instead_of_burning_a_question() {
        clear("test-20q-retry");
        start_20q("test-20q-retry");
        let state = state_of("test-20q-retry").expect("a round started");
        let count = count_of(&state);
        let d = answer_20q("test-20q-retry", state, "what's your favourite colour");
        assert!(d.text.contains("Yes or no"), "{}", d.text);
        let state = state_of("test-20q-retry").expect("still playing");
        assert_eq!(count_of(&state), count, "an unclear answer spent a question");
    }

    #[test]
    fn twenty_questions_takes_a_wrong_guess_and_keeps_going() {
        clear("test-20q-wrong-guess");
        let state = st(
            "20q",
            serde_json::json!({"candidates": [0u64, 1, 2], "asked": ["alive"], "count": 5,
                "pending_tag": serde_json::Value::Null, "pending_guess": 1u64, "done": false}),
        );
        let d = answer_20q("test-20q-wrong-guess", state, "no");
        assert!(d.text.contains("Not a cat"), "{}", d.text);
        let state = state_of("test-20q-wrong-guess").expect("still playing");
        assert!(!candidates_of(&state).contains(&1), "the wrong guess stayed in the field");
    }

    #[test]
    fn trivia_scores_and_advances_then_ends() {
        let state = st("trivia", serde_json::json!({"queue": [0, 1], "index": 0}));
        let d = answer_trivia("test-trivia", state, "Mars!");
        assert!(d.text.contains("Yes"), "{}", d.text);
        assert!(d.text.contains("Score 1/2"), "{}", d.text);
        assert!(d.text.contains("Question 2 of 2"), "{}", d.text);
        // The last question ends the round with a score.
        let state = st("trivia", serde_json::json!({"queue": [0], "index": 0}));
        let d = answer_trivia("test-trivia-2", state, "mars");
        assert!(d.text.contains("Final score: 1/1"), "{}", d.text);
        // A wrong answer is counted as wrong, and still reads the fact back.
        let state = st("trivia", serde_json::json!({"queue": [0], "index": 0}));
        let d = answer_trivia("test-trivia-3", state, "Jupiter");
        assert!(d.text.contains("Final score: 0/1"), "{}", d.text);
        assert!(d.text.contains("Close — it was mars"), "{}", d.text);
    }

    #[test]
    fn every_mad_lib_has_one_blank_per_part() {
        for lib in MADLIBS {
            assert_eq!(
                lib.story.matches("{}").count(),
                lib.parts.len(),
                "\"{}\" does not have one blank per word",
                lib.title
            );
        }
    }

    #[test]
    fn mad_libs_completes_a_round_with_every_word_on_the_page() {
        let words = ["widgets", "grim", "shouting", "elbow", "42"];
        let parts = MADLIBS[0].parts.len();
        assert_eq!(words.len(), parts);
        clear("test-madlibs");
        let mut d = start_madlibs("test-madlibs");
        assert!(d.text.contains("First:"), "{}", d.text);
        for (i, word) in words.iter().enumerate() {
            let state = state_of("test-madlibs").expect("a round in progress");
            d = answer_madlibs("test-madlibs", state, word);
            if i + 1 < parts {
                assert!(d.text.contains("Next:"), "{}", d.text);
            }
        }
        assert!(d.text.contains("The Standup"), "{}", d.text);
        assert!(!d.text.contains("Next:"), "{}", d.text);
        for word in words {
            assert!(d.text.contains(&format!("*{word}*")), "{word} was dropped: {}", d.text);
        }
        assert!(state_of("test-madlibs").map(|s| is_finished(&s)).unwrap_or(false));
    }

    #[test]
    fn trivia_plays_five_questions_to_a_score() {
        clear("test-trivia-round");
        let mut d = start_trivia("test-trivia-round");
        assert!(d.text.contains("Question 1 of 5"), "{}", d.text);
        for played in 0..5 {
            let state = match state_of("test-trivia-round") {
                Some(s) if !is_finished(&s) => s,
                _ => break,
            };
            let queue: Vec<usize> = state.data["queue"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_u64()).map(|v| v as usize).collect())
                .unwrap_or_default();
            let index = state.data["index"].as_u64().unwrap_or(0) as usize;
            let answer = TRIVIA[queue[index.min(queue.len() - 1)]].1[0].to_string();
            d = answer_trivia("test-trivia-round", state, &answer);
            assert!(
                d.text.contains(&format!("Question {} of 5", (played + 2).min(5)))
                    || d.text.contains("Final score"),
                "{}",
                d.text
            );
        }
        assert!(d.text.contains("Final score: 5/5"), "{}", d.text);
        assert!(state_of("test-trivia-round").map(|s| is_finished(&s)).unwrap_or(false));
    }

    fn ctx(name: &str) -> RequestContext {
        RequestContext {
            caller: candid::Principal::self_authenticating(name.as_bytes()),
            ..RequestContext::default()
        }
    }

    #[test]
    fn every_chat_game_quits_on_any_exit_word_at_any_point() {
        for kind in ["20q", "trivia", "wyr", "madlibs", "adventure", "story", "dnd"] {
            for exit in ["stop", "quit", "done", "back to normal", "I'm done", "stop the game"] {
                let c = ctx(&format!("test-exit-{kind}-{exit}"));
                let principal = c.caller.to_text();
                clear(&principal);
                // A round is live (started, and one turn in) before the exit.
                start(&principal, kind);
                let _ = intercept(&c, "yes");
                let d = intercept(&c, exit)
                    .unwrap_or_else(|| panic!("{kind} swallowed \"{exit}\""));
                assert_eq!(d.source, "games:exit", "{kind} on \"{exit}\": {}", d.text);
                assert!(state_of(&principal).is_none(), "{kind} kept its state after \"{exit}\"");
            }
        }
    }

    #[test]
    fn a_normal_sentence_with_stop_in_it_is_not_an_exit() {
        assert!(!is_exit("stop the deploy"));
        assert!(!is_exit("can you stop by the store later and get milk"));
        assert!(is_exit("Stop!"));
        assert!(is_exit("I want to stop"));
    }

    #[test]
    fn a_finished_round_plays_again_and_stops_being_in_progress() {
        let c = ctx("test-replay");
        let principal = c.caller.to_text();
        clear(&principal);
        assert!(intercept(&c, "mad libs").is_some());
        assert!(in_progress(&principal).is_some(), "a live round is not reported");
        // Finish it: five words is a whole round.
        for word in ["hats", "soggy", "running", "knee", "nine"] {
            let state = state_of(&principal).expect("a round in progress");
            answer_madlibs(&principal, state, word);
        }
        assert!(in_progress(&principal).is_none(), "a finished round still reports as live");
        let d = intercept(&c, "play again").expect("play again restarts it");
        assert_eq!(d.source, "games:madlibs_start", "{}", d.text);
        assert!(in_progress(&principal).is_some());
    }

    #[test]
    fn text_adventure_walks_the_map() {
        let state = st("adventure", serde_json::json!({"room": "porch", "inventory": []}));
        let d = answer_adventure("test-adv", state, "go north");
        assert!(d.text.contains("the garden"), "{}", d.text);
        // A direction that is not an exit is refused and the exits are listed.
        let state = st("adventure", serde_json::json!({"room": "porch", "inventory": []}));
        let d = answer_adventure("test-adv", state, "go west");
        assert!(d.text.contains("can't go west"), "{}", d.text);
        // Taking the item and then seeing it in the inventory.
        let state = st("adventure", serde_json::json!({"room": "shed", "inventory": []}));
        let d = answer_adventure("test-adv", state, "take the lantern");
        assert!(d.text.contains("storm lantern"), "{}", d.text);
    }

    #[test]
    fn every_room_exit_lands_on_a_real_room() {
        for r in ROOMS {
            for (dir, to) in r.exits {
                assert!(
                    ROOMS.iter().any(|other| other.id == *to),
                    "{} -> {dir} points at {to}, which is not a room",
                    r.id
                );
            }
        }
    }

    #[test]
    fn a_game_start_is_recognised_in_plain_language() {
        assert_eq!(game_to_start("tia let's play 20 questions"), Some("20q"));
        assert_eq!(game_to_start("quiz me on anything"), Some("trivia"));
        assert_eq!(game_to_start("would you rather be rich or happy"), Some("wyr"));
        assert_eq!(game_to_start("can we do mad libs"), Some("madlibs"));
        assert_eq!(game_to_start("let's play a text adventure"), Some("adventure"));
        assert_eq!(game_to_start("write a story with me"), Some("story"));
        assert_eq!(game_to_start("what's the weather"), None);
    }

    #[test]
    fn stop_gets_out_and_does_not_swallow_a_normal_stop() {
        assert!(is_exit("stop"));
        assert!(is_exit("Done!"));
        assert!(!is_exit("stop the deploy"));
    }

    #[test]
    fn commentary_covers_the_spec_lines() {
        assert!(line("chess", "you win").contains("GG"));
        assert!(line("chess", "checkmate").contains("Checkmate"));
        assert!(line("chess", "hint").contains("center"));
        assert!(line("checkers", "capture").contains("Didn't see that coming"));
        assert_eq!(line("chess", "something else"), "Your move 😏");
    }
}
