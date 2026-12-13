pub struct TokenConfig {
    // Token Info
    pub name: String = "Tia Token",
    pub symbol: String = "TIA",
    pub decimals: u8 = 2, // Only 2 decimals (e.g., 1.50 TIA)
    pub fee: u64 = 100, // 0.01 TIA transfer fee
    
    // Initial Supply
    pub initial_mint: u64 = 1_000_000_00, // 1M TIA (2 decimals)
    
    // Pricing (1 TIA ≈ 1 day)
    pub price_per_token_usd: f64 = 1.17, // ~$1.17 per token
    pub tokens_per_month: u64 = 30, // 30 TIA = 1 month average
    
    // Burn Rates (per action type)
    pub burn_rates: BurnRates {
        simple_chat: 5,      // 0.05 TIA
        file_operation: 8,   // 0.08 TIA
        image_process: 12,   // 0.12 TIA
        research_tab: 15,    // 0.15 TIA
        complex_workflow: 80, // 0.80 TIA
    },
    
    // Auto-Mint
    pub auto_mint_enabled: bool = true,
    pub mint_threshold: u64 = 10_000_00, // 10K TIA
    pub mint_batch_size: u64 = 50_000_00, // 50K TIA
    
    // Treasury
    pub treasury_principal: Principal = Principal::from_text(
        "jdb4n-n3qlg-foti3-boeyf-rk4y5-oyv2j-tgloo-jbx7x-bcmsp-2tbug-iqe"
    ).unwrap(),
}
