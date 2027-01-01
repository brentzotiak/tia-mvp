//! Module 10 — `events.rs`: reminders, calendar entries, scheduled openings.
//!
//! The one module that has to outlive a conversation: a reminder is a promise for
//! a future moment, and the canister has no timer of its own, so the store here is
//! the source of truth and the front end (or a heartbeat) fires what is due.
//!
//! Two stores, both indexed three ways so the queries the design asks for are
//! reads, not scans (§12 "Entry points": `create_event`, `create_reminder`):
//!
//! ```text
//! r:<id>                     reminder JSON
//! ro:<owner>|<id>            that owner's reminders
//! rd:<at>|<id>               due order, global
//! c:<id> / co:<owner>|<id> / cs:<start>|<id>   calendar events, same shape
//! ```
//!
//! Time: the canister's clock is UTC and the user says "tomorrow at 9". `clock`
//! converts between the two using the caller's profile timezone, with the DST
//! window approximated by month (the payload has no calendar table) — documented
//! here because it is the one place a reminder can be an hour off.
//!
//! Recovered: `Reminder` fields, `check_reminders()` ("reminders WHERE time <=
//! now"), and the daily/weekly/weekdays roll-forward.
//! Rebuilt from spec: the calendar store and the time parser.

use std::cell::RefCell;

use candid::CandidType;
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::gospel::Draft;
use super::manager::RequestContext;
use super::orchestrator::Route;
use super::store::{self, Mem};

const DAY_NS: u64 = 86_400_000_000_000;
const HOUR_NS: u64 = 3_600_000_000_000;
const MIN_NS: u64 = 60_000_000_000;

thread_local! {
    static EV: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(6));
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    EV.with(|m| f(&mut m.borrow_mut()))
}

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct Reminder {
    pub id: u64,
    pub owner: String,
    pub title: String,
    /// Nanoseconds since the epoch, UTC — the same clock the canister uses.
    pub at: u64,
    /// `once` | `daily` | `weekly` | `weekdays` (`none` is stored as `once`)
    pub recurrence: String,
    pub created_at: u64,
    pub done: bool,
    pub fired_at: Option<u64>,
}

#[derive(CandidType, Serialize, SerdeDeserialize, Clone, Debug)]
pub struct CalendarEvent {
    pub id: u64,
    pub owner: String,
    pub title: String,
    pub start: u64,
    pub end: u64,
    pub location: String,
    pub notes: String,
    pub created_at: u64,
}

// ---------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------

fn save(r: &Reminder) -> Result<(), String> {
    let json = serde_json::to_string(r).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| {
        store::put(m, &format!("r:{}", r.id), &json);
        store::put(m, &format!("ro:{}|{}", r.owner, r.id), &json);
        store::put(m, &format!("rd:{:020}|{}", r.at, r.id), &json);
    });
    Ok(())
}

fn drop_indexes(r: &Reminder) {
    with(|m| {
        store::del(m, &format!("r:{}", r.id));
        store::del(m, &format!("ro:{}|{}", r.owner, r.id));
        store::del(m, &format!("rd:{:020}|{}", r.at, r.id));
    });
}

fn save_event(e: &CalendarEvent) -> Result<(), String> {
    let json = serde_json::to_string(e).map_err(|e| format!("Encode error: {e}"))?;
    with(|m| {
        store::put(m, &format!("c:{}", e.id), &json);
        store::put(m, &format!("co:{}|{}", e.owner, e.id), &json);
        store::put(m, &format!("cs:{:020}|{}", e.start, e.id), &json);
    });
    Ok(())
}

fn read_reminders(prefix: &str) -> Vec<Reminder> {
    with(|m| store::scan(m, prefix))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Reminder>(&v).ok())
        .collect()
}

/// The values `create_reminder` stores. The Task Manager used to send `none`
/// for a one-shot; that is the same as `once`.
pub fn normalize_recurrence(recurrence: &str) -> Result<&'static str, String> {
    match recurrence.trim().to_lowercase().as_str() {
        "" | "once" | "none" => Ok("once"),
        "daily" => Ok("daily"),
        "weekly" => Ok("weekly"),
        "weekdays" => Ok("weekdays"),
        other => Err(format!("Unknown recurrence: {other}")),
    }
}

pub fn create_for(
    owner: &str,
    title: &str,
    at: u64,
    recurrence: &str,
) -> Result<Reminder, String> {
    if title.trim().is_empty() {
        return Err("A reminder needs a title".to_string());
    }
    let recurrence = normalize_recurrence(recurrence)?;
    let id = with(|m| store::next_id(m, "seq:r"));
    let reminder = Reminder {
        id,
        owner: owner.to_string(),
        title: title.trim().to_string(),
        at,
        recurrence: recurrence.to_string(),
        created_at: crate::now(),
        done: false,
        fired_at: None,
    };
    save(&reminder)?;
    Ok(reminder)
}

pub fn list_all() -> Vec<Reminder> {
    let mut out = read_reminders("r:");
    out.sort_by_key(|r| r.at);
    out
}

pub fn list_for(owner: &str) -> Vec<Reminder> {
    let mut out = read_reminders(&format!("ro:{owner}|"));
    out.sort_by_key(|r| r.at);
    out
}

pub fn get(id: u64) -> Option<Reminder> {
    with(|m| store::get(m, &format!("r:{id}"))).and_then(|j| serde_json::from_str(&j).ok())
}

/// What has come due and has not been marked done — the list the front end
/// raises on next load.
pub fn due(now: u64) -> Vec<Reminder> {
    with(|m| store::scan(m, &format!("rd:")))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<Reminder>(&v).ok())
        .filter(|r| !r.done && r.at <= now)
        .collect()
}

pub fn due_count(now: u64) -> usize {
    due(now).len()
}

/// The next `n` reminders for an owner, soonest first.
pub fn upcoming(owner: &str, n: usize) -> Vec<Reminder> {
    list_for(owner).into_iter().filter(|r| !r.done).take(n).collect()
}

/// Mark one done. A recurring reminder rolls forward instead of closing — the
/// weekday rule skips Saturday and Sunday.
pub fn complete(id: u64) -> Result<Reminder, String> {
    let mut reminder = get(id).ok_or_else(|| format!("No reminder #{id}"))?;
    increment(&mut reminder);
    save(&reminder)?;
    Ok(reminder)
}

fn increment(reminder: &mut Reminder) {
    match reminder.recurrence.as_str() {
        "daily" => reminder.at += DAY_NS,
        "weekdays" => {
            reminder.at += DAY_NS;
            let day = ((reminder.at / DAY_NS) % 7) as u32; // 1970-01-01 was Thursday
            let weekday = (day + 4) % 7; // 0 = Sunday
            if weekday == 6 {
                reminder.at += 2 * DAY_NS;
            } else if weekday == 0 {
                reminder.at += DAY_NS;
            }
        }
        "weekly" => reminder.at += 7 * DAY_NS,
        _ => reminder.done = true,
    }
}

pub fn cancel(id: u64) -> Result<(), String> {
    let reminder = get(id).ok_or_else(|| format!("No reminder #{id}"))?;
    drop_indexes(&reminder);
    Ok(())
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

pub fn create_event(
    owner: &str,
    title: &str,
    start: u64,
    end: u64,
    location: &str,
    notes: &str,
) -> Result<CalendarEvent, String> {
    if title.trim().is_empty() {
        return Err("An event needs a title".to_string());
    }
    let id = with(|m| store::next_id(m, "seq:c"));
    let event = CalendarEvent {
        id,
        owner: owner.to_string(),
        title: title.trim().to_string(),
        start,
        end: end.max(start),
        location: location.to_string(),
        notes: notes.to_string(),
        created_at: crate::get_current_time(),
    };
    save_event(&event)?;
    Ok(event)
}

pub fn events_for(owner: &str) -> Vec<CalendarEvent> {
    let mut out: Vec<CalendarEvent> = with(|m| store::scan(m, &format!("co:{owner}|")))
        .into_iter()
        .filter_map(|(_k, v)| serde_json::from_str::<CalendarEvent>(&v).ok())
        .collect();
    out.sort_by_key(|e| e.start);
    out
}

// ---------------------------------------------------------------------------
// Clock: wall-clock in the caller's timezone <-> UTC nanoseconds
// ---------------------------------------------------------------------------

pub mod clock {
    pub const DAY_NS: u64 = 86_400_000_000_000;
    pub const HOUR_NS: u64 = 3_600_000_000_000;
    pub const MIN_NS: u64 = 60_000_000_000;

    /// Minutes east of UTC for a profile timezone. US zones switch at the month
    /// boundaries rather than the real DST date (±1h for a few days a year);
    /// everything unknown is UTC, which is honest rather than guessed.
    pub fn offset_minutes(tz: &str, at_ns: u64) -> i64 {
        let tz = tz.trim();
        let month = month_of(at_ns);
        let dst = (3..=10).contains(&month);
        match tz {
            "America/Denver" | "US/Mountain" | "MST" => {
                if dst { -360 } else { -420 }
            }
            "America/Chicago" | "US/Central" | "CST" => {
                if dst { -300 } else { -360 }
            }
            "America/New_York" | "US/Eastern" | "EST" => {
                if dst { -240 } else { -300 }
            }
            "America/Los_Angeles" | "US/Pacific" | "PST" => {
                if dst { -420 } else { -480 }
            }
            "America/Phoenix" => -420,
            "Europe/London" => {
                if dst { 60 } else { 0 }
            }
            "Europe/Berlin" | "Europe/Paris" | "Europe/Zurich" => {
                if dst { 120 } else { 60 }
            }
            _ => 0,
        }
    }

    fn month_of(at_ns: u64) -> u32 {
        let days = (at_ns / DAY_NS) as i64;
        // Days since the epoch -> civil date (Howard Hinnant's algorithm).
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let _y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        m as u32
    }

    /// The UTC offset as a `u64` delta for arithmetic in the past (positive for
    /// west-of-UTC zones, so local = utc - offset).
    fn west_ns(offset_min: i64) -> u64 {
        (offset_min.unsigned_abs()) * MIN_NS
    }

    /// Local wall-clock day index (days since epoch) for a UTC instant.
    pub fn local_day(at_ns: u64, offset_min: i64) -> i64 {
        let local = if offset_min >= 0 {
            at_ns + (offset_min as u64) * MIN_NS
        } else {
            at_ns.saturating_sub(west_ns(offset_min))
        };
        (local / DAY_NS) as i64
    }

    /// Build a UTC instant from a local day index and a local hour/minute.
    pub fn from_local(day: i64, hour: u32, minute: u32, offset_min: i64) -> u64 {
        let wall = day as u64 * DAY_NS + hour as u64 * HOUR_NS + minute as u64 * MIN_NS;
        if offset_min >= 0 {
            wall.saturating_sub((offset_min as u64) * MIN_NS)
        } else {
            wall + west_ns(offset_min)
        }
    }

    /// "9:00 AM MST" for a confirmation — never a bare clock time.
    pub fn label(at_ns: u64, offset_min: i64, tz: &str) -> String {
        let day = local_day(at_ns, offset_min);
        let midnight = from_local(day, 0, 0, offset_min);
        let secs = at_ns.saturating_sub(midnight) / 1_000_000_000;
        let hour24 = (secs / 3_600) % 24;
        let minute = (secs / 60) % 60;
        let (hour12, suffix) = match hour24 {
            0 => (12, "AM"),
            1..=11 => (hour24, "AM"),
            12 => (12, "PM"),
            _ => (hour24 - 12, "PM"),
        };
        format!("{hour12}:{minute:02} {suffix} {}", zone_label(tz))
    }

    pub fn zone_label(tz: &str) -> &'static str {
        match tz {
            "America/Denver" | "US/Mountain" | "MST" => "MT",
            "America/Chicago" | "US/Central" | "CST" => "CT",
            "America/New_York" | "US/Eastern" | "EST" => "ET",
            "America/Los_Angeles" | "US/Pacific" | "PST" => "PT",
            "America/Phoenix" => "MST",
            "Europe/London" => "London",
            "Europe/Berlin" => "Berlin",
            "Europe/Paris" => "Paris",
            "Europe/Zurich" => "Zurich",
            _ => "UTC",
        }
    }
}

/// Parse "tomorrow at 9", "in 30 minutes", "friday at 2pm", "tonight", "next
/// week" into a UTC instant. Pure, so the whole grammar is unit-tested.
pub fn parse_when(text: &str, now_ns: u64, offset_min: i64) -> Option<u64> {
    let t = text.to_lowercase();
    let day = clock::local_day(now_ns, offset_min);

    // "in 30 minutes" / "in two hours" (digits only; spelled numbers are left to
    // the model path rather than half-parsed here).
    if let Some(i) = t.find("in ") {
        let rest = &t[i + 3..];
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = num.parse::<u64>() {
            if rest.contains("min") {
                return Some(now_ns + n * MIN_NS);
            }
            if rest.contains("hour") {
                return Some(now_ns + n * HOUR_NS);
            }
            if rest.contains("day") {
                return Some(now_ns + n * DAY_NS);
            }
            if rest.contains("week") {
                return Some(now_ns + n * 7 * DAY_NS);
            }
        }
    }

    let (hour, minute) = parse_clock(&t).unwrap_or((9, 0));
    let has_clock = parse_clock(&t).is_some();

    // Weekdays: "friday", "next friday" — the next occurrence strictly after today.
    let weekdays = [
        ("sunday", 0u32),
        ("monday", 1),
        ("tuesday", 2),
        ("wednesday", 3),
        ("thursday", 4),
        ("friday", 5),
        ("saturday", 6),
    ];
    for (name, target) in weekdays {
        if t.contains(name) {
            let today = ((day + 4) % 7) as u32; // 1970-01-01 was Thursday
            let mut delta = (target + 7 - today) % 7;
            if delta == 0 {
                delta = 7;
            }
            return Some(clock::from_local(day + delta as i64, hour, minute, offset_min));
        }
    }

    if t.contains("next week") && !has_clock {
        return Some(clock::from_local(day + 7, 9, 0, offset_min));
    }
    if t.contains("tonight") {
        return Some(clock::from_local(day, 20, 0, offset_min));
    }
    if t.contains("this morning") {
        return Some(clock::from_local(day, 9, 0, offset_min));
    }
    if t.contains("this afternoon") {
        return Some(clock::from_local(day, 14, 0, offset_min));
    }
    if t.contains("this evening") {
        return Some(clock::from_local(day, 19, 0, offset_min));
    }
    if t.contains("noon") && !has_clock {
        return Some(clock::from_local(day, 12, 0, offset_min));
    }
    if t.contains("midnight") && !has_clock {
        return Some(clock::from_local(day + 1, 0, 0, offset_min));
    }
    if t.contains("tomorrow") {
        return Some(clock::from_local(day + 1, hour, minute, offset_min));
    }
    if t.contains("today") {
        return Some(clock::from_local(day, hour, minute, offset_min));
    }
    if has_clock {
        // A bare clock time means today, or tomorrow if that moment has passed.
        let at = clock::from_local(day, hour, minute, offset_min);
        return Some(if at <= now_ns { at + DAY_NS } else { at });
    }
    None
}

/// "9", "9:30", "9am", "9:30 pm" → (hour24, minute).
fn parse_clock(t: &str) -> Option<(u32, u32)> {
    let bytes: Vec<char> = t.chars().collect();
    for (i, c) in bytes.iter().enumerate() {
        if !c.is_ascii_digit() {
            continue;
        }
        // Only treat it as a clock when it follows "at " or precedes am/pm/":".
        let before: String = bytes[..i].iter().collect();
        let after: String = bytes[i..].iter().take(8).collect();
        let anchored = before.ends_with("at ") || before.ends_with("at");
        let clockish = after.contains("am") || after.contains("pm") || after.contains(':');
        if !anchored && !clockish {
            continue;
        }
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(mut hour) = digits.parse::<u32>() else {
            continue;
        };
        let mut minute = 0;
        if after.chars().nth(digits.chars().count()) == Some(':') {
            let rest: String = after
                .chars()
                .skip(digits.chars().count() + 1)
                .take_while(|c| c.is_ascii_digit())
                .collect();
            minute = rest.parse().unwrap_or(0);
        }
        let lower = after.to_lowercase();
        let pm = lower.contains("pm") || lower.contains("p.m");
        let am = lower.contains("am") || lower.contains("a.m");
        if pm && hour < 12 {
            hour += 12;
        }
        if am && hour == 12 {
            hour = 0;
        }
        if hour > 23 || minute > 59 {
            continue;
        }
        return Some((hour, minute));
    }
    None
}

// ---------------------------------------------------------------------------
// The reminder intent
// ---------------------------------------------------------------------------

/// "remind me to call Dave tomorrow at 9" → title "call Dave".
fn reminder_title(text: &str) -> String {
    let t = text.trim();
    let mut body = t;
    for lead in ["remind me to ", "remind me ", "reminder: ", "set a reminder to ", "set reminder to "] {
        if body.len() >= lead.len() && body[..lead.len()].eq_ignore_ascii_case(lead) {
            body = &body[lead.len()..];
            break;
        }
    }
    let lower = body.to_lowercase();
    // Cut the time phrase off the end.
    let mut title = body.to_string();
    for cue in [
        " tomorrow", " tonight", " today", " this morning", " this afternoon", " this evening",
        " next week", " next monday", " next tuesday", " next wednesday", " next thursday",
        " next friday", " next saturday", " next sunday", " on monday", " on tuesday",
        " on wednesday", " on thursday", " on friday", " on saturday", " on sunday",
    ] {
        if let Some(i) = lower.find(cue) {
            title.truncate(i);
            break;
        }
    }
    let title = title.trim().trim_end_matches(['.', ',', '!']).to_string();
    if title.is_empty() {
        t.to_string()
    } else {
        capitalize(&title)
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn handle(ctx: &RequestContext, route: &Route, text: &str) -> Draft {
    let now = crate::get_current_time();
    let offset = clock::offset_minutes(&ctx.timezone, now);

    let when_text = route
        .params
        .time_text
        .clone()
        .unwrap_or_else(|| text.to_string());
    let Some(at) = parse_when(&when_text, now, offset) else {
        return Draft {
            text: "I can put that on the list — when should it come up? Say it like \"tomorrow at 9\" or \"in 30 minutes\". 💙".to_string(),
            source: "events:needs_time",
        };
    };

    let title = reminder_title(text);
    let recurrence = if text.to_lowercase().contains("every day") || text.to_lowercase().contains("daily") {
        "daily"
    } else if text.to_lowercase().contains("every week") || text.to_lowercase().contains("weekly") {
        "weekly"
    } else if text.to_lowercase().contains("weekdays") {
        "weekdays"
    } else {
        "once"
    };

    match create_for(&ctx.caller.to_text(), &title, at, recurrence) {
        Ok(r) => Draft {
            text: format!(
                "Set: \"{}\" for {}. Reminder #{}. 💙",
                r.title,
                clock::label(r.at, offset, &ctx.timezone),
                r.id
            ),
            source: "events:created",
        },
        Err(e) => Draft {
            text: format!("I couldn't set that: {e}"),
            source: "events:create_failed",
        },
    }
}

/// A calendar event from the same sentence ("add event: site walk friday at 2").
pub fn handle_calendar(ctx: &RequestContext, route: &Route, text: &str) -> Draft {
    let now = crate::get_current_time();
    let offset = clock::offset_minutes(&ctx.timezone, now);
    let when_text = route
        .params
        .time_text
        .clone()
        .unwrap_or_else(|| text.to_string());
    let Some(start) = parse_when(&when_text, now, offset) else {
        return Draft {
            text: "Happy to add it — what day and time? \"Friday at 2\" works. 💙".to_string(),
            source: "events:calendar_needs_time",
        };
    };
    let title = reminder_title(text);
    match create_event(
        &ctx.caller.to_text(),
        &title,
        start,
        start + HOUR_NS,
        "",
        "",
    ) {
        Ok(e) => Draft {
            text: format!(
                "On the calendar: \"{}\" at {}. Event #{}. 💙",
                e.title,
                clock::label(e.start, offset, &ctx.timezone),
                e.id
            ),
            source: "events:calendar_created",
        },
        Err(err) => Draft {
            text: format!("I couldn't add that: {err}"),
            source: "events:calendar_failed",
        },
    }
}

/// One-time move of the scaffold's `ev:*` STATE keys into this module's store.
pub fn migrate() {
    if crate::state_get("migrated:events").is_some() {
        return;
    }
    let mut moved = 0u64;
    for (key, value) in crate::state_scan("ev:") {
        if key == "ev:next" {
            continue;
        }
        if let Ok(old) = serde_json::from_str::<serde_json::Value>(&value) {
            let title = old.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let at = old.get("at").and_then(|v| v.as_u64()).unwrap_or(0);
            let recurrence = old.get("recurrence").and_then(|v| v.as_str()).unwrap_or("once");
            let raw_owner = old.get("owner").and_then(|v| v.as_str()).unwrap_or("legacy");
            // The scaffold prefixed the title with "[principal] " because it had
            // no owner field; recover the owner from it and store the clean title.
            let (owner, title) = match title.strip_prefix('[') {
                Some(rest) => match rest.split_once("] ") {
                    Some((p, t)) => (p.to_string(), t.to_string()),
                    None => (raw_owner.to_string(), title.to_string()),
                },
                None => (raw_owner.to_string(), title.to_string()),
            };
            if !title.is_empty() {
                let _ = create_for(&owner, &title, at, recurrence);
                moved += 1;
            }
        }
    }
    crate::state_put("migrated:events", &moved.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON_UTC_2026_12_14: u64 = 1_797_249_600_000_000_000_u64; // 2026-12-14 12:00 UTC

    #[test]
    fn parses_in_minutes_and_hours() {
        let now = NOON_UTC_2026_12_14;
        assert_eq!(parse_when("in 30 minutes", now, 0), Some(now + 30 * MIN_NS));
        assert_eq!(parse_when("in 2 hours", now, 0), Some(now + 2 * HOUR_NS));
        assert_eq!(parse_when("in 1 day", now, 0), Some(now + DAY_NS));
    }

    #[test]
    fn parses_tomorrow_at_nine_local() {
        let now = NOON_UTC_2026_12_14;
        // 9 AM in Denver (UTC-7 in December) is 16:00 UTC the next day.
        let at = parse_when("tomorrow at 9", now, -420).unwrap();
        assert_eq!(clock::label(at, -420, "America/Denver"), "9:00 AM MT");
        let day = at / DAY_NS;
        assert_eq!(day, now / DAY_NS + 1);
    }

    #[test]
    fn parses_pm_and_half_hours() {
        let now = NOON_UTC_2026_12_14;
        let at = parse_when("tomorrow at 2:30pm", now, 0).unwrap();
        assert_eq!(clock::label(at, 0, "UTC"), "2:30 PM UTC");
    }

    #[test]
    fn weekday_rolls_forward() {
        let now = NOON_UTC_2026_12_14; // a Monday
        let at = parse_when("friday at 2pm", now, 0).unwrap();
        assert!(at > now);
        assert!(at - now <= 7 * DAY_NS);
        assert_eq!(clock::label(at, 0, "UTC"), "2:00 PM UTC");
    }

    #[test]
    fn refuses_vague_time() {
        assert_eq!(parse_when("remind me to call dave", NOON_UTC_2026_12_14, 0), None);
    }

    #[test]
    fn titles_drop_the_time_phrase() {
        assert_eq!(
            reminder_title("remind me to call Dave tomorrow at 9"),
            "Call Dave"
        );
    }

    #[test]
    fn none_is_stored_as_once() {
        assert_eq!(normalize_recurrence("none").unwrap(), "once");
        assert_eq!(normalize_recurrence("NONE").unwrap(), "once");
        assert_eq!(normalize_recurrence(" once ").unwrap(), "once");
        assert_eq!(normalize_recurrence("").unwrap(), "once");
        assert_eq!(normalize_recurrence("daily").unwrap(), "daily");
        assert_eq!(normalize_recurrence("weekly").unwrap(), "weekly");
        assert_eq!(normalize_recurrence("weekdays").unwrap(), "weekdays");
        let err = normalize_recurrence("hourly").unwrap_err();
        assert!(err.contains("Unknown recurrence: hourly"), "{err}");
    }

    #[test]
    fn task_manager_none_creates_a_listed_reminder() {
        let owner = "task-manager-none";
        let reminder = create_for(owner, "matrix task", 1, "none")
            .expect("Task Manager add used to fail on recurrence none");
        assert_eq!(reminder.recurrence, "once");
        assert_eq!(reminder.title, "matrix task");
        let listed = list_for(owner);
        assert!(
            listed.iter().any(|r| r.id == reminder.id && r.title == "matrix task"),
            "the new task should appear in my_reminders"
        );
        assert!(create_for(owner, "hourly task", 1, "hourly").is_err());
    }

    #[test]
    fn weekday_roll_skips_the_weekend() {
        let mut r = Reminder {
            id: 1,
            owner: "x".into(),
            title: "standup".into(),
            at: 0,
            recurrence: "weekdays".into(),
            created_at: 0,
            done: false,
            fired_at: None,
        };
        // 2026-12-18 is a Friday; the next weekday is Monday the 21st.
        r.at = 1_797_552_000_000_000_000; // 2026-12-18 00:00 UTC
        increment(&mut r);
        assert_eq!(r.at / DAY_NS, 1_797_811_200_000_000_000_u64 / DAY_NS);
    }
}
