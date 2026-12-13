1. User types: https://tia.icp0.io

2. DNS resolves to ICP Boundary Node (HTTP Gateway)

3. HTTP Gateway receives standard HTTP request:
   GET / HTTP/1.1
   Host: tia.icp0.io

4. Gateway translates to Candid ICP API call:
   - Looks up canister ID from tia.icp0.io
   - Calls canister's http_request() method
   - Encodes request as Candid

5. Gateway routes to correct subnet/replica nodes

6. FRONTEND canister executes http_request():

   #[query]
   fn http_request(req: HttpRequest) -> HttpResponse {
       HttpResponse {
           status_code: 200,
           headers: vec![
               ("Content-Type".to_string(), "text/html".to_string())
           ],
           body: include_bytes!("index.html").to_vec(),
       }
   }

7. Gateway translates Candid response → HTTP:
   HTTP/1.1 200 OK
   Content-Type: text/html
   
   <html>...</html>

8. Browser receives standard HTTP response!
