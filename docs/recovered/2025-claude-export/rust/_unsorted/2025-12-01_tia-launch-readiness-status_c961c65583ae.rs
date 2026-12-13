#[ic_cdk::query]
fn http_request(req: HttpRequest) -> HttpResponse {
    // 1. Extract path from URL
    let path = req.url
        .trim_start_matches('/')
        .split('?')
        .next()
        .unwrap_or("");
    
    // 2. Match against file paths
    match path {
        "index.html" | "" => {
            // Serve React app root
        },
        "app.js" => {
            // Serve bundled React app
        },
        path if path.starts_with("assets/") => {
            // Serve other assets
        },
        _ => {
            // 404 Not Found
        }
    }
}
