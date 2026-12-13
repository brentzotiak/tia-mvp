PROCESSES RUNNING:

✅ receive_activity_logs(logs)
   ├─ Arrives from KIP (every 4 hours)
   ├─ User activity data
   ├─ Store for admin dashboard
   └─ Index by user/date

✅ receive_analytics(data)
   ├─ Query counts (Gospel vs LLM)
   ├─ Token usage
   ├─ Cost data
   ├─ Feature usage
   └─ Store for reporting

✅ receive_flagged_conversation(violation)
   ├─ Arrives from KIP (when flag triggered)
   ├─ Verbatim conversation (unencrypted!)
   ├─ Violation metadata
   ├─ Store for legal review
   └─ Queue for admin dashboard

✅ #[query] get_flagged_users() → Vec<FlaggedUser>
   ├─ Admin queries
   ├─ Return all flags
   └─ Used by dashboard

✅ #[query] get_user_violations(principal) → FlagHistory
   ├─ Get all violations for user
   ├─ Return complete strike record
   └─ Show escalation level

✅ #[update] admin_manual_ban(principal, reason)
   ├─ Admin bans user permanently
   ├─ Store ban reason
   ├─ Push notification to KIP
   └─ User permanently locked

✅ #[update] admin_reset_escalation(principal)
   ├─ Reduce escalation level
   ├─ Clear lockout
   └─ Log admin action

✅ cleanup_old_flags()
   ├─ Auto-delete flags >6 months old
   ├─ (No new violations during that time)
   └─ Frees space

✅ export_data_for_gdpr(principal) → DataExport
   ├─ All user data (not KIP - that's encrypted)
   ├─ Conversations, logs, analytics
   ├─ Format: JSON
   └─ Return to user
