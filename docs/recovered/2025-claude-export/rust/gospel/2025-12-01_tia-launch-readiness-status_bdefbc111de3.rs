PROCESSES RUNNING:

✅ store_gospel_version(version_num, gospel_text)
   ├─ Admin uploads new Gospel
   ├─ Version control
   ├─ Keep history
   └─ Ready for deployment

✅ store_skill_wasm(skill_name, wasm_bytes)
   ├─ Workstation WASMs
   ├─ Tool WASMs
   ├─ Small game WASMs
   └─ Version control

✅ #[query] get_latest_gospel() → Option<Gospel>
   ├─ KIP queries (daily)
   ├─ "Any updates?"
   ├─ Return: Version, hash
   └─ KIP downloads if new

✅ #[query] get_skill_updates() → Vec<Update>
   ├─ KIP queries (daily)
   ├─ New skills available?
   ├─ Skill version updates?
   └─ KIP downloads

✅ #[update] deploy_gospel_update(version)
   ├─ Admin initiates rollout
   ├─ A/B testing possible
   ├─ Gradual rollout control
   └─ Success tracking

✅ receive_user_skills(skill)
   ├─ Arrives from KIP (weekly)
   ├─ User-created skills
   ├─ Store for backup
   └─ Share with other users (if allowed)

✅ cleanup_old_versions()
   ├─ Keep last 5 Gospel versions
   ├─ Delete old skills
   └─ Free space
