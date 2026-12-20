//! Module — `brain.rs`: the one seam between Tia's rule layer and a model.
//!
//! Task #24. The rule layer answers almost everything from Gospel, scripture,
//! stores and pattern matches. What it cannot place (`Intent::Open`, the
//! design's 5%) used to print the honest "my reasoning layer isn't wired yet"
//! line. That line is the fallback still; `brain::answer(context) -> Draft` is
//! what stands in front of it now.
//!
//! The seam is an interface, not a vendor:
//!
//! - `OutcallBrain` — an IC HTTPS outcall to an OpenAI-compatible
//!   `chat/completions` endpoint. Provider, base URL, model and key live in
//!   canister STATE and are set by an admin (`set_brain_config`), never in the
//!   repo. `openrouter` is the default (one key reaches every model); `ty_relay`
//!   is our own memoising relay (same request shape, `x-ty-key` header, and the
//!   memo is what makes replicas agree on a model answer); `custom` is any
//!   OpenAI-compatible URL with a bearer key.
//! - `TyBrain` — an inter-canister call to the Ty canister's `complete`
//!   (`docs/TY-SPEC.md` §3) when that canister exists. Configured by
//!   `provider = "ty"` plus a `ty_canister` principal; nothing else changes.
//!
//! Replica agreement (the `SysTransient` lesson): the request is a fixed shape
//! (system + user message, `temperature: 0`, `stream: false`, `max_tokens` in a
//! bounded range), and `transform_brain` canonicalises the response body —
//! status, message text, finish reason and token counts only; headers, ids,
//! dates and cost details are dropped. A direct provider can still return a
//! different sample to two replicas; then the outcall fails consensus and this
//! module returns the rule layer's honest line. The `ty_relay` path avoids that
//! by memoising one response per request hash (see `ty/docs/TY-SPEC.md` §2).
//!
//! Budget guard: a per-user token ceiling per UTC day (prompt tokens counted
//! before the call; reply tokens counted from the provider's usage), a bounded
//! `max_tokens`, a bounded input (`MAX_INPUT_CHARS`), a per-call cycle ceiling,
//! and a configured `timeout_ms` clamped to the subnet's outcall deadline. On
//! any failure — no key, cap reached, provider error, no consensus, empty
//! reply — the draft the rule layer built is returned unchanged: never a
//! silent empty answer.
//!
//! The prompt is `intelligence.rs`'s own bundle: Gospel of Tia (frozen, from
//! state), Zo's Gospel as the behavioural foundation, the scripture anchors
//! that match the message, the knowledge graph facts and the caller's recent
//! turns, under the same 12k-character budget. The live user message (with any
//! page text the browser tab appended) is the user turn.

use std::future::Future;
use std::pin::Pin;

use candid::{CandidType, Deserialize, Principal};
use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};
use serde::Serialize;

use super::gospel::Draft;
use super::intelligence::ContextBundle;
use super::store::clip;

/// The seam's name, for `route_preview` and docs.
pub const SEAM: &str = "brain::answer";

pub const DEFAULT_OPENROUTER_URL: &str = "https://openrouter.ai/api/v1";
pub const DEFAULT_TY_RELAY_URL: &str = "https://ty-relay.tia-relay.workers.dev";
/// Sonnet-class for Tia (Brent, 2026-12-14).
pub const DEFAULT_MODEL: &str = "anthropic/claude-sonnet-4.5";
pub const DEFAULT_MAX_TOKENS: u32 = 800;
/// Per-user, per-UTC-day ceiling. A grounded Tia turn is ~4–5k tokens with the
/// 12k-character context, so 50k is roughly ten model turns a day per caller.
pub const DEFAULT_DAILY_TOKENS: u64 = 50_000;
pub const DEFAULT_TIMEOUT_MS: u32 = 25_000;
/// The Internet Computer's HTTP outcall deadline is ~30 s; a configured value
/// above this cannot be honoured, so it is refused rather than pretended.
pub const MAX_TIMEOUT_MS: u32 = 30_000;
/// The user turn is clipped to this many characters; a browser page's text
/// arrives appended to the question, so this keeps the question and the page's
/// opening grounded without sending a whole article.
pub const MAX_INPUT_CHARS: usize = 10_000;
/// A completion of `max_tokens` (≤4096) fits well inside this, with JSON around it.
pub const MAX_RESPONSE_BYTES: u64 = 64_000;
/// Per-call cycle ceiling: one outcall is ~400M cycles plus ~0.1M per byte of
/// request and response, so 30B covers a 64 KB response and bounds the spend.
pub const BRAIN_CALL_CYCLES: u128 = 30_000_000_000;

// ---------------------------------------------------------------------------
// State: configuration lives in STATE (MemoryId 2), set by an admin.
// ---------------------------------------------------------------------------

fn cfg_str(key: &str) -> Option<String> {
    crate::state_get(key)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn cfg_u64(key: &str, default: u64) -> u64 {
    cfg_str(key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn read_counter(key: &str) -> u64 {
    crate::state_get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
}

fn bump(key: &str, by: u64) -> u64 {
    let next = read_counter(key) + by;
    crate::state_put(key, &next.to_string());
    next
}

/// Everything the seam needs to decide where the model lives.
#[derive(Clone, Debug)]
pub struct BrainConfig {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub max_tokens: u32,
    pub daily_tokens_per_user: u64,
    pub timeout_ms: u32,
    pub ty_canister: Option<Principal>,
}

pub fn provider() -> String {
    cfg_str("brain:provider").unwrap_or_else(|| "openrouter".to_string())
}

pub fn config() -> BrainConfig {
    let provider = provider();
    let base_url = cfg_str("brain:base_url").unwrap_or_else(|| match provider.as_str() {
        "ty_relay" => DEFAULT_TY_RELAY_URL.to_string(),
        "ty" => String::new(),
        _ => DEFAULT_OPENROUTER_URL.to_string(),
    });
    let model = cfg_str("brain:model").unwrap_or_else(|| DEFAULT_MODEL.to_string());
    BrainConfig {
        provider,
        base_url,
        model,
        api_key: cfg_str("brain:api_key"),
        max_tokens: cfg_u64("brain:max_tokens", DEFAULT_MAX_TOKENS as u64).min(4096) as u32,
        daily_tokens_per_user: cfg_u64("brain:daily_tokens_per_user", DEFAULT_DAILY_TOKENS),
        timeout_ms: cfg_u64("brain:timeout_ms", DEFAULT_TIMEOUT_MS as u64).min(MAX_TIMEOUT_MS as u64)
            as u32,
        ty_canister: cfg_str("brain:ty_canister").and_then(|t| Principal::from_text(t).ok()),
    }
}

/// What an admin sends when changing the provider. `None` on an optional field
/// keeps its current value; `api_key: Some("")` clears the key.
#[derive(Clone, Debug, Default)]
pub struct ConfigUpdate {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub max_tokens: Option<u32>,
    pub daily_tokens_per_user: Option<u64>,
    pub timeout_ms: Option<u32>,
    pub ty_canister: Option<String>,
}

/// Validate the whole update before writing any of it, so a bad field cannot
/// leave half a configuration behind.
pub fn set_config(up: ConfigUpdate) -> Result<(), String> {
    let provider = up.provider.trim().to_ascii_lowercase();
    if !["openrouter", "ty_relay", "ty", "custom"].contains(&provider.as_str()) {
        return Err("Provider must be one of: openrouter, ty_relay, ty, custom.".to_string());
    }
    let default_url = match provider.as_str() {
        "ty_relay" => DEFAULT_TY_RELAY_URL,
        "ty" => "",
        _ => DEFAULT_OPENROUTER_URL,
    };
    let base = up.base_url.trim().trim_end_matches('/').to_string();
    let base = if base.is_empty() { default_url.to_string() } else { base };
    if provider != "ty" && !base.starts_with("https://") {
        return Err("The base URL must be an https:// address.".to_string());
    }
    let model = {
        let m = up.model.trim();
        if m.is_empty() {
            DEFAULT_MODEL.to_string()
        } else {
            m.chars().take(120).collect()
        }
    };
    if let Some(max_tokens) = up.max_tokens {
        if !(32..=4096).contains(&max_tokens) {
            return Err("max_tokens must be between 32 and 4096.".to_string());
        }
    }
    if let Some(ceiling) = up.daily_tokens_per_user {
        if ceiling > 10_000_000 {
            return Err("The daily token ceiling is too large (10,000,000 max).".to_string());
        }
    }
    if let Some(timeout_ms) = up.timeout_ms {
        if !(1_000..=MAX_TIMEOUT_MS).contains(&timeout_ms) {
            return Err(format!(
                "timeout_ms must be between 1000 and {MAX_TIMEOUT_MS} — the Internet Computer's outcall deadline."
            ));
        }
    }
    let key_to_write = match up.api_key {
        Some(k) => {
            let k = k.trim().to_string();
            if k.len() > 4_096 {
                return Err("That key is too large to store.".to_string());
            }
            Some(k)
        }
        None => None,
    };
    let ty_to_write = match up.ty_canister {
        Some(t) => {
            let t = t.trim().to_string();
            if !t.is_empty() && Principal::from_text(&t).is_err() {
                return Err("ty_canister is not a canister principal.".to_string());
            }
            Some(t)
        }
        None => None,
    };

    // --- validated; write ---
    crate::state_put("brain:provider", &provider);
    crate::state_put("brain:base_url", &base);
    crate::state_put("brain:model", &model);
    if let Some(k) = key_to_write {
        crate::state_put("brain:api_key", &k);
    }
    if let Some(mt) = up.max_tokens {
        crate::state_put("brain:max_tokens", &mt.to_string());
    }
    if let Some(d) = up.daily_tokens_per_user {
        crate::state_put("brain:daily_tokens_per_user", &d.to_string());
    }
    if let Some(t) = up.timeout_ms {
        crate::state_put("brain:timeout_ms", &t.to_string());
    }
    if let Some(t) = ty_to_write {
        crate::state_put("brain:ty_canister", &t);
    }
    Ok(())
}

/// What Settings shows: the configuration (never the key itself) and the spend
/// this caller has used today against the visible ceiling.
#[derive(CandidType, Deserialize, Serialize, Clone, Debug)]
pub struct BrainStatus {
    pub configured: bool,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    /// True when a key is stored; the key is never returned by any method.
    pub key_set: bool,
    pub max_tokens: u32,
    pub daily_tokens_per_user: u64,
    pub timeout_ms: u32,
    pub max_input_chars: u32,
    pub ty_canister: Option<String>,
    pub tokens_today: u64,
    pub calls_today: u64,
    pub tokens_total: u64,
    pub calls_total: u64,
    pub failures_total: u64,
    pub last_error: Option<String>,
    /// outcall | ty | none — which implementation the seam will use.
    pub seam: String,
}

pub fn seam_of(cfg: &BrainConfig) -> &'static str {
    match cfg.provider.as_str() {
        "ty" if cfg.ty_canister.is_some() => "ty",
        "ty" => "none",
        _ if cfg.api_key.is_some() => "outcall",
        _ => "none",
    }
}

pub fn status(caller: &Principal) -> BrainStatus {
    let cfg = config();
    let seam = seam_of(&cfg);
    let day = utc_day(crate::now());
    BrainStatus {
        configured: seam != "none",
        provider: cfg.provider,
        base_url: cfg.base_url,
        model: cfg.model,
        key_set: cfg.api_key.is_some(),
        max_tokens: cfg.max_tokens,
        daily_tokens_per_user: cfg.daily_tokens_per_user,
        timeout_ms: cfg.timeout_ms,
        max_input_chars: MAX_INPUT_CHARS as u32,
        ty_canister: cfg.ty_canister.map(|p| p.to_text()),
        tokens_today: tokens_today(caller, day),
        calls_today: calls_today(caller, day),
        tokens_total: read_counter("brain:total:tokens"),
        calls_total: read_counter("brain:total:calls"),
        failures_total: read_counter("brain:failures"),
        last_error: cfg_str("brain:last_error"),
        seam: seam.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Spend ledger: per caller, per UTC day, in STATE.
// ---------------------------------------------------------------------------

/// Days since the Unix epoch — UTC, so every replica agrees on the key.
pub fn utc_day(now_ns: u64) -> u64 {
    now_ns / 86_400_000_000_000
}

/// Rough tokens: four characters to one token, rounded up. Used for the
/// pre-call guard and only when the provider reports no usage.
pub fn estimate_tokens(text: &str) -> usize {
    (text.chars().count() + 3) / 4
}

fn tokens_key(caller: &Principal, day: u64) -> String {
    format!("brain:use:{}:{day}:tokens", caller.to_text())
}

fn calls_key(caller: &Principal, day: u64) -> String {
    format!("brain:use:{}:{day}:calls", caller.to_text())
}

pub fn tokens_today(caller: &Principal, day: u64) -> u64 {
    read_counter(&tokens_key(caller, day))
}

pub fn calls_today(caller: &Principal, day: u64) -> u64 {
    read_counter(&calls_key(caller, day))
}

fn record_usage(caller: &Principal, day: u64, tokens: u64) {
    bump(&tokens_key(caller, day), tokens);
    bump(&calls_key(caller, day), 1);
    bump("brain:total:tokens", tokens);
    bump("brain:total:calls", 1);
    bump(&format!("brain:day:{day}:tokens"), tokens);
}

fn record_error(message: &str) {
    bump("brain:failures", 1);
    crate::state_put("brain:last_error", &clip(message, 240));
}

// ---------------------------------------------------------------------------
// The seam
// ---------------------------------------------------------------------------

/// Everything one model turn carries: the prompt `intelligence.rs` built, the
/// live user message, who is asking, and the rule layer's honest line to keep
/// if the model path cannot answer.
#[derive(Clone, Debug)]
pub struct BrainContext {
    pub system: String,
    pub user: String,
    pub caller: Principal,
    pub purpose: String,
    pub fallback: Draft,
}

impl BrainContext {
    pub fn from_bundle(
        bundle: &ContextBundle,
        caller: &Principal,
        text: &str,
        fallback: Draft,
    ) -> Self {
        let user: String = text.trim().chars().take(MAX_INPUT_CHARS).collect();
        Self {
            system: bundle.system_prompt(),
            user,
            caller: *caller,
            purpose: "chat".to_string(),
            fallback,
        }
    }
}

/// What a model turn answered.
#[derive(Clone, Debug)]
pub struct ModelReply {
    pub text: String,
    /// total_tokens when the provider reported usage; 0 means "estimate it".
    pub tokens: u64,
}

/// The seam's result: a draft (the model's answer or the rule layer's honest
/// line) and one trace note saying which path it took and why.
#[derive(Clone, Debug)]
pub struct Answer {
    pub draft: Draft,
    pub note: String,
}

fn fallback(cx: &BrainContext, note: &str) -> Answer {
    Answer {
        draft: cx.fallback.clone(),
        note: note.to_string(),
    }
}

/// One implementation behind the seam. Two exist: `OutcallBrain` and `TyBrain`.
pub trait BrainImpl {
    fn label(&self) -> &'static str;
    fn ask<'a>(
        &'a self,
        cx: &'a BrainContext,
    ) -> Pin<Box<dyn Future<Output = Result<ModelReply, String>> + 'a>>;
}

/// The seam: answer an open turn from the model if one is configured and the
/// budget allows it; otherwise hand back the rule layer's own draft.
pub async fn answer(cx: &BrainContext) -> Answer {
    let mut cfg = config();
    let seam = seam_of(&cfg);
    if seam == "none" {
        return if cfg.provider == "ty" {
            fallback(cx, "brain:off(ty canister not set)")
        } else {
            fallback(cx, "brain:off(no key)")
        };
    }

    // --- budget guard: per-user tokens per UTC day, prompt included ---
    let day = utc_day(crate::now());
    let ceiling = cfg.daily_tokens_per_user;
    let used = tokens_today(&cx.caller, day);
    let est_prompt = estimate_tokens(&cx.system) + estimate_tokens(&cx.user);
    if ceiling > 0 {
        if used >= ceiling {
            return fallback(cx, &format!("brain:cap({used}/{ceiling} tokens today)"));
        }
        let remaining = ceiling - used;
        if est_prompt as u64 >= remaining {
            return fallback(
                cx,
                &format!("brain:cap(prompt ~{est_prompt}t over {remaining}t left)"),
            );
        }
        let room = remaining - est_prompt as u64;
        if room < 32 {
            return fallback(cx, &format!("brain:cap({room}t left for the reply)"));
        }
        cfg.max_tokens = cfg.max_tokens.min(room as u32);
    }
    cfg.timeout_ms = cfg.timeout_ms.min(MAX_TIMEOUT_MS);

    let client: Box<dyn BrainImpl> = if seam == "ty" {
        Box::new(TyBrain {
            canister: match cfg.ty_canister {
                Some(p) => p,
                None => return fallback(cx, "brain:off(ty canister not set)"),
            },
            model: cfg.model.clone(),
            max_tokens: cfg.max_tokens,
        })
    } else {
        Box::new(OutcallBrain { cfg: cfg.clone() })
    };

    match client.ask(cx).await {
        Ok(reply) => {
            let text = reply.text.trim().to_string();
            if text.is_empty() {
                record_error("The model returned no text.");
                return fallback(cx, "brain:empty");
            }
            let tokens = if reply.tokens > 0 {
                reply.tokens
            } else {
                (est_prompt + estimate_tokens(&text)) as u64
            };
            record_usage(&cx.caller, day, tokens);
            // A success clears the stale error line, so Settings shows an error
            // only when the most recent model turn really failed.
            crate::state_put("brain:last_error", "");
            let source: &'static str = if seam == "ty" { "brain:ty" } else { "brain:outcall" };
            Answer {
                draft: Draft { text, source },
                note: format!("brain:{}({tokens}t, {})", seam, cfg.model),
            }
        }
        Err(e) => {
            record_error(&e);
            let short: String = e.chars().take(120).collect::<String>().replace('\n', " ");
            fallback(cx, &format!("brain:fallback({short})"))
        }
    }
}

// ---------------------------------------------------------------------------
// OutcallBrain — an IC HTTPS outcall to an OpenAI-compatible endpoint.
// ---------------------------------------------------------------------------

pub struct OutcallBrain {
    pub cfg: BrainConfig,
}

/// Where the chat-completions request goes: the configured base URL plus the
/// provider's path, unless the admin already put the full path in the base.
pub fn endpoint(base_url: &str, provider: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    let path = match provider {
        "ty_relay" => "/v1/chat",
        _ => "/chat/completions",
    };
    if base.ends_with(path) {
        base.to_string()
    } else {
        format!("{base}{path}")
    }
}

impl BrainImpl for OutcallBrain {
    fn label(&self) -> &'static str {
        "outcall"
    }

    fn ask<'a>(
        &'a self,
        cx: &'a BrainContext,
    ) -> Pin<Box<dyn Future<Output = Result<ModelReply, String>> + 'a>> {
        Box::pin(async move {
            let key = self
                .cfg
                .api_key
                .clone()
                .filter(|k| !k.is_empty())
                .ok_or_else(|| "No model key is set.".to_string())?;
            let url = endpoint(&self.cfg.base_url, &self.cfg.provider);
            // Fixed shape: same messages, same caps, temperature 0, no stream.
            // Replicas send identical bodies, which is also what lets the
            // memoising Ty relay hand every replica the same bytes.
            let body = serde_json::json!({
                "model": &self.cfg.model,
                "messages": [
                    { "role": "system", "content": &cx.system },
                    { "role": "user", "content": &cx.user },
                ],
                "max_tokens": self.cfg.max_tokens,
                "temperature": 0,
                "stream": false,
            });
            let mut headers = vec![HttpHeader {
                name: "content-type".to_string(),
                value: "application/json".to_string(),
            }];
            if self.cfg.provider == "ty_relay" {
                headers.push(HttpHeader {
                    name: "x-ty-key".to_string(),
                    value: key,
                });
            } else {
                headers.push(HttpHeader {
                    name: "authorization".to_string(),
                    value: format!("Bearer {key}"),
                });
            }
            let arg = CanisterHttpRequestArgument {
                url,
                max_response_bytes: Some(MAX_RESPONSE_BYTES),
                method: HttpMethod::POST,
                headers,
                body: Some(body.to_string().into_bytes()),
                transform: Some(TransformContext::from_name(
                    "transform_brain".to_string(),
                    vec![],
                )),
            };
            // The subnet enforces the outcall deadline (~30 s); `timeout_ms` is
            // the configured ceiling shown in Settings and clamped to it.
            //
            // Consensus retry, for the memoising relay only: every replica calls
            // the relay at the same instant, so on a cold hash they can arrive
            // before the reply is memoised and each gets its own sample — a
            // `SysTransient` consensus failure. By the time that error returns
            // the first reply is stored, so one retry serves every replica the
            // same bytes. A direct provider has no memo, so a retry there would
            // only pay twice for the same disagreement; it fails straight to the
            // honest fallback.
            let mut response = None;
            for attempt in 1..=2u8 {
                let arg = arg.clone();
                match http_request(arg, BRAIN_CALL_CYCLES).await {
                    Ok((resp,)) => {
                        response = Some(resp);
                        break;
                    }
                    Err((code, msg)) => {
                        let code_text = format!("{code:?}");
                        let retry = self.cfg.provider == "ty_relay"
                            && attempt == 1
                            && code_text.contains("SysTransient");
                        if !retry {
                            return Err(format!("outcall failed ({code_text}): {}", clip(&msg, 120)));
                        }
                    }
                }
            }
            let response = match response {
                Some(r) => r,
                None => return Err("outcall failed (SysTransient): no response after the retry".to_string()),
            };
            let status: u16 = response.status.0.try_into().unwrap_or(0);
            let text = String::from_utf8_lossy(&response.body).to_string();
            parse_completion(status, &text)
        })
    }
}

/// Read the canonical response produced by `transform_brain`.
fn parse_completion(status: u16, body: &str) -> Result<ModelReply, String> {
    let v: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| "The model replied in a shape I could not read.".to_string())?;
    if !(200..300).contains(&status) || v.get("ok").and_then(|x| x.as_bool()) != Some(true) {
        let msg = v
            .get("error")
            .and_then(|e| e.as_str())
            .filter(|m| !m.trim().is_empty())
            .unwrap_or("the provider refused the request");
        return Err(format!("The provider answered {status}: {msg}"));
    }
    let text = v
        .get("content")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if text.is_empty() {
        return Err("The model returned an empty answer.".to_string());
    }
    let usage = v.get("usage");
    let pick = |k: &str| usage.and_then(|u| u.get(k)).and_then(|x| x.as_u64()).unwrap_or(0);
    let total = pick("total_tokens");
    let tokens = if total > 0 {
        total
    } else {
        pick("prompt_tokens") + pick("completion_tokens")
    };
    Ok(ModelReply { text, tokens })
}

/// `transform_brain` — the consensus transform. Every replica runs this on the
/// raw provider response before they are compared, so the output holds only
/// what decides the answer: ok/error, the message text, the finish reason and
/// the three token counts. Response headers (date, cf-ray, request ids) and the
/// provider's volatile fields (id, created, cost details) are dropped.
pub fn transform(raw: TransformArgs) -> HttpResponse {
    let status: u64 = raw.response.status.0.clone().try_into().unwrap_or(0);
    let body = String::from_utf8_lossy(&raw.response.body).to_string();
    let canonical = canonical_response(status, &body);
    HttpResponse {
        status: raw.response.status,
        headers: Vec::new(),
        body: canonical.into_bytes(),
    }
}

/// The canonical body for one provider response. Pure and deterministic: the
/// same response bytes give the same canonical bytes, always.
pub fn canonical_response(status: u64, body: &str) -> String {
    let parsed: Option<serde_json::Value> = serde_json::from_str(body).ok();
    let out = if (200..300).contains(&status) {
        match parsed {
            Some(v) => {
                let choice = v.get("choices").and_then(|c| c.get(0));
                let content = choice
                    .and_then(|c| c.get("message"))
                    .and_then(|m| m.get("content"))
                    .and_then(|c| c.as_str())
                    .unwrap_or("");
                let finish = choice
                    .and_then(|c| c.get("finish_reason"))
                    .and_then(|f| f.as_str())
                    .unwrap_or("");
                let usage = v.get("usage");
                let pick = |k: &str| {
                    usage
                        .and_then(|u| u.get(k))
                        .and_then(|x| x.as_u64())
                        .unwrap_or(0)
                };
                serde_json::json!({
                    "ok": true,
                    "content": content,
                    "finish": finish,
                    "usage": {
                        "prompt_tokens": pick("prompt_tokens"),
                        "completion_tokens": pick("completion_tokens"),
                        "total_tokens": pick("total_tokens"),
                    }
                })
            }
            None => serde_json::json!({
                "ok": false,
                "error": format!("unreadable response: {}", clip(body, 200)),
            }),
        }
    } else {
        let msg = parsed.as_ref().and_then(|v| {
            v.get("error").and_then(|e| {
                e.get("message")
                    .and_then(|m| m.as_str())
                    .or_else(|| e.as_str())
            })
        });
        serde_json::json!({
            "ok": false,
            "error": msg
                .map(|m| clip(m, 240))
                .unwrap_or_else(|| clip(body, 240)),
        })
    };
    out.to_string()
}

// ---------------------------------------------------------------------------
// TyBrain — an inter-canister call to Ty's `complete` (docs/TY-SPEC.md §3),
// used when `provider = "ty"` and `ty_canister` is set.
// ---------------------------------------------------------------------------

pub struct TyBrain {
    pub canister: Principal,
    pub model: String,
    pub max_tokens: u32,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
enum TyRole {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
struct TyMessage {
    role: TyRole,
    content: String,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
struct TyRequest {
    principal: Principal,
    messages: Vec<TyMessage>,
    model: Option<String>,
    max_tokens: Option<u32>,
    temperature: Option<f32>,
    purpose: String,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
struct TyUsage {
    input_tokens: u64,
    output_tokens: u64,
    cycles: u64,
    lane: TyLane,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
enum TyLane {
    #[serde(rename = "onchain")]
    Onchain,
    #[serde(rename = "relay")]
    Relay,
}

#[derive(CandidType, Deserialize, Clone, Debug)]
enum TyAnswer {
    #[serde(rename = "ok")]
    Ok {
        text: String,
        model: String,
        usage: TyUsage,
        provider: String,
    },
    #[serde(rename = "error")]
    Error { code: String, detail: String },
}

impl BrainImpl for TyBrain {
    fn label(&self) -> &'static str {
        "ty"
    }

    fn ask<'a>(
        &'a self,
        cx: &'a BrainContext,
    ) -> Pin<Box<dyn Future<Output = Result<ModelReply, String>> + 'a>> {
        Box::pin(async move {
            let request = TyRequest {
                principal: cx.caller,
                messages: vec![
                    TyMessage {
                        role: TyRole::System,
                        content: cx.system.clone(),
                    },
                    TyMessage {
                        role: TyRole::User,
                        content: cx.user.clone(),
                    },
                ],
                model: if self.model.trim().is_empty() {
                    None
                } else {
                    Some(self.model.clone())
                },
                max_tokens: Some(self.max_tokens),
                temperature: Some(0.0),
                purpose: cx.purpose.clone(),
            };
            let (answer,): (TyAnswer,) =
                ic_cdk::api::call::call(self.canister, "complete", (request,))
                    .await
                    .map_err(|(code, msg)| format!("Ty call failed ({code:?}): {}", clip(&msg, 120)))?;
            match answer {
                TyAnswer::Ok {
                    text,
                    model: _,
                    usage,
                    provider: _,
                } => {
                    let total = usage.input_tokens.saturating_add(usage.output_tokens);
                    let _ = (&usage.cycles, &usage.lane);
                    Ok(ModelReply {
                        text,
                        tokens: total,
                    })
                }
                TyAnswer::Error { code, detail } => {
                    Err(format!("Ty refused ({code}): {}", clip(&detail, 120)))
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_key_is_utc() {
        assert_eq!(utc_day(0), 0);
        assert_eq!(utc_day(86_400_000_000_000), 1);
        assert_eq!(utc_day(86_400_000_000_000 * 20_714 + 5), 20_714);
    }

    #[test]
    fn token_estimate_is_four_chars_a_token() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("abcd"), 1);
        assert_eq!(estimate_tokens("abcde"), 2);
    }

    #[test]
    fn endpoint_appends_the_provider_path_once() {
        assert_eq!(
            endpoint("https://openrouter.ai/api/v1", "openrouter"),
            "https://openrouter.ai/api/v1/chat/completions"
        );
        assert_eq!(
            endpoint("https://openrouter.ai/api/v1/", "openrouter"),
            "https://openrouter.ai/api/v1/chat/completions"
        );
        assert_eq!(
            endpoint("https://ty-relay.tia-relay.workers.dev", "ty_relay"),
            "https://ty-relay.tia-relay.workers.dev/v1/chat"
        );
        assert_eq!(
            endpoint("https://ty-relay.tia-relay.workers.dev/v1/chat", "ty_relay"),
            "https://ty-relay.tia-relay.workers.dev/v1/chat"
        );
    }

    const OK_BODY: &str = r#"{
        "id": "gen-1", "created": 1, "model": "m", "provider": "Bedrock",
        "choices": [{"index": 0, "finish_reason": "stop",
            "message": {"role": "assistant", "content": "Hello there."}}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 4, "total_tokens": 14, "cost": 0.01}
    }"#;

    #[test]
    fn the_transform_keeps_the_answer_and_drops_the_noise() {
        let a = canonical_response(200, OK_BODY);
        let b = canonical_response(
            200,
            &OK_BODY
                .replace("gen-1", "gen-2")
                .replace("2024", "2025")
                .replace("0.01", "9.99"),
        );
        assert_eq!(a, b, "volatile provider fields must not change the canonical body");
        let v: serde_json::Value = serde_json::from_str(&a).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["content"], "Hello there.");
        assert_eq!(v["usage"]["total_tokens"], 14);
    }

    #[test]
    fn a_provider_error_becomes_an_honest_canonical_error() {
        let body = r#"{"error": {"message": "Invalid API key", "code": 401}}"#;
        let out = canonical_response(401, body);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["ok"], false);
        assert_eq!(v["error"], "Invalid API key");
    }

    #[test]
    fn parse_reads_the_canonical_body_and_refuses_empty() {
        let good = canonical_response(200, OK_BODY);
        let reply = parse_completion(200, &good).unwrap();
        assert_eq!(reply.text, "Hello there.");
        assert_eq!(reply.tokens, 14);

        let empty = canonical_response(
            200,
            r#"{"choices":[{"finish_reason":"stop","message":{"content":"   "}}]}"#,
        );
        assert!(parse_completion(200, &empty).is_err());

        let err = canonical_response(429, r#"{"error":{"message":"rate limited"}}"#);
        assert!(parse_completion(429, &err).unwrap_err().contains("rate limited"));
    }
}
