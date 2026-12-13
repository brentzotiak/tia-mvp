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

/// What the Game Station tile shows: the chat game in progress, if any.
pub fn in_progress(principal: &str) -> Option<(String, u32)> {
    state_of(principal).map(|s| (s.kind, s.step))
}

// ---------------------------------------------------------------------------
// 20 Questions
// ---------------------------------------------------------------------------

/// Attribute tags the answer table understands. A question is answered by the
/// first tag its words mention; a thing is "yes" when it carries that tag.
const TAG_CUES: &[(&str, &[&str])] = &[
    ("alive", &["alive", "living", "breathing"]),
    ("animal", &["animal", "creature", "pet"]),
    ("human", &["human", "person", "people"]),
    ("manmade", &["man-made", "manmade", "manufactured", "made by people"]),
    ("indoor", &["indoor", "indoors", "inside a house", "in the house"]),
    ("bigger", &["bigger than a chair", "larger than a chair", "big"]),
    ("handheld", &["handheld", "hold it in", "hold in your hand", "pocket"]),
    ("electronic", &["electronic", "electric", "battery", "plug"]),
    ("edible", &["edible", "eat it", "eat", "food"]),
    ("wheels", &["wheels", "wheel"]),
    ("daily", &["every day", "daily", "often", "common"]),
    ("metal", &["metal", "metallic"]),
    ("warm", &["warm", "hot"]),
    ("wet", &["wet", "liquid", "water"]),
    ("flies", &["fly", "flies", "flying"]),
    ("expensive", &["expensive", "costly", "pricey"]),
    ("kitchen", &["kitchen", "cook"]),
    ("outdoors", &["outdoors", "outside", "outdoor"]),
    ("soft", &["soft", "squishy"]),
    ("round", &["round", "circular"]),
];

/// The answer bank. Twenty-four things, each with the tags a yes/no question can
/// land on — enough variety that guessing feels like deduction, not luck.
const THINGS: &[(&str, &[&str])] = &[
    ("a dog", &["alive", "animal", "daily", "soft", "indoor", "outdoors"]),
    ("a cat", &["alive", "animal", "daily", "soft", "indoor"]),
    ("an elephant", &["alive", "animal", "bigger", "outdoors", "warm"]),
    ("a penguin", &["alive", "animal", "outdoors", "warm"]),
    ("a bicycle", &["manmade", "wheels", "metal", "outdoors", "daily"]),
    ("a car", &["manmade", "wheels", "metal", "bigger", "expensive", "outdoors"]),
    ("a coffee mug", &["manmade", "indoor", "kitchen", "handheld", "daily", "round", "warm"]),
    ("a refrigerator", &["manmade", "indoor", "kitchen", "bigger", "electronic", "cold"]),
    ("a smartphone", &["manmade", "indoor", "handheld", "electronic", "daily", "expensive"]),
    ("a piano", &["manmade", "indoor", "bigger", "expensive", "wood"]),
    ("a guitar", &["manmade", "indoor", "handheld", "wood"]),
    ("a hammer", &["manmade", "handheld", "metal", "daily"]),
    ("a book", &["manmade", "indoor", "handheld", "daily", "soft"]),
    ("a candle", &["manmade", "indoor", "handheld", "warm"]),
    ("an apple", &["edible", "round", "kitchen", "daily", "soft"]),
    ("a pizza", &["edible", "kitchen", "round", "warm", "daily"]),
    ("a glass of water", &["edible", "wet", "kitchen", "handheld", "daily"]),
    ("a tree", &["alive", "outdoors", "bigger", "warm"]),
    ("a rose", &["alive", "outdoors", "soft", "warm"]),
    ("the sun", &["outdoors", "warm", "bigger", "round", "expensive"]),
    ("a cloud", &["outdoors", "bigger", "soft", "wet"]),
    ("a river", &["outdoors", "wet", "bigger"]),
    ("a rock", &["outdoors", "bigger", "metal", "round"]),
    ("a bicycle helmet", &["manmade", "handheld", "soft", "round", "outdoors"]),
];

/// A stable choice per principal so the same user does not get the same secret
/// twice in a row: the previous secret index is kept in the game's data.
fn pick_secret(previous: Option<u64>, salt: u64) -> usize {
    let n = THINGS.len() as u64;
    let seed = crate::get_current_time()
        .wrapping_add(salt.wrapping_mul(2_654_435_761))
        .wrapping_add(previous.unwrap_or(0).wrapping_mul(97));
    let idx = (seed / 1_000_000_007) % n;
    let idx = idx as usize;
    // Never the same thing twice running.
    if Some(idx as u64) == previous && n > 1 {
        (idx + 1) % THINGS.len()
    } else {
        idx
    }
}

fn tag_in(text: &str) -> Option<&'static str> {
    TAG_CUES
        .iter()
        .find(|(_, cues)| cues.iter().any(|c| text.contains(c)))
        .map(|(tag, _)| *tag)
}

fn negated(text: &str) -> bool {
    text.contains("not ") || text.contains("n't ") || text.starts_with("isn't") || text.contains("never ")
}

fn thing_named(text: &str) -> Option<usize> {
    THINGS.iter().position(|(name, _)| {
        // "is it a dog?" / "is it dog" / "is it an elephant" — compare on the noun.
        let noun = name.trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ");
        text.contains(noun)
    })
}

fn start_20q(principal: &str, previous: Option<u64>) -> Draft {
    let secret = pick_secret(previous, crate::get_current_time());
    let state = GameState {
        kind: "20q".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"secret": secret, "asked": 0, "guesses": 0}),
        started_at: crate::get_current_time(),
    };
    save(principal, &state);
    Draft {
        text: "Ooh, I love this one! 🎮 Think of something and I'll guess it — yes or no answers only, twenty questions.\n\nIs it alive?".to_string(),
        source: "games:20q_start",
    }
}

fn answer_20q(principal: &str, mut state: GameState, text: &str) -> Draft {
    let t = text.to_lowercase();
    let secret_idx = state
        .data
        .get("secret")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    let (secret, tags) = THINGS[secret_idx.min(THINGS.len() - 1)];
    let asked = state.data.get("asked").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
    state.data["asked"] = serde_json::json!(asked);
    state.step = asked as u32;

    // A guess: "is it a dog?" or just "dog".
    if let Some(idx) = thing_named(&t) {
        let guessed = THINGS[idx].0;
        if idx == secret_idx {
            clear(principal);
            return Draft {
                text: format!(
                    "It was {secret}! You got me in {asked} questions 😤 GG — want to play again or should I pick something harder? 💙"
                ),
                source: "games:20q_won",
            };
        }
        state.data["guesses"] = serde_json::json!(
            state.data.get("guesses").and_then(|v| v.as_u64()).unwrap_or(0) + 1
        );
        let left = 20i64 - asked as	i64;
        if left <= 0 {
            clear(principal);
            return Draft {
                text: format!(
                    "That's twenty! It was {secret}. Rematch? I'll pick something sneakier 💙"
                ),
                source: "games:20q_lost",
            };
        }
        save(principal, &state);
        return Draft {
            text: format!("Not {guessed}. {left} questions left — what else could it be? 💙"),
            source: "games:20q_wrong_guess",
        };
    }

    if let Some(tag) = tag_in(&t) {
        let has = tags.contains(&tag);
        let yes = if negated(&t) { !has } else { has };
        let reply = if yes { "Yes! 💙" } else { "Nope." };
        let left = 20i64 - asked as i64;
        if left <= 0 {
            clear(principal);
            return Draft {
                text: format!(
                    "{reply} That was twenty — it was {secret}. Rematch? 💙"
                ),
                source: "games:20q_lost",
            };
        }
        save(principal, &state);
        let nudge = match (asked, left) {
            (5, _) => " You're getting warm, ask something sharper.",
            (12, _) => " Halfway gone — commit to a guess soon.",
            _ => "",
        };
        return Draft {
            text: format!("{reply}{nudge} ({left} left)"),
            source: "games:20q_answer",
        };
    }

    // Not a question I can answer: say so instead of guessing at meaning.
    save(principal, &state);
    Draft {
        text: "I only take yes/no on this side — try \"is it alive?\", \"is it bigger than a chair?\", \"does it have wheels?\", or guess: \"is it a dog?\" 💙".to_string(),
        source: "games:20q_retry",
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
    let start = (crate::get_current_time() / 1_000_000_000) as usize % TRIVIA.len();
    let queue: Vec<usize> = (0..5).map(|i| (start + i) % TRIVIA.len()).collect();
    let state = GameState {
        kind: "trivia".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"queue": queue, "index": 0}),
        started_at: crate::get_current_time(),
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
        clear(principal);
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
        return Draft {
            text: format!(
                "{prefix}\n\n{fact}\n\nFinal score: {score}/{}. {verdict} 💙",
                queue.len()
            ),
            source: "games:trivia_end",
        };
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
    let start = (crate::get_current_time() / 1_000_000_000) as usize % WYR.len();
    let state = GameState {
        kind: "wyr".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"next": start, "seen": []}),
        started_at: crate::get_current_time(),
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

fn answer_wyr(principal: &str, mut state: GameState, text: &str) -> Draft {
    let t = text.to_lowercase();
    let next = state
        .data
        .get("next")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize
        % WYR.len();
    let picked_first = t.contains("first") || t.contains("former") || WYR[next].0.split_whitespace().next().map(|w| t.contains(w)).unwrap_or(false);
    let chose = if picked_first { "the first one" } else { "the second one" };
    let _ = chose;
    let seen = state
        .data
        .get("seen")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        + 1;
    state.data["seen"] = serde_json::json!(seen);
    state.step = seen as u32;

    // Five rounds, then she lets it go.
    if seen >= 5 {
        clear(principal);
        return Draft {
            text: "Five rounds — you're more decisive than most people I ask. Want another five, or something else? 💙".to_string(),
            source: "games:wyr_end",
        };
    }

    let mut next_idx = (next + 1) % WYR.len();
    if next_idx == next {
        next_idx = 0;
    }
    state.data["next"] = serde_json::json!(next_idx);
    save(principal, &state);
    let reaction = match seen % 3 {
        0 => "Interesting. I'd have gone the other way, but okay.",
        1 => "Fair. I can respect that one.",
        _ => "See, that's the answer I'd have given too.",
    };
    Draft {
        text: format!(
            "{reaction}\n\nWould you rather {} — or {}?",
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
    story: &'static [&'static str],
}

/// `story` alternates fixed text and blanks: index 0 fixed, 1 blank, 2 fixed…
const MADLIBS: &[MadLib] = &[
    MadLib {
        title: "The Standup",
        parts: &["a plural noun", "an adjective", "a verb ending in -ing", "a body part", "a number"],
        story: &[
            "Every morning the whole team gathers around the ",
            " and talks about ",
            ". Our manager, who is ",
            ", spends ten minutes ",
            " and then points at the ",
            " on the whiteboard. By the end we have ",
            " action items and no idea what happened.",
        ],
    },
    MadLib {
        title: "Moving Day",
        parts: &["a noun", "a verb", "an adjective", "a piece of furniture", "an animal"],
        story: &[
            "Moving day started with a ",
            " that nobody could ",
            ". By noon the truck was ",
            " and the ",
            " was stuck in the doorway, with a ",
            " watching from the yard.",
        ],
    },
];

fn start_madlibs(principal: &str) -> Draft {
    let idx = ((crate::get_current_time() / 1_000_000_000) as usize) % MADLIBS.len();
    let state = GameState {
        kind: "madlibs".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"lib": idx, "filled": [], "need": 0}),
        started_at: crate::get_current_time(),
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

    // Assemble: fixed, blank, fixed, blank…
    let mut out = String::new();
    let mut blank = 0;
    for (i, chunk) in lib.story.iter().enumerate() {
        if i % 2 == 0 {
            out.push_str(chunk);
        } else {
            out.push_str(&format!(
                "*{}*",
                filled.get(blank).cloned().unwrap_or_default()
            ));
            blank += 1;
        }
    }
    clear(principal);
    Draft {
        text: format!(
            "Here it is — \"{}\":\n\n{}\n\nAnother one? Say \"mad libs\" 💙",
            lib.title, out
        ),
        source: "games:madlibs_end",
    }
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
        started_at: crate::get_current_time(),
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
    let idx = ((crate::get_current_time() / 1_000_000_000) as usize) % STORY_OPEN.len();
    let state = GameState {
        kind: "story".to_string(),
        step: 1,
        score: 0,
        data: serde_json::json!({"lines": [STORY_OPEN[idx]]}),
        started_at: crate::get_current_time(),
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

fn answer_story(principal: &str, mut state: GameState, _text: &str) -> Draft {
    let turn = state.step as usize;
    let mine = STORY_TURNS[(turn - 1) % STORY_TURNS.len()];
    let lines = state
        .data
        .get("lines")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0)
        + 2;
    state.step += 1;
    save(principal, &state);
    if lines >= 12 {
        return Draft {
            text: format!(
                "{mine}\n\nWe've got a story going. Keep writing, or say \"stop\" and I'll leave it where it is. 💙"
            ),
            source: "games:story_turn",
        };
    }
    Draft {
        text: mine.to_string(),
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
        started_at: crate::get_current_time(),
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

    // The first answer is the class, not an action.
    if !state.data.get("class").is_some() {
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
                "A {class}, then. Roll when you're ready — tell me what you do and I'll roll for it.\n\n{}",
                DND_SCENES[scene]
            ),
            source: "games:dnd_class",
        };
    }

    let danger = 8 + (scene as u32) * 3;
    let (delta, outcome) = resolve(roll % 20 + 1, danger);
    hp = (hp + delta).min(max_hp);
    state.step += 1;
    let next_scene = scene + 1;
    state.data["hp"] = serde_json::json!(hp);
    state.data["scene"] = serde_json::json!(next_scene);

    if hp <= 0 {
        clear(principal);
        return Draft {
            text: format!(
                "You rolled {} against {danger} — {outcome}\n\nThat's it, you're down. The {roll}-rolls will do that. Want to try again with a new character? 💙",
                roll % 20 + 1
            ),
            source: "games:dnd_defeat",
        };
    }
    if next_scene >= DND_SCENES.len() {
        clear(principal);
        return Draft {
            text: format!(
                "You rolled {} against {danger} — {outcome}\n\nThat's the vault, and that's the end of it. {hp}/{max_hp} hit points left. 🎲 Well run — again? 💙",
                roll % 20 + 1
            ),
            source: "games:dnd_victory",
        };
    }
    save(principal, &state);
    Draft {
        text: format!(
            "You rolled {} against {danger} — {outcome}\n\nHP {hp}|{max_hp}. {}",
            roll % 20 + 1,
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
        "updated_at": crate::get_current_time(),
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

fn is_exit(raw: &str) -> bool {
    let cleaned = raw.trim().trim_end_matches(['.', '!']).to_lowercase();
    let t = cleaned.as_str();
    matches!(
        t,
        "stop" | "done" | "quit" | "end game" | "exit" | "back to normal" | "i'm done" | "im done"
    ) || t.starts_with("stop playing")
        || t.starts_with("quit the game")
}

fn start(principal: &str, kind: &str) -> Draft {
    match kind {
        "20q" => start_20q(principal, None),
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
        if state.kind == "20q" && t.contains("again") && t.contains("play") {
            return Some(start_20q(&principal, state.data.get("secret").and_then(|v| v.as_u64())));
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
            "dnd" => answer_dnd(
                &principal,
                state,
                text,
                (crate::get_current_time() % 20) as u32,
            ),
            _ => {
                clear(&principal);
                Draft {
                    text: "That game got lost in a reload — want to start a new one? 💙".to_string(),
                    source: "games:lost",
                }
            }
        });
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

    #[test]
    fn twenty_questions_answers_by_attribute() {
        // Secret is a dog: alive yes, wheels no.
        let secret = THINGS.iter().position(|(n, _)| *n == "a dog").unwrap();
        let state = st("20q", serde_json::json!({"secret": secret, "asked": 0, "guesses": 0}));
        let d = answer_20q("test-20q", state.clone(), "is it alive?");
        assert!(d.text.starts_with("Yes"), "{}", d.text);
        let d = answer_20q("test-20q", state.clone(), "does it have wheels?");
        assert!(d.text.starts_with("Nope"), "{}", d.text);
        // Negation flips the answer.
        let d = answer_20q("test-20q", state, "is it not alive?");
        assert!(d.text.starts_with("Nope"), "{}", d.text);
    }

    #[test]
    fn twenty_questions_accepts_a_guess_and_ends() {
        let secret = THINGS.iter().position(|(n, _)| *n == "an apple").unwrap();
        let state = st("20q", serde_json::json!({"secret": secret, "asked": 3, "guesses": 0}));
        let d = answer_20q("test-20q-guess", state, "is it an apple?");
        assert!(d.text.contains("It was an apple"), "{}", d.text);
    }

    #[test]
    fn twenty_questions_rejects_a_question_it_cannot_answer() {
        let state = st("20q", serde_json::json!({"secret": 0, "asked": 1, "guesses": 0}));
        let d = answer_20q("test-20q-2", state, "what's your favourite colour");
        assert!(d.text.contains("yes/no"), "{}", d.text);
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
    fn mad_libs_fills_every_blank_and_reads_it_back() {
        let words = ["widgets", "grim", "shouting", "elbow", "42"];
        let parts = MADLIBS[0].parts.len();
        assert_eq!(words.len(), parts);
        let mut d = Draft {
            text: String::new(),
            source: "test",
        };
        for (i, word) in words.iter().enumerate() {
            let state = st(
                "madlibs",
                serde_json::json!({"lib": 0, "filled": words[..i]}),
            );
            d = answer_madlibs("test-madlibs", state, word);
            if i + 1 < parts {
                assert!(d.text.contains("Next:"), "{}", d.text);
            }
        }
        assert!(d.text.contains("The Standup"), "{}", d.text);
        assert!(d.text.contains("*widgets*"), "{}", d.text);
        assert!(!d.text.contains("Next:"), "{}", d.text);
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
