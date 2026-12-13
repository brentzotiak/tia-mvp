pinkroom.app/                → Landing page
pinkroom.app/room            → Main experience (wallet connected)
pinkroom.app/admin/{secret}  → Your admin (specific principal ID only)

# In Rust canister:
#[query]
fn admin_stats() -> AdminStats {
    let caller = ic_cdk::caller();
    if caller != ADMIN_PRINCIPAL {
        ic_cdk::trap("Not authorized");
    }
    // Return stats
}
