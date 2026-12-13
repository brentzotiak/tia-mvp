pub struct Analytics;

impl Analytics {
    pub fn track_query(&mut self, business_id: Principal, usage: DataSourceUsage) {
        // Update business analytics cache
        let business = self.get_business_mut(business_id);
        
        business.analytics_cache.messages_this_month += 1;
        business.analytics_cache.total_cost += usage.cost;
        
        match usage.source_type.as_str() {
            "website" => business.analytics_cache.website_queries += 1,
            "haiku" => business.analytics_cache.haiku_calls += 1,
            "sonnet" => business.analytics_cache.sonnet_calls += 1,
            "database" => business.analytics_cache.db_queries_today += 1,
            _ => {}
        }
        
        // Queue for ADMIN-DB sync (every 4 hours)
        self.queue_for_sync(business_id, usage);
    }
}
