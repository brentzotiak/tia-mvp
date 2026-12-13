// Rust canister can ALSO serve HTTP directly
#[query]
fn http_request(req: HttpRequest) -> HttpResponse {
    // Handle routing like Flask does
    // Serve responses
}
