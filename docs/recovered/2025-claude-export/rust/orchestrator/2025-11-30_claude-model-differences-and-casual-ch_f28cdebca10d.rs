┌──────────────────────────────────────────────────────────────┐
│ SIGNUP FLOW (No AUTH_GATEWAY!)                              │
└──────────────────────────────────────────────────────────────┘

1. User visits kbot.zotiak.ai/signup
2. Clicks "Sign up with Internet Identity"
3. II authenticates → Returns Principal
4. React stores Principal in state
5. User fills form (business name, email, website URL)
6. React calls: KIP_KBOT.create_business(name, email, url)
   └─ KIP_KBOT uses ic_cdk::api::caller() as Principal
   └─ Generates widget_key
   └─ Triggers website scrape
   └─ Returns widget_key
7. React displays widget embed code
8. User copies code to website
9. DONE!

NO session tokens! Principal comes from II!

───────────────────────────────────────────────────────────────

┌──────────────────────────────────────────────────────────────┐
│ CHAT FLOW (Simplified)                                      │
└──────────────────────────────────────────────────────────────┘

1. chat.js calls: KIP_KBOT.get_widget_config(widget_key)
   └─ Returns { config, principal }
2. Customer types message
3. chat.js calls: KIP_KBOT.process_message(widget_key, conv_id, msg)
4. KIP_KBOT:
   ├─ Looks up widget_key → Principal
   ├─ Loads BusinessData
   ├─ orchestrator.rs routes
   ├─ CS OS patterns (FREE!)
   ├─ Cache check
   ├─ Scraped content search
   ├─ Haiku fallback if needed
   └─ Returns response
5. chat.js displays response

SIMPLE! No cross-canister calls!

───────────────────────────────────────────────────────────────

┌──────────────────────────────────────────────────────────────┐
│ ADMIN TESTING FLOW                                          │
└──────────────────────────────────────────────────────────────┘

1. Admin visits /admin/tester
2. Selects business from dropdown
3. React calls: KIP_KBOT.admin_test_bot(business_principal, msg)
4. KIP_KBOT:
   ├─ Verifies caller is admin
   ├─ Loads business by principal
   ├─ Processes message normally
   ├─ Returns response with debug info
   └─ Doesn't affect business stats
5. React shows:
   ├─ Response text
   ├─ Data source (website/cache/haiku)
   ├─ Response time
   └─ Cost

PERFECT for testing!

───────────────────────────────────────────────────────────────

┌──────────────────────────────────────────────────────────────┐
│ STRIPE WEBHOOK FLOW                                         │
└──────────────────────────────────────────────────────────────┘

1. Stripe sends webhook to Cloudflare Worker
2. Worker:
   ├─ Verifies signature
   ├─ Parses event
   └─ Calls KIP_KBOT.update_subscription(principal, ...)
3. KIP_KBOT:
   ├─ Loads BusinessData
   ├─ Updates subscription_status
   └─ Saves to StableBTreeMap
4. Worker returns 200 to Stripe
5. DONE!
