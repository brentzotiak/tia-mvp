// kip/src/account_state.rs - NEW FILE

pub struct AccountStateManager {
    pub flags: FlagingSystem,
    pub lockouts: LockoutManager,
    pub balance: BalanceChecker,
}

// 1. FLAGGING SYSTEM
pub enum FlagTier {
    Tier1,  // CSAM, terrorism (instant permanent ban)
    Tier2,  // Harassment, spam (strikes: 1hr → 24hr → 7day → permanent)
    Tier3,  // Rate limit, spam (escalates: warn → 5min → 30min → 2hr → 24hr, resets after 7 clean days)
    Tier4,  // Warnings only (helpful messages)
}

pub fn record_flag(
    principal: Principal,
    violation_type: FlagType,
    tier: FlagTier,
    evidence: String,
) -> Result<AccountState, String>;

// 2. LOCKOUT STACKING
pub fn cancel_subscription_with_stacked_lockout(
    principal: Principal,
) -> Result<CancellationResult, String> {
    // Get existing flag lockout
    let flag_lockout = get_existing_lockout(principal)?;
    
    // Add 48hr cancel lockout
    let cancel_lockout = 48 * 60 * 60 * 1_000_000_000;
    
    // STACK them
    let total = flag_lockout + cancel_lockout;
    
    set_lockout(principal, total);
    Ok(CancellationResult { stacked_lockout: total })
}

// 3. LOW BALANCE PAUSE (NOT lockout!)
pub fn check_balance_and_pause(
    principal: Principal,
) -> Result<BalanceStatus, String> {
    let balance = get_tia_balance(principal);
    let required = calculate_required_for_month(principal);
    
    if balance < required {
        set_account_state(principal, AccountState::Paused);
        return Ok(BalanceStatus::Insufficient { required, current: balance });
    }
    
    Ok(BalanceStatus::Sufficient)
}
