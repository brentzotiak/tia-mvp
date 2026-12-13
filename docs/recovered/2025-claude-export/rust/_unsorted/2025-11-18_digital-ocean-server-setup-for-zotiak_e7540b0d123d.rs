// Instead of Flask Python:
@app.route('/chat', methods=['POST'])
def chat():
    message = request.json['message']
    response = anthropic.messages.create(...)
    return jsonify(response)

// You write Rust:
#[update]
async fn chat(message: String) -> Result<String, String> {
    let response = http_request_to_anthropic(message).await?;
    Ok(response)
}
