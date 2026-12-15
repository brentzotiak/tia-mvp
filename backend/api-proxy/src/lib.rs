//! API proxy. Anthropic (text) and OpenAI (speech) leave through here, and
//! only when the KIP asks. Ordinary chat does not. Keys are set by a controller
//! and are never returned.

use std::cell::RefCell;

use candid::Principal;
use ic_cdk::api::management_canister::http_request::{
    http_request, CanisterHttpRequestArgument, HttpHeader, HttpMethod, HttpResponse, TransformArgs,
    TransformContext,
};
use ic_cdk::{query, update};
use ic_stable_structures::memory_manager::{MemoryId, MemoryManager, VirtualMemory};
use ic_stable_structures::{DefaultMemoryImpl, StableBTreeMap};

type Memory = VirtualMemory<DefaultMemoryImpl>;

const HTTP_CYCLES: u128 = 800_000_000_000;
const MAX_RESPONSE: u64 = 200_000;

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static SECRETS: RefCell<StableBTreeMap<Vec<u8>, Vec<u8>, Memory>> = RefCell::new(
        StableBTreeMap::init(MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))))
    );
}

fn secret(name: &str) -> Option<String> {
    SECRETS.with(|s| {
        s.borrow()
            .get(&name.as_bytes().to_vec())
            .and_then(|raw| String::from_utf8(raw).ok())
            .filter(|v| !v.is_empty())
    })
}

fn writer() -> Option<Principal> {
    secret("writer").and_then(|text| Principal::from_text(text).ok())
}

fn may_call() -> Result<Principal, String> {
    let caller = ic_cdk::caller();
    if ic_cdk::api::is_controller(&caller) || writer().map_or(false, |w| w == caller) {
        return Ok(caller);
    }
    Err("The API proxy accepts calls from the KIP only.".to_string())
}

#[update]
fn set_writer(keeper: Principal) -> Result<String, String> {
    if !ic_cdk::api::is_controller(&ic_cdk::caller()) {
        return Err("Only a controller can set the writer.".to_string());
    }
    SECRETS.with(|s| {
        s.borrow_mut()
            .insert(b"writer".to_vec(), keeper.to_text().into_bytes());
    });
    Ok(format!("writer set to {keeper}"))
}

/// `name` is `anthropic` or `openai`. The value is stored and never read back.
#[update]
fn set_key(name: String, value: String) -> Result<String, String> {
    if !ic_cdk::api::is_controller(&ic_cdk::caller()) {
        return Err("Only a controller can set a key.".to_string());
    }
    let name = name.trim().to_ascii_lowercase();
    if name != "anthropic" && name != "openai" {
        return Err("The key name is anthropic or openai.".to_string());
    }
    if value.trim().is_empty() {
        SECRETS.with(|s| {
            s.borrow_mut().remove(&name.as_bytes().to_vec());
        });
        return Ok(format!("{name} key cleared"));
    }
    SECRETS.with(|s| {
        s.borrow_mut()
            .insert(name.as_bytes().to_vec(), value.trim().as_bytes().to_vec());
    });
    Ok(format!("{name} key stored"))
}

#[update]
fn ping() -> String {
    format!(
        "API_PROXY — writer: {:?}, anthropic: {}, openai: {}",
        writer().map(|w| w.to_text()),
        if secret("anthropic").is_some() { "set" } else { "unset" },
        if secret("openai").is_some() { "set" } else { "unset" }
    )
}

#[query]
fn transform_http(raw: TransformArgs) -> HttpResponse {
    HttpResponse {
        status: raw.response.status,
        headers: vec![],
        body: raw.response.body,
    }
}

async fn post(url: &str, headers: Vec<HttpHeader>, body: Vec<u8>) -> Result<Vec<u8>, String> {
    let arg = CanisterHttpRequestArgument {
        url: url.to_string(),
        max_response_bytes: Some(MAX_RESPONSE),
        method: HttpMethod::POST,
        headers,
        body: Some(body),
        transform: Some(TransformContext::from_name(
            "transform_http".to_string(),
            vec![],
        )),
    };
    match http_request(arg, HTTP_CYCLES).await {
        Ok((response,)) => {
            let status: u16 = response.status.0.clone().try_into().unwrap_or(0);
            if !(200..300).contains(&status) {
                let text = String::from_utf8_lossy(&response.body);
                let clip: String = text.chars().take(400).collect();
                return Err(format!("The provider answered {status}. {clip}"));
            }
            Ok(response.body)
        }
        Err((code, message)) => Err(format!("The provider could not be reached ({code:?}). {message}")),
    }
}

/// One completion. The KIP calls this only when a turn is explicitly sent to
/// the model. It is not the path for ordinary chat.
#[update]
async fn complete(model: String, prompt: String) -> Result<String, String> {
    may_call()?;
    let key = secret("anthropic").ok_or_else(|| {
        "No Anthropic key is set. A controller stores one with set_key.".to_string()
    })?;
    let prompt: String = prompt.chars().take(8_000).collect();
    if prompt.trim().is_empty() {
        return Err("There is nothing to send.".to_string());
    }
    let model = if model.trim().is_empty() {
        "claude-sonnet-4-5".to_string()
    } else {
        model.trim().to_string()
    };
    let body = serde_json::json!({
        "model": model,
        "max_tokens": 800,
        "messages": [{ "role": "user", "content": prompt }]
    });
    let raw = post(
        "https://api.anthropic.com/v1/messages",
        vec![
            HttpHeader { name: "content-type".into(), value: "application/json".into() },
            HttpHeader { name: "x-api-key".into(), value: key },
            HttpHeader { name: "anthropic-version".into(), value: "2023-06-01".into() },
        ],
        body.to_string().into_bytes(),
    )
    .await?;
    let parsed: serde_json::Value = serde_json::from_slice(&raw)
        .map_err(|_| "The model replied in a shape I could not read.".to_string())?;
    parsed["content"]
        .as_array()
        .and_then(|parts| {
            parts.iter().find_map(|part| {
                part.get("text").and_then(|t| t.as_str()).map(|s| s.to_string())
            })
        })
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "The model replied without any text.".to_string())
}

/// Speech for a short line. OpenAI does the audio; Anthropic does not.
#[update]
async fn speak(text: String, voice: String) -> Result<Vec<u8>, String> {
    may_call()?;
    let key = secret("openai").ok_or_else(|| {
        "No OpenAI key is set. A controller stores one with set_key.".to_string()
    })?;
    let text: String = text.chars().take(2_000).collect();
    if text.trim().is_empty() {
        return Err("There is nothing to say.".to_string());
    }
    let voice = if voice.trim().is_empty() { "nova" } else { voice.trim() };
    let body = serde_json::json!({
        "model": "tts-1",
        "input": text,
        "voice": voice,
        "response_format": "mp3"
    });
    post(
        "https://api.openai.com/v1/audio/speech",
        vec![
            HttpHeader { name: "content-type".into(), value: "application/json".into() },
            HttpHeader { name: "authorization".into(), value: format!("Bearer {key}") },
        ],
        body.to_string().into_bytes(),
    )
    .await
}
