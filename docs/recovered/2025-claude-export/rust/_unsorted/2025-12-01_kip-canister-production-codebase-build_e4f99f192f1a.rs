// In KIP-KBOT
static ADMIN_PRINCIPAL: Principal = Principal::from_text("your-principal");

fn is_admin() -> bool {
    ic_cdk::api::caller() == ADMIN_PRINCIPAL
}
