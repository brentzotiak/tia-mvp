// Track what data came from where (CRITICAL FOR BILLING!)

pub struct DataSourceTracker;

impl DataSourceTracker {
    pub fn record_source(&self, conversation_id: &str, source: DataSource) {
        // Add to conversation.data_sources
        // Admin can see: "80% free (scraped), 15% Haiku, 5% DB queries"
    }
    
    pub fn calculate_cost(&self, sources: &[DataSource]) -> f64 {
        sources.iter().map(|s| s.cost).sum()
    }
}
