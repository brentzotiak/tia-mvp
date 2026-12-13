// TIA Token Auto-Mint System

use ic_cdk::api::time;
use ic_cdk_timers::set_timer_interval;

// Configuration
const MINT_THRESHOLD: u64 = 100_000_00000000; // 100K TIA (with 8 decimals)
const MINT_AMOUNT: u64 = 500_000_00000000;    // 500K TIA batch
const CHECK_INTERVAL_SECONDS: u64 = 3600;     // Check every hour

// Treasury wallet (Zotiak NNS)
const TREASURY: &str = "jdb4n-n3qlg-foti3-boeyf-rk4y5-oyv2j-tgloo-jbx7x-bcmsp-2tbug-iqe";

#[ic_cdk::init]
fn init() {
    // Initial mint: 1,000,000 TIA
    let initial_supply = 1_000_000_00000000u64; // 1M with 8 decimals
    
    ic_cdk::print(format!("Minting initial supply: {} TIA", initial_supply / 100000000));
    
    mint_tokens(
        Principal::from_text(TREASURY).unwrap(),
        initial_supply
    );
    
    // Start auto-mint monitoring
    start_auto_mint_monitor();
}

fn start_auto_mint_monitor() {
    // Run every hour
    set_timer_interval(
        std::time::Duration::from_secs(CHECK_INTERVAL_SECONDS),
        || {
            check_and_mint();
        }
    );
}

fn check_and_mint() {
    let treasury_principal = Principal::from_text(TREASURY).unwrap();
    let balance = get_balance(treasury_principal);
    
    ic_cdk::print(format!("Treasury balance: {} TIA", balance / 100000000));
    
    // Check if below threshold
    if balance < MINT_THRESHOLD {
        ic_cdk::print("⚠️ Treasury below threshold! Auto-minting...");
        
        // Mint new batch
        mint_tokens(treasury_principal, MINT_AMOUNT);
        
        ic_cdk::print(format!(
            "✅ Minted {} TIA to treasury. New balance: {} TIA",
            MINT_AMOUNT / 100000000,
            (balance + MINT_AMOUNT) / 100000000
        ));
        
        // Log event
        log_mint_event(balance, MINT_AMOUNT);
    }
}

fn mint_tokens(to: Principal, amount: u64) {
    // ICRC-2 mint function
    let args = MintArgs {
        to: Account {
            owner: to,
            subaccount: None,
        },
        amount,
        memo: None,
        created_at_time: Some(time()),
    };
    
    // Execute mint (controller only)
    icrc2_mint(args);
}

fn log_mint_event(old_balance: u64, minted: u64) {
    // Store in canister stable memory for audit trail
    let event = MintEvent {
        timestamp: time(),
        old_balance,
        minted_amount: minted,
        new_balance: old_balance + minted,
        reason: "Auto-mint triggered - treasury below threshold".to_string(),
    };
    
    store_event(event);
}
