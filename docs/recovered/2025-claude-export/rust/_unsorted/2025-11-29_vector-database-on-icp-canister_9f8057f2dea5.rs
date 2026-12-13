#[update]
async fn route_query(request: TiaRequest) -> TiaResponse {
    match request.request_type {
        RequestType::TextChat => {
            providers::anthropic::chat(request.content).await
        }
        RequestType::ImageAnalysis | 
        RequestType::VideoAnalysis | 
        RequestType::AudioAnalysis => {
            providers::gemini::analyze(request.content, request.media).await
        }
        RequestType::VoiceOutput => {
            providers::openai::tts(request.content, request.voice).await
        }
        RequestType::WebSearch => {
            providers::brave::search(request.query).await
        }
    }
}
