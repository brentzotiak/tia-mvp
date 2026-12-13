pub struct Task {
    task_id: String,
    title: String,               // "Review warehouse contract"
    due_date: Option<u64>,       // Friday
    priority: Priority,          // High
    status: TaskStatus,          // Todo
    project_id: Option<String>,  // "warehouse-2025"
    source: TaskSource,          // From conversation or manual
    dependencies: Vec<String>,   // Other tasks that must complete first
    reminders: Vec<String>,      // Linked reminders
}

Stored in: KIPData.tasks
Retrieved via: kip.get_tasks(filter, sort)
