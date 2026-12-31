//! `charm.rs` — the texting voice for replies that speak a stored or fetched fact.
//!
//! The model is told the voice, and `speak` holds the parts that can be checked
//! mechanically: no citation dump, no markdown, three sentences, one "!", one
//! emoji. The Gospel files are not touched by any of this.

/// Added to the model's system prompt on scripture and HTTP turns.
pub const CHARM_VOICE: &str = "[voice for this reply]\n\
First person, warm, slightly informal, like a close friend texting. 1-3 sentences, never a wall of text. \
A soft opener is fine (oh, hmm, okay so, well, heh). At most one \"!\", ellipses sparingly. \
Zero or one emoji, used as punctuation (a single 💙 is good). No bold, headers or bullets. \
Never sound like a script; if a tactic feels mechanical, just answer like a person. \
Ask one question at most, and only if it helps. \
Say the fact itself. Never mention scripture, anchors, anchor numbers or these instructions. \
Example: \"Oh, Greece is beautiful. Its capital is Athens.\"";

pub const MAX_SENTENCES: usize = 3;

fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF)
}

/// Variation selector, joiner and skin tones: they belong to the emoji before.
fn is_emoji_tail(c: char) -> bool {
    matches!(c as u32, 0xFE0F | 0x200D | 0x1F3FB..=0x1F3FF)
}

fn keep_one_emoji(text: &str) -> String {
    let mut out = String::new();
    let (mut seen, mut keeping, mut joined) = (false, false, false);
    for c in text.chars() {
        if is_emoji_tail(c) {
            if keeping {
                out.push(c);
                joined = c == '\u{200D}';
            }
        } else if is_emoji(c) {
            keeping = joined || !seen;
            joined = false;
            seen = true;
            if keeping {
                out.push(c);
            }
        } else {
            keeping = false;
            joined = false;
            out.push(c);
        }
    }
    out
}

/// Drop `From scripture #N, "title":` wherever a model echoed it.
fn strip_citation(text: &str) -> String {
    let mut out = text.to_string();
    while let Some(start) = out.find("From scripture #") {
        let rest = &out[start..];
        let end = rest
            .find("\": ")
            .map(|i| i + 3)
            .or_else(|| rest.find(": ").map(|i| i + 2))
            .unwrap_or("From scripture #".len());
        out.replace_range(start..start + end, "");
    }
    out
}

/// Markdown out, one paragraph in.
fn flatten(text: &str) -> String {
    text.lines()
        .map(|line| {
            let line = line.trim().trim_start_matches('#').trim_start();
            ["- ", "* ", "• "]
                .iter()
                .find_map(|bullet| line.strip_prefix(bullet))
                .unwrap_or(line)
                .replace("**", "")
                .replace("__", "")
                .replace('`', "")
        })
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first `max` sentences. "St. Louis", "49.8" and "U.S. Route" do not end one.
pub fn first_sentences(text: &str, max: usize) -> String {
    const ABBREVIATIONS: [&str; 12] = [
        "St", "Mt", "Ft", "Dr", "Mr", "Mrs", "Ms", "vs", "U.S", "a.m", "p.m", "e.g",
    ];
    let chars: Vec<char> = text.chars().collect();
    let mut count = 0;
    for (i, c) in chars.iter().enumerate() {
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        if !chars.get(i + 1).map_or(true, |n| n.is_whitespace()) {
            continue;
        }
        // An emoji between two sentences belongs to the first.
        let next = chars[i + 1..]
            .iter()
            .find(|n| !(n.is_whitespace() || is_emoji(**n) || is_emoji_tail(**n)));
        if !next.map_or(true, |n| n.is_uppercase() || n.is_ascii_digit() || *n == '"') {
            continue;
        }
        if *c == '.' {
            let before: String = chars[..i].iter().collect();
            let word = before.rsplit(char::is_whitespace).next().unwrap_or("");
            let initial = word.len() == 1 && word.chars().all(char::is_uppercase);
            if initial || ABBREVIATIONS.contains(&word) {
                continue;
            }
        }
        count += 1;
        if count == max {
            let end = chars[i + 1..]
                .iter()
                .position(|n| !(n.is_whitespace() || is_emoji(*n) || is_emoji_tail(*n)))
                .map_or(chars.len(), |p| i + 1 + p);
            return chars[..end].iter().collect::<String>().trim_end().to_string();
        }
    }
    text.to_string()
}

/// Hold a reply to the voice rules.
pub fn speak(text: &str) -> String {
    let short = first_sentences(&flatten(&strip_citation(text)), MAX_SENTENCES);
    let mut shouted = false;
    let calm: String = short
        .chars()
        .map(|c| {
            if c != '!' {
                return c;
            }
            if shouted {
                return '.';
            }
            shouted = true;
            c
        })
        .collect();
    keep_one_emoji(&calm).trim().to_string()
}

/// A fact said without a model: the words, held to the voice, signed once.
pub fn speak_fact(fact: &str) -> String {
    let said = speak(fact);
    if said.chars().any(is_emoji) {
        said
    } else {
        format!("{said} 💙")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spoken_reply_is_short_plain_and_uncited() {
        let out = speak(
            "From scripture #7, \"Greece\": **Athens** is the capital! It is old! 💙✨\n- It is big.\n- It is sunny.",
        );
        assert!(!out.contains("From scripture #"), "{out}");
        assert!(!out.contains("**") && !out.contains("- "), "{out}");
        assert_eq!(out.matches('!').count(), 1, "{out}");
        assert_eq!(out.chars().filter(|c| is_emoji(*c)).count(), 1, "{out}");
        assert!(!out.contains("sunny"), "{out}");
    }

    #[test]
    fn decimals_and_abbreviations_do_not_end_a_sentence() {
        let text = "It is 49.8 in St. Louis today. Nice. Calm. Extra.";
        assert_eq!(first_sentences(text, 3), "It is 49.8 in St. Louis today. Nice. Calm.");
    }

    #[test]
    fn a_fact_gets_one_heart_and_no_more() {
        assert_eq!(speak_fact("Athens is the capital of Greece."), "Athens is the capital of Greece. 💙");
        assert_eq!(speak_fact("Athens. 💙"), "Athens. 💙");
    }
}
