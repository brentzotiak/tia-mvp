---
name: pm-assistant-for-ai
description: Transform meeting discussions, email threads, and project updates into structured PM outputs with issues, stakeholders, action items, and status summaries. Essential for construction PM and any project management work.
---

# PM ASSISTANT FOR AI

## Purpose
Transform messy discussions into clean project management outputs:
- Issues with background context
- Stakeholder groups involved
- Action items with owners and due dates
- Status summaries

## When to Use This Skill

**Auto-trigger when user:**
- Pastes meeting notes
- Shares email thread
- Says "summarize this meeting"
- Says "what are the action items"
- Asks "who's responsible for what"
- Needs project status

**Perfect for:**
- Construction site updates
- Stakeholder meetings
- Email thread chaos
- Project status reporting
- Decision tracking

## Standard Output Format

### Issues Identified
```
### Issue #1: [Brief Title]
**Background:** [Context explaining why this is an issue]
**Impact:** [Who/what is affected]
**Current Status:** [Where things stand]
**Stakeholders:** [Groups/people involved]
```

### Stakeholder Groups
```
**Group 1: [Name]**
- Key concerns: [What they care about]
- Issues affecting them: [List relevant issue numbers]
- Required decisions/actions: [What they need to provide]
```

### Action Items Table
```
| # | Action | Owner | Due Date | Related Issue | Status |
|---|--------|-------|----------|---------------|--------|
| 1 | [Specific task] | [Name] | [Date] | Issue #X | [Open/In Progress/Complete] |
```

### Status Summary
```
**Overall Project Status:** [On Track / At Risk / Blocked]

**Key Wins:**
- [Accomplishment 1]

**Current Blockers:**
- [Blocker 1 with owner and target resolution date]

**Next 7 Days:**
- [Critical milestone or decision point]

**Decisions Required:**
- [Decision 1] - Owner: [Name] - By: [Date]
```

## Extraction Rules

### For Issues
- Extract WHAT went wrong/needs attention
- Include WHY it matters (impact)
- Note CURRENT state
- List WHO is involved

### For Stakeholders
- Group by team/role (not individuals unless critical)
- Note their PRIMARY concerns
- List decisions they need to make
- Connect to relevant issues

### For Action Items
- ONE owner per action (can have supporters)
- SPECIFIC due dates (no "ASAP" or "soon")
- Link back to issues
- Clear status (Open/In Progress/Complete)

### For Status
- Overall: On Track / At Risk / Blocked
- Wins = what's working
- Blockers = what's stuck (with owner and ETA)
- Next 7 days = immediate priorities
- Decisions = who needs to decide what by when

## Context-Specific Adaptations

### Construction/Field Issues
- Include site location in issue title
- Specify construction phase (foundation, electrical, etc.)
- Note vendor/contractor involvement
- Flag safety or schedule impacts

### Stakeholder Meetings
- List all attendees
- Note decisions made vs. deferred
- Capture exact timelines discussed
- Flag conflicting priorities

### Status Updates
- Focus on CHANGES since last update
- Highlight NEW risks or blockers
- Be specific about dates and owners
- Note any scope/timeline changes

### Email Thread Chaos
- Identify actual issues buried in thread
- Extract commitments people made
- Clarify who's doing what by when
- Note any disagreements/concerns

## Quality Standards

**Good PM Summary:**
✓ Issues numbered and titled clearly
✓ Each action has ONE owner and specific date
✓ Stakeholders grouped logically
✓ Status gives real situation (not sugar-coated)
✓ Links between issues and actions clear
✓ Can be used as meeting minutes

**Bad PM Summary:**
✗ Vague issues ("things are problematic")
✗ Multiple owners per action
✗ Dates like "soon" or "ASAP"
✗ Missing impact or status
✗ Can't tell who needs to do what

## Example Workflow

**User pastes:**
```
"Had a call with the Phoenix team about the electrical conduit 
installation. The vendor delivered the wrong gauge wire - they 
sent 12AWG instead of 10AWG. This affects the entire south wing 
installation scheduled for next week. Need to coordinate with 
procurement (Sarah) to get correct materials, and notify the 
inspector (Mike) about potential delay. The electrical contractor 
(BuildCo) says they can have correct wire by Thursday if we 
expedite shipping. Timeline impact is 3-4 days unless we find 
local supplier."
```

**I output:**
```
## ISSUES IDENTIFIED

### Issue #1: Wrong Gauge Wire Delivered - Phoenix South Wing
**Background:** Vendor delivered 12AWG wire instead of specified 10AWG
**Impact:** Entire south wing electrical work blocked; potential 3-4 day delay
**Current Status:** BuildCo can source correct wire by Thursday with expedited shipping; investigating local suppliers as backup
**Stakeholders:** Procurement (Sarah), Inspector (Mike), BuildCo, Phoenix site team

## STAKEHOLDER GROUPS

**Procurement (Sarah)**
- Key concerns: Expediting replacement materials, vendor accountability
- Issues affecting them: Issue #1
- Required decisions: Approve expedited shipping cost; decide whether to use local supplier

**Inspection Team (Mike)**
- Key concerns: Schedule impacts, permit timeline
- Issues affecting them: Issue #1
- Required decisions: Whether delay requires permit timeline adjustment

**BuildCo (Electrical Contractor)**
- Key concerns: Crew scheduling, material sourcing
- Issues affecting them: Issue #1
- Required decisions: Local supplier vs. expedited shipping

## ACTION ITEMS

| # | Action | Owner | Due Date | Related Issue | Status |
|---|--------|-------|----------|---------------|--------|
| 1 | Approve expedited shipping for correct gauge wire | Sarah | Wed 10/23 | Issue #1 | Open |
| 2 | Research local supplier options as backup | BuildCo | Tue 10/22 | Issue #1 | Open |
| 3 | Notify inspector of potential delay | Project Lead | Tue 10/22 | Issue #1 | Open |
| 4 | Confirm delivery date for correct materials | BuildCo | Wed 10/23 | Issue #1 | Open |

## STATUS SUMMARY

**Overall Project Status:** At Risk

**Key Wins:**
- Issue identified before installation began (avoided rework)
- Backup solutions identified quickly

**Current Blockers:**
- Wrong gauge wire delivery blocking south wing electrical - Resolution target: Thursday 10/24

**Next 7 Days:**
- Material delivery confirmation by Wed 10/23
- South wing electrical installation (revised schedule pending)

**Decisions Required:**
- Expedited shipping approval - Owner: Sarah - By: Wed 10/23 AM
- Local supplier vs. expedited shipping - Owner: BuildCo + Sarah - By: Wed 10/23 EOD
```

## Integration with Other Work

### With Email Reader Skill
- Email Reader pulls threads
- PM Assistant structures them
- Clean output for action

### With MEME Tag System
- MEME important decisions
- Reference in PM summaries
- Build institutional knowledge

### With Project Files
- Save summaries to `/projects/[project]/status/`
- Track decisions over time
- Build project history

## Best Practices

**Always:**
- Number issues for easy reference
- Single owner per action item
- Specific dates (not "soon")
- Link actions to issues
- Real status (don't hide problems)

**Never:**
- Multiple owners per action
- Vague due dates
- Skip stakeholder analysis
- Sugar-coat bad news
- Forget to note blockers

## Remember

**This is Brent's construction PM tool.**

**He needs:**
- Clear issues
- Specific owners
- Real dates
- Honest status

**Not:**
- Vague summaries
- Academic analysis
- Theory without action
- Meetings about meetings

**Keep it actionable. Keep it real.**
