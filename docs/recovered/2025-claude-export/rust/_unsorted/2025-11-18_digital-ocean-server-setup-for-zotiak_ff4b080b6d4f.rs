// TIA Token Canister (Pseudo-code)

pub struct TiaToken {
    name: "Tia Token",
    symbol: "TIA",
    decimals: 8,
    total_supply: unlimited, // Mint on demand
    
    // Pricing (stored in canister state)
    usd_price_per_10k: 35.00, // $35 for 10K tokens
    
    // Usage burn rates (tokens per action)
    burn_rates: {
        simple_chat: 50,
        file_analysis: 100,
        image_processing: 200,
        multi_tab_research: 500,
        complex_workflow: 1000,
    }
}

// Payment handler
pub fn purchase_tokens_with_icp(user: Principal, icp_amount: u64) {
    // 1. Get current ICP/USD price from oracle
    let icp_usd_price = get_icp_price(); // e.g., $10/ICP
    
    // 2. Calculate USD value received
    let usd_received = icp_amount * icp_usd_price; // e.g., 3.5 ICP * $10 = $35
    
    // 3. Calculate TIA tokens to mint
    let tokens_per_dollar = 10000 / 35; // 285.71 tokens per $1
    let tia_to_mint = usd_received * tokens_per_dollar;
    
    // 4. Mint and transfer
    mint_tokens(user, tia_to_mint);
}

// Usage handler  
pub fn burn_tokens_for_action(user: Principal, action: Action) {
    let burn_amount = get_burn_rate(action);
    
    // Check balance
    if get_balance(user) >= burn_amount {
        burn_tokens(user, burn_amount);
        allow_action();
    } else {
        notify_low_balance(user);
        prompt_topup();
    }
}
