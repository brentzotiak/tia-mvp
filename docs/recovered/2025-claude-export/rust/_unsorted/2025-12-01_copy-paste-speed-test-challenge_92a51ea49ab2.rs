// frontend/src/lib.rs

use ic_cdk::api::call::ManualReply;
use ic_cdk::{query, update};
use ic_cdk::export::candid::{CandidType, Deserialize};

#[derive(CandidType, Deserialize)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(CandidType, Deserialize)]
pub struct HttpResponse {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

// Serve static assets
#[query]
fn http_request(req: HttpRequest) -> HttpResponse {
    let path = req.url.trim_start_matches('/');
    
    match path {
        "" | "index.html" => serve_file("index.html", "text/html"),
        "app.js" => serve_file("app.js", "application/javascript"),
        "styles.css" => serve_file("styles.css", "text/css"),
        _ => HttpResponse {
            status_code: 404,
            headers: vec![],
            body: b"Not Found".to_vec(),
        },
    }
}

fn serve_file(filename: &str, content_type: &str) -> HttpResponse {
    let body = match filename {
        "index.html" => include_bytes!("../dist/index.html").to_vec(),
        "app.js" => include_bytes!("../dist/app.js").to_vec(),
        "styles.css" => include_bytes!("../dist/styles.css").to_vec(),
        _ => vec![],
    };
    
    HttpResponse {
        status_code: 200,
        headers: vec![
            ("Content-Type".to_string(), content_type.to_string()),
            ("Cache-Control".to_string(), "public, max-age=3600".to_string()),
        ],
        body,
    }
}
