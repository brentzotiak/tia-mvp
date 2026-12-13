// TIA Token Deployment Config

pub struct TokenConfig {
    // Token Info
    pub name: String = "Tia Token",
    pub symbol: String = "TIA",
    pub decimals: u8 = 8,
    pub fee: u64 = 10000, // 0.0001 TIA transfer fee
    
    // Initial Supply
    pub initial_mint: u64 = 1_000_000_00000000, // 1M TIA
    
    // Auto-Mint Settings
    pub auto_mint_enabled: bool = true,
    pub mint_threshold: u64 = 100_000_00000000, // 100K TIA
    pub mint_batch_size: u64 = 500_000_00000000, // 500K TIA
    pub check_interval_seconds: u64 = 3600, // 1 hour
    
    // Treasury
    pub treasury_principal: Principal = Principal::from_text(
        "jdb4n-n3qlg-foti3-boeyf-rk4y5-oyv2j-tgloo-jbx7x-bcmsp-2tbug-iqe"
    ).unwrap(),
    
    // Pricing (for reference, not on-chain)
    pub price_per_10k: f64 = 35.00, // $35 USD
    pub margin_percent: f64 = 60.0,
}
