// src/lib.rs

use ic_cdk_macros::query;
use ic_cdk::export::candid::{CandidType, Deserialize};

#[derive(CandidType, Deserialize)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(CandidType)]
pub struct HttpResponse {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[query]
fn http_request(req: HttpRequest) -> HttpResponse {
    // Parse the URL path
    let path = req.url.trim_start_matches('/').split('?').next().unwrap_or("");
    
    match path {
        "" | "index.html" => serve_file(
            include_bytes!("../dist/index.html"),
            "text/html; charset=utf-8"
        ),
        "app.js" => serve_file(
            include_bytes!("../dist/app.js"),
            "application/javascript"
        ),
        "styles.css" => serve_file(
            include_bytes!("../dist/styles.css"),
            "text/css"
        ),
        path if path.starts_with("assets/") => {
            // Serve other assets
            match path {
                "assets/logo.png" => serve_file(
                    include_bytes!("../dist/assets/logo.png"),
                    "image/png"
                ),
                _ => HttpResponse {
                    status_code: 404,
                    headers: vec![],
                    body: b"Not Found".to_vec(),
                }
            }
        },
        _ => HttpResponse {
            status_code: 404,
            headers: vec![],
            body: b"Not Found".to_vec(),
        }
    }
}

fn serve_file(content: &[u8], content_type: &str) -> HttpResponse {
    HttpResponse {
        status_code: 200,
        headers: vec![
            ("Content-Type".to_string(), content_type.to_string()),
            ("Cache-Control".to_string(), "public, max-age=3600".to_string()),
            ("X-Content-Type-Options".to_string(), "nosniff".to_string()),
        ],
        body: content.to_vec(),
    }
}
