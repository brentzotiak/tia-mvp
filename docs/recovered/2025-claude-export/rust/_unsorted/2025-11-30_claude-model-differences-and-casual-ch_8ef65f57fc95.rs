impl CustomerServiceOS {
    pub fn load_from_admin_db() -> Self {
        // Called on business creation
        let cs_os_data = ADMIN_DB_CLIENT.get_latest_cs_os().await;
        Self::parse(cs_os_data)
    }
    
    pub fn check_for_updates(&self, current_version: u32) -> bool {
        // Called every 4 hours
        let latest = ADMIN_DB_CLIENT.get_latest_cs_os_version().await;
        latest > current_version
    }
    
    pub fn refresh_cs_os(&mut self) -> Result<()> {
        // Download new CS OS
        let new_cs_os = ADMIN_DB_CLIENT.get_latest_cs_os().await;
        *self = Self::parse(new_cs_os);
        Ok(())
    }
}
