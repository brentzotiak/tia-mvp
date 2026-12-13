// Their retry pattern
for attempt in 0..3 {
    match ic_cdk::call(canister_id, "method", ()).await {
        Ok((data,)) => return Ok(data),
        Err(_) if attempt < 2 => continue,
        Err((code, msg)) => return Err(format!("Failed: {:?}", code))
    }
}
