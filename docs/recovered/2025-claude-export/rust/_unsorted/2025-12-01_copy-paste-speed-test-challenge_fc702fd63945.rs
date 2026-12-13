1. KIP canister needs to call Anthropic:

   #[update]
   async fn call_anthropic(prompt: String) -> String {
       
       // Build HTTP request
       let request = CanisterHttpRequestArgument {
           url: "https://api.anthropic.com/v1/messages",
           method: HttpMethod::POST,
           headers: vec![
               HttpHeader {
                   name: "x-api-key".to_string(),
                   value: ANTHROPIC_KEY.to_string(),
               },
           ],
           body: Some(json_body.into_bytes()),
           max_response_bytes: Some(1_000_000),
       };
       
       // Make HTTPS outcall via Management Canister
       let cycles = 230_949_972_000;  // Cost for HTTPS outcall
       
       let (response,): (CanisterHttpResponsePayload,) = 
           ic_cdk::api::management_canister::http_request::http_request(
               request, 
               cycles
           ).await.unwrap();
       
       // Parse response
       String::from_utf8(response.body).unwrap()
   }

2. ICP Management Canister coordinates HTTP outcall

3. ALL replica nodes in subnet make the request

4. Consensus mechanism ensures all replicas agree on response

5. Response returned to KIP canister

6. KIP processes Anthropic's response
