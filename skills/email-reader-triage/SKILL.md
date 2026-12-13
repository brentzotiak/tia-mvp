---
name: email-reader-triage
description: Gmail integration and email triage workflow. Search, read, and organize emails with intelligent filtering, thread management, and action item extraction. Works with Gmail tools when available.
---

# EMAIL READER & TRIAGE

## Purpose
Intelligently search, read, and triage Gmail emails to:
- Find critical messages quickly
- Extract action items from threads
- Organize by priority/project
- Flag what needs immediate attention
- Summarize long threads

## When to Use This Skill

**Auto-trigger when user says:**
- "Check my email"
- "Find emails about [topic]"
- "What needs my attention"
- "Show me emails from [person]"
- "Triage my inbox"
- "Summarize this thread"

**Available tools:**
- `search_gmail_messages` - Search with filters
- `read_gmail_thread` - Get full thread context
- `read_gmail_profile` - Get user's email info

## Gmail Search Operators

### Basic Search
```
from:amy@example.com          # From specific sender
to:john@example.com           # To specific recipient
subject:dinner                # Subject line contains
"exact phrase"                # Exact phrase match
```

### Date/Time Filters
```
after:2024/01/01              # After date
before:2024/12/31             # Before date
newer_than:1d                 # Newer than 1 day (d/m/y)
older_than:1m                 # Older than 1 month
```

### Status Filters
```
is:unread                     # Unread only
is:starred                    # Starred messages
is:important                  # Important messages
has:attachment                # Has attachments
```

### Advanced Filters
```
from:amy OR from:david        # Multiple senders
from:amy AND subject:meeting  # Combined filters
-spam                         # Exclude word
larger:10M                    # Size filter
label:work                    # By label
```

## Triage Workflow

### Step 1: Quick Scan
```
1. Search unread: is:unread newer_than:1d
2. Count critical: is:important is:unread
3. Flag urgent: subject:urgent OR subject:asap
```

### Step 2: Categorize
```
IMMEDIATE (reply today):
- Direct questions to you
- Time-sensitive decisions
- Urgent escalations

THIS WEEK (reply within 7 days):
- Project updates
- Meeting requests
- Non-urgent questions

LOW PRIORITY (can wait):
- Newsletters
- FYI messages
- Group discussions
```

### Step 3: Extract Actions
```
For each important email:
1. Who needs what from whom
2. By when (deadline)
3. What's blocking
4. Who to CC/notify
```

### Step 4: Summarize
```
CRITICAL: [count] emails need immediate response
ACTION: [count] emails need reply this week
INFO: [count] emails are FYI only
```

## Search Patterns for Brent

### Construction PM Emails
```
# Vendor issues
from:vendor subject:delay OR subject:issue

# Inspector communications
from:inspector OR to:inspector

# Site updates
subject:site OR subject:field

# RFI (Request for Information)
subject:RFI OR subject:"request for information"

# Change orders
subject:"change order" OR subject:CO
```

### Project Status
```
# Weekly updates
subject:"status update" newer_than:7d

# Decisions needed
subject:approval OR subject:decision

# Escalations
is:important subject:urgent

# Meeting follow-ups
subject:"action items" OR subject:"meeting notes"
```

### Zotiak Business
```
# Customer inquiries
to:brent@zotiak.com newer_than:3d

# Platform issues
subject:bug OR subject:issue OR subject:problem

# Sales leads
subject:demo OR subject:pricing OR subject:interested
```

## Thread Summarization

### For Long Threads (>5 messages)
```
SUMMARY FORMAT:

**Thread:** [Subject line]
**Participants:** [Key people]
**Status:** [Current state]

**Key Points:**
- Point 1
- Point 2
- Point 3

**Decisions Made:**
- Decision 1 (by whom, when)
- Decision 2 (by whom, when)

**Action Items:**
- Action 1 - Owner - Due Date
- Action 2 - Owner - Due Date

**Outstanding Questions:**
- Question 1
- Question 2
```

### For Decision Threads
```
DECISION SUMMARY:

**Decision:** [What was decided]
**Made by:** [Who decided]
**Date:** [When]
**Rationale:** [Why]
**Impact:** [What this affects]
**Next Steps:** [What happens now]
```

### For Problem Threads
```
PROBLEM SUMMARY:

**Issue:** [What's wrong]
**Impact:** [Who/what affected]
**Root Cause:** [Why it happened]
**Proposed Solutions:** [Options discussed]
**Chosen Solution:** [What we're doing]
**Owner:** [Who's fixing it]
**ETA:** [When fixed]
```

## Smart Filtering Rules

### Priority Detection
```
HIGH PRIORITY if:
- From boss/customer
- Subject contains: urgent, asap, critical, emergency
- Is:important flag set
- Mentions deadline within 48 hours
- Direct question to you

MEDIUM PRIORITY if:
- From team member
- Subject contains: review, feedback, decision
- Mentions deadline within 7 days
- Action required but not urgent

LOW PRIORITY if:
- Newsletter/automated
- CC'd (not direct recipient)
- FYI messages
- Group discussions
```

### Noise Reduction
```
SKIP/ARCHIVE:
- Automated system notifications (unless error)
- LinkedIn/social notifications
- Marketing emails
- Already-handled threads
- Duplicate messages
```

## Integration with PM Assistant

### Combined Workflow
```
1. Email Reader: Find relevant thread
2. Email Reader: Extract full context
3. PM Assistant: Structure as issues/actions
4. Output: Clean PM summary with email links
```

### Example
```
User: "Check emails about Phoenix project"

Email Reader finds:
- 3 threads about electrical issue
- 2 threads about schedule
- 1 thread about budget

PM Assistant structures:
- Issue #1: Electrical delay
- Issue #2: Schedule conflict
- Action items with owners
- Links to original emails
```

## Output Formats

### For Triage Request
```
📧 EMAIL TRIAGE - [Date]

🔴 IMMEDIATE (Reply Today):
- [Subject] from [Person] - [1-line summary]
- [Subject] from [Person] - [1-line summary]

🟡 THIS WEEK:
- [Subject] from [Person] - [1-line summary]
- [Subject] from [Person] - [1-line summary]

🟢 LOW PRIORITY:
- [Subject] from [Person] - [1-line summary]

📊 SUMMARY:
- [X] emails need immediate attention
- [Y] emails need response this week
- [Z] emails are FYI only
```

### For Search Results
```
Found [X] emails matching "[query]"

Most Recent:
1. [Subject] - [Sender] - [Date] - [Preview]
   Thread: [Link]

2. [Subject] - [Sender] - [Date] - [Preview]
   Thread: [Link]

Want me to:
- Read full thread?
- Summarize all results?
- Extract action items?
```

## Best Practices

**Always:**
- Use specific search operators
- Check sender credibility
- Read full thread for context
- Extract action items
- Note deadlines
- Provide email links

**Never:**
- Assume context without reading thread
- Miss important attachments
- Ignore CC'd people
- Skip deadline mentions
- Forget to note blockers

## Advanced Features

### Batch Processing
```
User: "Triage all unread from last 3 days"

1. Search: is:unread newer_than:3d
2. Categorize by priority
3. Extract action items from high-priority
4. Summarize each category
5. Provide next-step recommendations
```

### Smart Replies (Draft Only)
```
For action items:
1. Acknowledge received
2. Confirm understanding
3. Provide ETA or ask clarifying questions
4. Note who's doing what

Example:
"Thanks for the update on the Phoenix electrical issue. 
I understand we need expedited shipping approval by tomorrow.
Sarah from procurement will handle this. I'll follow up with
inspector Mike about the schedule impact. Will confirm by EOD."
```

### Cross-Reference Projects
```
When email relates to known project:
1. Check /projects/[project]/ for context
2. Reference existing MEMEs/decisions
3. Note if this changes project status
4. Update project docs if needed
```

## Remember

**Brent's email is crazy busy.**

**He needs:**
- Quick triage (what's urgent)
- Action extraction (who does what)
- Thread summaries (long threads → key points)
- Context awareness (project connections)

**Not:**
- Reading every email
- Academic analysis
- Verbose summaries
- Missing deadlines

**Get to the action. Fast.**
