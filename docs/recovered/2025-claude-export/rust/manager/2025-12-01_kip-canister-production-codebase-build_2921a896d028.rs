fn check_scrape_freshness(business: &BusinessData) -> bool {
    // Last scrape > 7 days? Refresh
    ic_cdk::api::time() - business.website.last_scrape > 7 * 24 * 60 * 60 * 1_000_000_000
}

// Heartbeat triggers re-scrape for stale content
