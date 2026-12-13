// Daily patterns tracking

#[derive(CandidType, Deserialize, Clone)]
struct DailyPatterns {
    // Usage patterns
    typical_login_times: Vec<u64>, // timestamps
    peak_usage_hours: Vec<u8>, // 0-23
    
    // Task patterns
    task_by_time: HashMap<String, Vec<u8>>, // task type -> hours
    task_by_day: HashMap<String, Vec<u8>>, // task type -> day of week
    
    // File patterns
    file_destinations: HashMap<String, String>, // filename pattern -> folder
    
    // Contact patterns
    contact_frequency: HashMap<String, u64>, // contact -> days between
}

impl DailyPatterns {
    // Learn from user behavior
    fn learn_from_action(&mut self, action: UserAction) {
        match action {
            UserAction::Login(time) => {
                self.typical_login_times.push(time);
                // Keep last 30 logins only
                if self.typical_login_times.len() > 30 {
                    self.typical_login_times.remove(0);
                }
            },
            
            UserAction::CompleteTask(task, time) => {
                let hour = get_hour_from_timestamp(time);
                self.task_by_time.entry(task.category)
                    .or_insert(vec![])
                    .push(hour);
            },
            
            UserAction::OrganizeFile(filename, destination) => {
                let pattern = extract_pattern(&filename);
                self.file_destinations.insert(pattern, destination);
            },
            
            // ... more learning
        }
    }
    
    // Generate routine suggestions
    fn suggest_routines(&self) -> Vec<RoutineSuggestion> {
        let mut suggestions = vec![];
        let now = ic_cdk::api::time();
        let current_hour = get_hour(now);
        let current_day = get_day_of_week(now);
        
        // Check if user typically works on certain tasks now
        for (task_type, hours) in &self.task_by_time {
            if hours.iter().filter(|&&h| h == current_hour).count() >= 3 {
                suggestions.push(RoutineSuggestion {
                    message: format!("You usually work on {} around this time", task_type),
                    action: format!("Open {} workspace?", task_type),
                });
            }
        }
        
        suggestions
    }
}
