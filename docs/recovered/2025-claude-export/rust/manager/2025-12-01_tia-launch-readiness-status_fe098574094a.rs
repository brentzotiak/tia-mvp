// GATEKEEPER functions (2-5ms, local, NO inter-canister calls)

pub fn check_if_flagged(principal: Principal) -> Result<(), FlagError> {
    // ✅ LOCAL, INSTANT
    // Check escalation reset → local
    // Check manual ban → call ADMIN_DB (ONCE per session cache)
    // Check lockout timeout → call ADMIN_DB (ONCE per session cache)
}

pub fn record_flag(...) {
    // ✅ FAST TRIGGER
    // Export to ADMIN_DB (async, doesn't block response)
    // Return immediately
}

pub fn check_and_reset_escalation(principal) {
    // ✅ LOCAL, called when check_if_flagged() runs
    // Updates local cached flag status
}
