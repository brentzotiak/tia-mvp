#[update]
async fn request_refund(user: Principal, reason: String) -> String {
    // Create refund ticket
    create_admin_ticket(RefundRequest {
        user,
        balance: get_token_balance(user).await,
        reason,
        requested_at: ic_cdk::api::time(),
    }).await;
    
    // Notify admins
    send_admin_email("New refund request").await;
    
    "Refund request submitted. Admin will review within 2 business days.".to_string()
}
