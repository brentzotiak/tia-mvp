//! `browser.rs` — the browser workstation's canister half.
//!
//! The ICP ceiling is real: an HTTPS outcall returns bytes, and no JavaScript on
//! the page ever runs. So a page arrives as HTML, and everything the tab shows has
//! to be derived from that HTML here, not in the browser frame:
//!
//! - **Reader view** — the main content with navigation, cookie banners, footers,
//!   scripts and styles dropped, plus the page title and the source URL. This is
//!   what made the old tab feel broken: raw HTML dumped into a frame.
//! - **Inventory** — the page's links (text → absolute href, capped) and its forms
//!   (field → type/placeholder), stored with the page, so "what can I click" and
//!   "what does this form want" are answered without another fetch.
//! - **Cache** — ten minutes per URL, capped in total, so a reload or a question
//!   about the same page costs no cycles. The reply says whether it was cached.
//! - **App routing** — a page that extracts to almost nothing and is script-heavy
//!   is an app shell, not a document: the tab flips to an APP surface (account
//!   bound, driven through an API, never scraped). The verdict is remembered per
//!   host, so the second visit costs nothing and lands in the right place.
//!
//! What this module does *not* do: run JavaScript, submit a form, or keep a
//! session for a third-party site. Those are the APP tab's job, and every one of
//! them needs the user's own account.

use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_stable_structures::StableBTreeMap;
use serde::{Deserialize as SerdeDeserialize, Serialize};

use super::store::{self, Mem};

/// A page older than this is re-fetched. Ten minutes: long enough for a reload or
/// three questions about the same page, short enough that the page is not stale.
pub const CACHE_TTL_NS: u64 = 10 * 60 * 1_000_000_000;
/// How many pages are held at once. Each is capped at 400 KB by the outcall.
pub const CACHE_MAX: usize = 24;
/// Links kept per page.
pub const LINKS_MAX: usize = 40;
/// Below this many words a page is not a document.
pub const SHELL_WORDS: usize = 60;

thread_local! {
    /// MemoryId 11 — browser pages, host verdicts, per-principal tab strips.
    static BROWSER: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Mem>> = RefCell::new(store::open(11));
}

/// The clock, stubbed in unit tests so extraction can be tested outside a
/// canister (ic0 refuses `time` there).
#[cfg(not(test))]
fn now() -> u64 {
    crate::get_current_time()
}
#[cfg(test)]
fn now() -> u64 {
    0
}

fn with<R>(f: impl FnOnce(&mut StableBTreeMap<Vec<u8>, Vec<u8>, Mem>) -> R) -> R {
    BROWSER.with(|b| f(&mut b.borrow_mut()))
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct PageLink {
    pub text: String,
    pub href: String,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct FormField {
    pub name: String,
    pub kind: String,
    pub placeholder: String,
    pub required: bool,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct PageForm {
    pub action: String,
    pub method: String,
    pub fields: Vec<FormField>,
    pub submit: String,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct PageRead {
    pub url: String,
    pub title: String,
    /// `read` (a document, shown in reader view) or `app` (an account surface).
    pub mode: String,
    pub text: String,
    pub words: u64,
    pub links: Vec<PageLink>,
    pub forms: Vec<PageForm>,
    /// The service an APP tab belongs to (`gmail`, `x`, …), when known.
    pub app_service: Option<String>,
    pub from_cache: bool,
    pub fetched_at: u64,
    pub status: u16,
    /// One honest sentence for the page area: cache, app, or empty.
    pub note: String,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct AppStatus {
    pub service: String,
    pub label: String,
    pub connected: bool,
    pub connected_at: u64,
    /// What is still needed before the tab can work — a client id, a scope, the
    /// user's own sign-in.
    pub needs: String,
}

#[derive(CandidType, SerdeDeserialize, Serialize, Clone, Debug)]
pub struct CacheStats {
    pub pages: u64,
    pub bytes: u64,
    pub oldest_at: u64,
    pub hits: u64,
    pub miss: u64,
}

#[derive(SerdeDeserialize, Serialize, Clone, Debug)]
struct CachedPage {
    page: PageRead,
    expires_at: u64,
    bytes: u64,
}

// ---------------------------------------------------------------------------
// The known app surfaces
// ---------------------------------------------------------------------------

/// Host → (service key, display label, what the tab needs). These are the pages
/// that cannot be read by outcall: they answer an unauthenticated GET with a
/// shell, and their content comes from an API that wants the user's account.
pub fn app_for_host(host: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let h = host.trim_start_matches("www.").to_lowercase();
    let table: [(&str, &str, &str, &str); 20] = [
        ("mail.google.com", "gmail", "Gmail", "Google OAuth client id + Gmail scope"),
        ("gmail.com", "gmail", "Gmail", "Google OAuth client id + Gmail scope"),
        ("calendar.google.com", "google_calendar", "Google Calendar", "Google OAuth client id + Calendar scope"),
        ("drive.google.com", "google_drive", "Google Drive", "Google OAuth client id + Drive scope"),
        ("docs.google.com", "google_drive", "Google Docs", "Google OAuth client id + Drive scope"),
        ("outlook.office.com", "outlook", "Outlook", "Microsoft app registration + Mail scope"),
        ("outlook.live.com", "outlook", "Outlook", "Microsoft app registration + Mail scope"),
        ("x.com", "x", "X", "X app credentials + user token"),
        ("twitter.com", "x", "X", "X app credentials + user token"),
        ("app.slack.com", "slack", "Slack", "Slack app token for this workspace"),
        ("slack.com", "slack", "Slack", "Slack app token for this workspace"),
        ("notion.so", "notion", "Notion", "Notion integration token shared with the page"),
        ("linkedin.com", "linkedin", "LinkedIn", "LinkedIn OAuth app"),
        ("facebook.com", "meta", "Facebook", "Meta app + user token"),
        ("instagram.com", "meta", "Instagram", "Meta app + user token"),
        ("discord.com", "discord", "Discord", "Discord bot/app token"),
        ("stripe.com", "stripe", "Stripe", "Stripe restricted key"),
        ("dashboard.stripe.com", "stripe", "Stripe", "Stripe restricted key"),
        ("github.com", "github", "GitHub", "GitHub token (public pages read fine)"),
        ("app.asana.com", "asana", "Asana", "Asana OAuth app"),
    ];
    table
        .iter()
        .find(|(needle, _, _, _)| h == *needle || h.ends_with(&format!(".{needle}")))
        .map(|(_, service, label, needs)| (*service, *label, *needs))
}

/// Every app the browser knows how to show as an APP tab.
pub fn app_catalog() -> Vec<AppStatus> {
    let mut seen: Vec<AppStatus> = Vec::new();
    let entries = [
        ("gmail", "Gmail", "Google OAuth client id + Gmail scope"),
        ("google_calendar", "Google Calendar", "Google OAuth client id + Calendar scope"),
        ("google_drive", "Google Drive", "Google OAuth client id + Drive scope"),
        ("outlook", "Outlook", "Microsoft app registration + Mail scope"),
        ("x", "X", "X app credentials + user token"),
        ("slack", "Slack", "Slack app token for this workspace"),
        ("notion", "Notion", "Notion integration token shared with the page"),
        ("github", "GitHub", "GitHub token"),
        ("stripe", "Stripe", "Stripe restricted key"),
        ("discord", "Discord", "Discord bot/app token"),
    ];
    for (service, label, needs) in entries {
        if seen.iter().any(|s| s.service == service) {
            continue;
        }
        seen.push(AppStatus {
            service: service.to_string(),
            label: label.to_string(),
            connected: false,
            connected_at: 0,
            needs: needs.to_string(),
        });
    }
    seen
}

// ---------------------------------------------------------------------------
// HTML → reader text, links, forms
// ---------------------------------------------------------------------------

fn decode_entities(s: &str) -> String {
    let mut out = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&hellip;", "…")
        .replace("&rsquo;", "’")
        .replace("&lsquo;", "‘")
        .replace("&ldquo;", "“")
        .replace("&rdquo;", "”");
    // Numeric entities, the common ones only.
    out = out.replace("&#x27;", "'").replace("&#x2F;", "/");
    out
}

/// Remove a tag and everything up to its closing tag (script, style, …). Tolerant
/// of an unclosed tag: it removes to the end, which is the safe direction for
/// script and style.
fn drop_block(html: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.to_lowercase().find(&open) {
        out.push_str(&rest[..start]);
        match rest[start..].to_lowercase().find(&close) {
            Some(end) => rest = &rest[start + end + close.len()..],
            None => {
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn text_of_tag(html: &str, tag: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let open = format!("<{tag}");
    let start = lower.find(&open)?;
    let after_open = lower[start..].find('>')? + start;
    let close = format!("</{tag}>");
    let end = lower[after_open..].find(&close)? + after_open;
    Some(decode_entities(html[after_open + 1..end].trim()).trim().to_string())
}

fn attr(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_lowercase();
    let mut search = 0usize;
    while let Some(pos) = lower[search..].find(name) {
        let at = search + pos;
        // The name has to start an attribute: preceded by space and followed by =
        let prev_ok = at == 0 || attrs.as_bytes()[at - 1].is_ascii_whitespace();
        let after = &attrs[(at + name.len()).min(attrs.len())..];
        if !prev_ok {
            search = at + name.len();
            continue;
        }
        let after_trim = after.trim_start();
        if let Some(stripped) = after_trim.strip_prefix('=') {
            let value = stripped.trim_start();
            let quote = value.chars().next()?;
            if quote == '"' || quote == '\'' {
                let rest = &value[1..];
                let end = rest.find(quote)?;
                return Some(decode_entities(&rest[..end]).trim().to_string());
            } else {
                let end = value.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(value.len());
                return Some(decode_entities(&value[..end]).trim().to_string());
            }
        }
        search = at + name.len();
    }
    None
}

/// Absolute URL from a possibly relative href. No URL crate in the wasm: the base
/// is scheme + host, which is what relative links need.
pub fn resolve(base: &str, href: &str) -> String {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') || href.starts_with("javascript:") || href.starts_with("mailto:") {
        return String::new();
    }
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let scheme_end = base.find("://").map(|i| i + 3).unwrap_or(0);
    let host_end = base[scheme_end..]
        .find('/')
        .map(|i| scheme_end + i)
        .unwrap_or(base.len());
    let origin = &base[..host_end];
    if href.starts_with("//") {
        let scheme = if base.starts_with("https") { "https:" } else { "http:" };
        return format!("{scheme}{href}");
    }
    if href.starts_with('/') {
        return format!("{origin}{href}");
    }
    // A path-relative link resolves against the page's own directory.
    let path_start = base[..].find('/').map(|_| origin.len()).unwrap_or(origin.len());
    let path = &base[path_start..];
    let dir = match path.rfind('/') {
        Some(i) => &path[..=i],
        None => "/",
    };
    format!("{origin}{dir}{href}")
}

pub fn host_of(url: &str) -> String {
    let rest = match url.find("://") {
        Some(i) => &url[i + 3..],
        None => url,
    };
    rest.split('/').next().unwrap_or("").split(':').next().unwrap_or("").to_lowercase()
}

/// The reader text: main content first, then the body, with the chrome dropped.
pub fn extract_text(html: &str) -> (String, usize) {
    let mut work = html.to_string();
    for tag in ["script", "style", "noscript", "svg", "template", "iframe", "canvas"] {
        work = drop_block(&work, tag);
    }
    // Prefer a main content container when the page has one.
    let main = text_of_tag(&work, "article").or_else(|| text_of_tag(&work, "main"));
    let body = main.unwrap_or_else(|| text_of_tag(&work, "body").unwrap_or_else(|| work.clone()));
    let mut body = body;
    for tag in ["nav", "header", "footer", "aside", "form", "button", "select"] {
        body = drop_block(&body, tag);
    }
    // Block-level tags become line breaks, everything else disappears.
    let mut text = String::with_capacity(body.len());
    let mut in_tag = false;
    let mut pending_space = false;
    for ch in body.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                pending_space = true;
            }
            c if in_tag => {}
            c => {
                if c.is_whitespace() {
                    pending_space = true;
                    continue;
                }
                if pending_space {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push(' ');
                    }
                    pending_space = false;
                }
                text.push(c);
            }
        }
    }
    let decoded = decode_entities(&text);
    // Collapse the runs of blank lines that removed chrome leaves behind.
    let mut lines: Vec<String> = Vec::new();
    for line in decoded.split('\n') {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            if lines.last().map_or(false, |l: &String| l.is_empty()) {
                continue;
            }
            lines.push(String::new());
        } else {
            lines.push(line);
        }
    }
    let joined = lines.join("\n").trim().to_string();
    let words = joined.split_whitespace().count();
    (joined, words)
}

/// The page's links, text → absolute href, de-duplicated and capped.
pub fn extract_links(html: &str, base: &str) -> Vec<PageLink> {
    let lower = html.to_lowercase();
    let mut out: Vec<PageLink> = Vec::new();
    let mut search = 0usize;
    while out.len() < LINKS_MAX {
        // `<a href=…>` but also `<a\nhref=…>` — pages wrap attributes freely.
        let Some(pos) = lower[search..].find("<a") else { break };
        let start = search + pos;
        let after_tag = html[start + 2..].chars().next();
        match after_tag {
            Some(c) if c.is_whitespace() || c == '>' => {}
            _ => {
                search = start + 2;
                if search >= html.len() {
                    break;
                }
                continue;
            }
        }
        let Some(gt) = html[start..].find('>') else { break };
        let attrs = &html[start + 2..start + gt];
        let href = attr(attrs, "href").unwrap_or_default();
        let absolute = resolve(base, &href);
        // Text is what sits between this tag and its close.
        let inner_start = start + gt + 1;
        let inner_end = lower[inner_start..]
            .find("</a>")
            .map(|i| inner_start + i)
            .unwrap_or(inner_start);
        let raw_text = &html[inner_start..inner_end.min(html.len())];
        let (text, _) = extract_text(&format!("<body>{raw_text}</body>"));
        let label = if text.trim().is_empty() {
            absolute.clone()
        } else {
            text.trim().chars().take(80).collect::<String>()
        };
        if !absolute.is_empty() && !out.iter().any(|l| l.href == absolute) {
            out.push(PageLink {
                text: label,
                href: absolute,
            });
        }
        search = inner_start;
        if search >= html.len() {
            break;
        }
    }
    out
}

/// The page's forms: action, method, fields, and the submit button's text.
pub fn extract_forms(html: &str, base: &str) -> Vec<PageForm> {
    let lower = html.to_lowercase();
    let mut out = Vec::new();
    let mut search = 0usize;
    while out.len() < 5 {
        let Some(pos) = lower[search..].find("<form") else { break };
        let start = search + pos;
        let Some(gt) = html[start..].find('>') else { break };
        let attrs = &html[start + 5..start + gt];
        let action = resolve(base, &attr(attrs, "action").unwrap_or_default());
        let method = attr(attrs, "method").unwrap_or_else(|| "get".to_string()).to_uppercase();
        let close = lower[start..]
            .find("</form>")
            .map(|i| start + i)
            .unwrap_or(html.len().min(start + 20_000));
        let inner = &html[start..close];
        let mut fields: Vec<FormField> = Vec::new();
        let inner_lower = inner.to_lowercase();
        let mut scan = 0usize;
        while fields.len() < 20 {
            let Some(p) = inner_lower[scan..].find("<input") else { break };
            let i_start = scan + p;
            let Some(i_gt) = inner[i_start..].find('>') else { break };
            let i_attrs = &inner[i_start + 6..i_start + i_gt];
            let name = attr(i_attrs, "name").unwrap_or_default();
            if !name.is_empty() && !name.starts_with('_') {
                fields.push(FormField {
                    name,
                    kind: attr(i_attrs, "type").unwrap_or_else(|| "text".to_string()),
                    placeholder: attr(i_attrs, "placeholder").unwrap_or_default(),
                    required: i_attrs.to_lowercase().contains("required"),
                });
            }
            scan = i_start + i_gt;
            if scan >= inner.len() {
                break;
            }
        }
        let submit = text_of_tag(inner, "button").unwrap_or_default();
        out.push(PageForm {
            action,
            method,
            fields,
            submit,
        });
        search = start + 5;
        if search >= html.len() {
            break;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Cache + host verdicts
// ---------------------------------------------------------------------------

fn cache_key(url: &str) -> String {
    format!("p:{url}")
}

pub fn cached(url: &str) -> Option<PageRead> {
    let raw = with(|m| store::get(m, &cache_key(url)))?;
    let entry: CachedPage = serde_json::from_str(&raw).ok()?;
    if entry.expires_at <= now() {
        return None;
    }
    let mut page = entry.page;
    page.from_cache = true;
    let age_min = (now().saturating_sub(page.fetched_at)) / (60 * 1_000_000_000);
    page.note = if age_min == 0 {
        "From the canister's cache — read less than a minute ago, so this cost no cycles.".to_string()
    } else {
        format!("From the canister's cache — fetched {age_min} minute(s) ago, so this cost no cycles.")
    };
    Some(page)
}

pub fn remember(page: &PageRead) {
    let json = serde_json::to_string(&CachedPage {
        page: {
            let mut p = page.clone();
            p.from_cache = false;
            p
        },
        expires_at: now() + CACHE_TTL_NS,
        bytes: page.text.len() as u64,
    });
    let Ok(json) = json else { return };
    with(|m| {
        store::put(m, &cache_key(&page.url), &json);
        // Cap the cache: drop the oldest pages once there are too many.
        let mut keys: Vec<(String, u64)> = store::scan(m, "p:")
            .into_iter()
            .filter_map(|(k, v)| {
                let e: CachedPage = serde_json::from_str(&v).ok()?;
                Some((k, e.page.fetched_at))
            })
            .collect();
        if keys.len() > CACHE_MAX {
            keys.sort_by_key(|(_, at)| *at);
            let drop_n = keys.len() - CACHE_MAX;
            for (k, _) in keys.into_iter().take(drop_n) {
                store::del(m, &k);
            }
        }
    });
    // Remember the verdict for this host so the next visit does not spend a fetch.
    if let Some(service) = page.app_service.clone() {
        with(|m| store::put(m, &format!("h:{}", host_of(&page.url)), &format!("app:{service}")));
    } else {
        with(|m| store::put(m, &format!("h:{}", host_of(&page.url)), "read"));
    }
    let misses = stat("stat:miss") + 1;
    with(|m| store::put(m, "stat:miss", &misses.to_string()));
}

pub fn host_verdict(url: &str) -> Option<String> {
    with(|m| store::get(m, &format!("h:{}", host_of(url))))
}

fn stat(key: &str) -> u64 {
    with(|m| store::get(m, key))
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}

pub fn note_cache_hit() {
    // Read the counter before taking the borrow: `stat` borrows the same map.
    let hits = stat("stat:hit") + 1;
    with(|m| store::put(m, "stat:hit", &hits.to_string()));
}

pub fn cache_stats() -> CacheStats {
    let pages = with(|m| store::scan(m, "p:"));
    CacheStats {
        pages: pages.len() as u64,
        bytes: pages.iter().map(|(_, v)| v.len() as u64).sum(),
        oldest_at: pages
            .iter()
            .filter_map(|(_, v)| serde_json::from_str::<CachedPage>(v).ok())
            .map(|e| e.page.fetched_at)
            .min()
            .unwrap_or(0),
        hits: stat("stat:hit"),
        miss: stat("stat:miss"),
    }
}

pub fn clear_cache() -> u64 {
    let keys: Vec<String> = with(|m| store::scan(m, "p:").into_iter().map(|(k, _)| k).collect());
    let n = keys.len() as u64;
    with(|m| {
        for k in keys {
            store::del(m, &k);
        }
    });
    n
}

// ---------------------------------------------------------------------------
// Building a page, and deciding read vs app
// ---------------------------------------------------------------------------

/// Turn a fetched body into a `PageRead`. `status` and `content_type` come from
/// the outcall; nothing here trusts the page.
pub fn build(url: &str, status: u16, content_type: &str, body: &str) -> PageRead {
    let title = text_of_tag(body, "title")
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| host_of(url));
    let is_html = content_type.to_lowercase().contains("html") || content_type.is_empty();
    let (text, words) = if is_html {
        extract_text(body)
    } else {
        let clipped = body.chars().take(40_000).collect::<String>();
        let words = clipped.split_whitespace().count();
        (clipped, words)
    };
    let lower_body = body.to_lowercase();
    let script_count = lower_body.matches("<script").count();
    let host = host_of(url);
    let known = app_for_host(&host);

    // The rule: a real document stays READ. A shell is an app. A shell is a page
    // with almost no words that is mostly machinery: several scripts, a client
    // app root the framework fills in, or a script tag with nothing to say.
    let app_root = lower_body.contains("id=\"root\"")
        || lower_body.contains("id=\"app\"")
        || lower_body.contains("id=\"__next\"")
        || lower_body.contains("data-reactroot");
    // Thin is not the same as empty. A documentation page whose nav, header and
    // footer were stripped can be < 60 words and still be a real document — the
    // old rule called those "apps" and flipped iana.org to an account tab. So a
    // page that reads like prose is never a shell, and a framework root still is.
    let sentence_marks = text.matches('.').count() + text.matches('!').count() + text.matches('?').count();
    let reads_like_prose = sentence_marks >= 2 && words >= 10;
    let shell = app_root
        || (!reads_like_prose
            && words < SHELL_WORDS
            && (script_count >= 3 || (words < 10 && script_count >= 1)));
    let (mode, service, note) = match (known, shell) {
        (Some((service, label, _)), _) => (
            "app".to_string(),
            Some(service.to_string()),
            format!("{label} is an account surface — it answers strangers with an empty shell. Sign in below and Tia works it through its API instead."),
        ),
        (None, true) => (
            "app".to_string(),
            None,
            "This one builds itself in the browser — the canister got an empty frame, so there is nothing honest to read. Open it in a real tab and ask me about it.".to_string(),
        ),
        (None, false) => (
            "read".to_string(),
            None,
            String::new(),
        ),
    };

    PageRead {
        url: url.to_string(),
        title,
        mode,
        text,
        words: words as u64,
        links: if is_html { extract_links(body, url) } else { vec![] },
        forms: if is_html { extract_forms(body, url) } else { vec![] },
        app_service: service,
        from_cache: false,
        fetched_at: now(),
        status,
        note,
    }
}

/// The tab-control directives Tia writes in her replies: `[[open: url]]`,
/// `[[tab: n]]`, `[[close: n]]`. Parsed here so the front end and the canister
/// agree on the grammar.
pub fn parse_directives(reply: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = reply;
    while let Some(start) = rest.find("[[") {
        let Some(end) = rest[start..].find("]]") else { break };
        let body = &rest[start + 2..start + end];
        let lowered = body.to_lowercase();
        if lowered.starts_with("open:") || lowered.starts_with("tab:") || lowered.starts_with("close:") {
            out.push(body.trim().to_string());
        }
        rest = &rest[start + end + 2..];
    }
    out
}

/// The per-principal tab strip, so a reconnect restores what was open.
pub fn save_tabs(principal: &Principal, tabs: String) -> Result<(), String> {
    if tabs.len() > 8_000 {
        return Err("That tab strip is too large to store.".to_string());
    }
    with(|m| store::put(m, &format!("t:{}", principal.to_text()), &tabs));
    Ok(())
}

pub fn load_tabs(principal: &Principal) -> String {
    with(|m| store::get(m, &format!("t:{}", principal.to_text()))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn article() -> &'static str {
        r#"<html><head><title>Understanding the Network</title>
        <style>body{color:red}</style></head>
        <body>
          <nav><a href="/">Home</a><a href="/blog">Blog</a></nav>
          <header>Site header with a tagline</header>
          <div class="cookie">We use cookies. Accept all?</div>
          <article>
            <h1>Understanding the Network</h1>
            <p>The network is a set of machines that agree on one history. The
            first paragraph explains why that agreement is the whole trick.</p>
            <p>Canisters hold their own state and answer calls. Nothing about them
            needs a server standing behind a load balancer, and the code that runs
            is the code that was installed, byte for byte, which is why a canister
            can promise what a web server cannot. A call is a message; the reply is
            the new state. That is the entire model, and the rest is engineering:
            consensus, replication, cycles, and the certification of responses so a
            node cannot lie to one replica and tell the truth to another. When the
            agreement fails, the network stops instead of guessing, which is the
            property most people mean when they say this is not a blockchain.</p>
          </article>
          <footer>Copyright 2026 somebody</footer>
          <script>window.__DATA__ = {big: true};</script>
        </body></html>"#
    }

    #[test]
    fn reader_keeps_the_article_and_drops_the_chrome() {
        let (text, words) = extract_text(article());
        assert!(text.contains("the whole trick"));
        assert!(text.contains("load balancer"));
        assert!(!text.contains("Accept all"));
        assert!(!text.contains("Copyright"));
        assert!(!text.contains("window.__DATA__"));
        assert!(words > 30);
    }

    #[test]
    fn title_is_read_and_entities_decoded() {
        assert_eq!(
            text_of_tag("<head><title>Tom &amp; Jerry</title></head>", "title").unwrap(),
            "Tom & Jerry".to_string()
        );
    }

    #[test]
    fn links_resolve_against_the_page_and_skip_javascript() {
        let html = r#"<a href="/docs">Docs</a>
                      <a href="page2">Next</a>
                      <a href="https://example.com/x">Out</a>
                      <a href="javascript:void(0)">Nope</a>"#;
        let links = extract_links(html, "https://example.com/blog/post");
        assert_eq!(links.len(), 3);
        assert_eq!(links[0].href, "https://example.com/docs");
        assert_eq!(links[1].href, "https://example.com/blog/page2");
        assert_eq!(links[2].href, "https://example.com/x");
    }

    #[test]
    fn forms_carry_their_fields() {
        let html = r#"<form action="/search" method="post">
            <input name="q" type="text" placeholder="Search...">
            <input type="hidden" name="_csrf" value="x">
            <input name="lang" required>
            <button>Search</button>
          </form>"#;
        let forms = extract_forms(html, "https://example.com/");
        assert_eq!(forms.len(), 1);
        assert_eq!(forms[0].method, "POST");
        assert_eq!(forms[0].action, "https://example.com/search");
        assert_eq!(forms[0].fields.len(), 2);
        assert_eq!(forms[0].fields[0].name, "q");
        assert_eq!(forms[0].submit, "Search");
        assert!(forms[0].fields[1].required);
    }

    #[test]
    fn a_document_stays_a_read_tab() {
        let page = build("https://example.com/post", 200, "text/html", article());
        assert_eq!(page.mode, "read");
        assert!(page.app_service.is_none());
        assert!(page.words > 30);
        assert!(page.links.iter().any(|l| l.href == "https://example.com/blog"));
    }

    #[test]
    fn an_app_shell_flips_to_the_app_tab() {
        let shell = r#"<html><head><title>Gmail</title></head><body>
            <div id="root"></div>
            <script src="/a.js"></script><script src="/b.js"></script>
            <script src="/c.js"></script></body></html>"#;
        let page = build("https://mail.google.com/mail/u/0", 200, "text/html", shell);
        assert_eq!(page.mode, "app");
        assert_eq!(page.app_service.as_deref(), Some("gmail"));
        assert!(!page.note.is_empty());
    }

    #[test]
    fn an_unknown_shell_is_honest_about_being_a_shell() {
        let shell = r#"<html><body><div id="root"></div>
            <script src="/x.js"></script><script src="/y.js"></script>
            <script src="/z.js"></script></body></html>"#;
        let page = build("https://app.example.org/", 200, "text/html", shell);
        assert_eq!(page.mode, "app");
        assert!(page.note.contains("real tab"));
    }

    #[test]
    fn a_thin_document_page_is_read_not_an_app() {
        // iana.org style: nav, header and footer stripped, a few sentences of real
        // prose left, and analytics scripts on the page. Thin, not empty.
        let page = build(
            "https://iana.org/help/example-domains",
            200,
            "text/html",
            r#"<html><head><title>Example Domains</title></head><body>
               <nav><a href="/domains">Domains</a><a href="/protocols">Protocols</a></nav>
               <main><h1>Example Domains</h1>
                 <p>As described in RFC 2606 and RFC 6761, a number of domains such as example.com
                 and example.net are designed for use in documentation and testing.</p>
                 <p>They are not intended for real use, and you should not rely on them.</p></main>
               <footer>IANA</footer>
               <script src="/analytics.js"></script><script src="/site.js"></script>
               <script src="/widgets.js"></script></body></html>"#,
        );
        assert_eq!(page.mode, "read");
        assert!(page.app_service.is_none());
        assert!(page.note.is_empty());
    }

    #[test]
    fn directives_are_parsed_and_prose_ignored() {
        let reply = "Opening that for you. [[open: https://example.com]] Then [[tab: 2]] and [[close: 1]]. [[not a directive]]";
        let found = parse_directives(reply);
        assert_eq!(found.len(), 3);
        assert!(found[0].starts_with("open:"));
    }

    #[test]
    fn hosts_map_to_their_service() {
        assert_eq!(app_for_host("mail.google.com").unwrap().0, "gmail");
        assert_eq!(app_for_host("x.com").unwrap().0, "x");
        assert!(app_for_host("example.com").is_none());
        assert_eq!(host_of("https://mail.google.com/mail/u/0"), "mail.google.com");
    }
}
