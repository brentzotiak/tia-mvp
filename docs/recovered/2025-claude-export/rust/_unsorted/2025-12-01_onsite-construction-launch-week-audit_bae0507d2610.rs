// src/lib.rs
const CHAT_JS: &[u8] = include_bytes!("../public/chat.js");

#[query]
pub fn http_request(req: HttpRequest) -> HttpResponse {
    match req.method.as_str() {
        "GET" => {
            match req.url.as_str() {
                "/chat.js" => {
                    HttpResponse {
                        status_code: 200,
                        headers: vec![
                            ("Content-Type".to_string(), "application/javascript".to_string()),
                            ("Cache-Control".to_string(), "max-age=3600".to_string()),
                        ],
                        body: CHAT_JS.to_vec(),
                    }
                },
                _ => {
                    HttpResponse {
                        status_code: 404,
                        headers: vec![],
                        body: b"Not Found".to_vec(),
                    }
                }
            }
        },
        _ => {
            HttpResponse {
                status_code: 405,
                headers: vec![],
                body: b"Method Not Allowed".to_vec(),
            }
        }
    }
}
