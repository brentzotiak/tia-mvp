// In User Data Canister
struct Payment {
    timestamp: u64,
    amount: f64,           // USD
    stripe_payment_id: String,
    credits_added: u64,
    user_principal: Principal,
    receipt_sent: bool,
}

#[update]
fn log_payment(payment: Payment) -> Result<()> {
    let mut user = get_user(payment.user_principal)?;
    
    // Add to payment history (for taxes)
    user.payment_history.push(payment.clone());
    
    // Add credits
    user.credits_balance += payment.credits_added;
    
    // Save
    save_user(user);
    
    Ok(())
}

#[query]
fn export_tax_report(year: u64) -> Vec<Payment> {
    // Return all payments for tax year
    // Admin can download CSV for accountant
    ALL_USERS.with(|users| {
        users.borrow()
            .values()
            .flat_map(|u| u.payment_history.clone())
            .filter(|p| get_year(p.timestamp) == year)
            .collect()
    })
}
