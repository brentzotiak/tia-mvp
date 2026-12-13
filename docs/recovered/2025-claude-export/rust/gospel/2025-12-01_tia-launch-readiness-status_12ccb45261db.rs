PROCESSES RUNNING:

✅ receive_old_conversations(data)
   ├─ Arrives from KIP (every 4 hours)
   ├─ Data >2 days old from heap
   ├─ Store in persistent storage
   └─ Make searchable

✅ receive_files(file, principal)
   ├─ Arrives from KIP (triggered at upload)
   ├─ Files >10 MB
   ├─ Organize by principal
   ├─ 5 GB quota enforcement
   └─ Store permanently

✅ #[query] search_conversations(principal, query) → Vec
   ├─ Full-text search
   ├─ Date range filtering
   └─ Return results to KIP

✅ #[query] list_files(principal) → Vec
   ├─ Get all files for user
   ├─ Include metadata (size, date, type)
   └─ Return file list

✅ #[update] get_file(principal, file_id) → blob
   ├─ Retrieve file content
   ├─ Stream if large
   └─ Return to KIP

✅ cleanup_old_data()
   ├─ Delete conversations >1 year
   ├─ Respect legal holds
   └─ Free space
