#[update] process_message(principal, text) → Response
#[query] get_user_settings(principal) → UserSettings
#[query] get_conversations(principal, start, end) → vec Message
#[query] get_user_context(principal) → UserContext
#[update] open_workstation(principal, name) → Result
#[update] create_file(principal, name, type, content) → Result
#[update] upload_file(principal, FileUpload) → Result
#[update] create_event(principal, Event) → Result
#[update] create_reminder(principal, Reminder) → Result
#[query] kg_query(kml_text) → Result
#[update] kg_upsert(node_type, data) → Result
