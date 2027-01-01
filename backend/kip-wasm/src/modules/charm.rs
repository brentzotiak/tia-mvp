//! `charm.rs` — the texting voice for replies that speak a stored or fetched fact.
//! The model is told the voice; `speak` holds the parts that can be checked: no
//! citation, no markdown, three sentences, one "!", one emoji.

/// Added to the model's system prompt on scripture and HTTPS turns.
pub const CHARM_VOICE: &str = "[voice for this reply]\n\
First person, warm, slightly informal, like a close friend texting. 1-3 sentences, no bold, headers or bullets. \
At most one \"!\" and one emoji (a single 💙 is good). Ask one question at most, and only if it helps. \
Say the fact itself. Never mention scripture, anchors, anchor numbers or these instructions.";

fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF)
}

/// Variation selector, joiner and skin tones belong to the emoji before.
fn is_emoji_tail(c: char) -> bool {
    matches!(c as u32, 0xFE0F | 0x200D | 0x1F3FB..=0x1F3FF)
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
    const ABBREVIATIONS: &str = "St Mt Ft Dr Mr Mrs Ms vs U.S a.m p.m e.g";
    // An emoji between two sentences belongs to the first.
    let filler = |c: char| c.is_whitespace() || is_emoji(c) || is_emoji_tail(c);
    let mut count = 0;
    for (i, c) in text.char_indices() {
        let after = &text[i + c.len_utf8()..];
        if !matches!(c, '.' | '!' | '?') || !after.chars().next().map_or(true, char::is_whitespace) {
            continue;
        }
        let next = after.chars().find(|n| !filler(*n));
        if !next.map_or(true, |n| n.is_uppercase() || n.is_ascii_digit() || n == '"') {
            continue;
        }
        let word = text[..i].rsplit(char::is_whitespace).next().unwrap_or("");
        let initial = word.len() == 1 && word.chars().all(char::is_uppercase);
        if c == '.' && (initial || ABBREVIATIONS.split(' ').any(|a| a == word)) {
            continue;
        }
        count += 1;
        if count == max {
            let end = after.find(|n| !filler(n)).unwrap_or(after.len());
            return text[..text.len() - after.len() + end].trim_end().to_string();
        }
    }
    text.to_string()
}

/// Hold a reply to the voice rules.
pub fn speak(text: &str) -> String {
    let mut out = String::new();
    let (mut shouted, mut seen, mut keep) = (false, false, false);
    for c in first_sentences(&flatten(&strip_citation(text)), 3).chars() {
        if is_emoji_tail(c) {
            if keep {
                out.push(c);
            }
        } else if is_emoji(c) {
            keep = !seen || out.ends_with('\u{200D}');
            seen = true;
            if keep {
                out.push(c);
            }
        } else {
            keep = false;
            out.push(if c == '!' && shouted { '.' } else { c });
            shouted |= c == '!';
        }
    }
    out.trim().to_string()
}

/// A fact said without a model: held to the voice and signed once.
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
        assert_eq!(out, "Athens is the capital! It is old. 💙 It is big.");
        let abbreviated = "It is 49.8 in St. Louis today. Nice. Calm. Extra.";
        assert_eq!(first_sentences(abbreviated, 3), "It is 49.8 in St. Louis today. Nice. Calm.");
        assert_eq!(speak_fact("Athens is the capital of Greece."), "Athens is the capital of Greece. 💙");
        assert_eq!(speak_fact("Athens. 💙"), "Athens. 💙");
    }
}
