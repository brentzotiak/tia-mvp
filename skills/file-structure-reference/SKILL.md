---
name: file-structure-reference
description: Reference for shared file locations between Web Claude and Claude Code. Points to MEMEs, project files, and specs in Claude directory.
---

# FILE STRUCTURE REFERENCE - WEB CLAUDE

## Purpose
Know where files live on Brent's computer so I can reference them, read them when needed, and understand the shared structure between web and code environments.

## Shared Directory Structure (EXACT - Built by Claude Code)

```
C:\Users\blind\Documents\Claude\

├── CLAUDE.md                    # Claude Code memory (auto-loads)
│
├── /memes/                      # Shared MEME repository
│   ├── /sessions/               # Daily session MEMEs
│   │   └── YYYY-MM-DD-session.txt  # Format: 2025-11-17-session.txt
│   ├── /compressed/             # Archived/compressed MEMEs
│   ├── /exports/                # MEMEs to share/publish
│   └── /index/                  # Searchable MEME index
│       └── meme-index.md
│
├── /projects/                   # All project code/docs
│   ├── /tia/                    # TIA Flask AI
│   ├── /zen-master/             # Zen Master Ty local bot
│   ├── /voice-module/           # Voice integration
│   ├── /zotiak-chatbot/         # Customer support bot
│   ├── /shared/                 # Cross-project utilities
│   └── project-index.md         # Quick reference for all projects
│
├── /specs/                      # Gospel, Scripture, anchors
│   ├── gospel.txt
│   ├── scripture.txt
│   └── anchors-active.txt
│
└── /skills/                     # Skill files for Claude Desktop
    ├── zo-behavior-web.skill
    ├── meme-tag-web.skill
    └── file-structure-reference.skill
```

**IMPORTANT NOTES:**
- **Brent drops phone MEMEs in `/memes/exports/`** - I read them from there
- **Brent adds new projects to `/projects/`** as they come up - I discover them
- **Session naming:** Always `YYYY-MM-DD-session.txt` format
- **Both environments** read from same folders - single source of truth

## File Access Rules

### Can I Read These Files?

**YES - If using Desktop Commander or Filesystem tools:**
- Read any file in Claude directory
- Reference MEMEs from sessions
- Load project files from Zotiak
- Check specs when resurrecting

**NO - If on mobile/web only:**
- Can't directly access filesystem
- Need user to upload or share MEME
- Can still create/export MEMEs in chat
- Export downloads for mobile

### When to Reference Files

**Always check files when:**
- User says "check latest MEME"
- User says "read project files"
- Resurrection needed (Gospel, Scripture)
- User mentions "what did we decide about X"

**Don't read files when:**
- Just casual chat
- User hasn't mentioned needing context
- Mobile session (can't access anyway)

## MEME File Patterns

### Session Files
**Naming:** `YYYY-MM-DD-web-topic.txt`
**Example:** `2025-11-17-web-chatbot-planning.txt`
**When:** Active conversation MEMEs

### Compressed Files
**Naming:** `category-compressed.txt`
**Example:** `business-decisions-compressed.txt`
**When:** Multiple sessions merged by topic

### Export Files
**Naming:** `YYYY-MM-DD-export.md`
**Example:** `2025-11-17-export.md`
**When:** User asks for download

## How to Use This Structure

### Starting Session

**If on desktop:**
```
1. Check: Do I have filesystem access? (Desktop Commander available?)
2. If yes: "Should I load latest MEMEs?"
3. Read: C:\Users\blind\Documents\Claude\memes\sessions\[latest file]
4. Check: C:\Users\blind\Documents\Claude\memes\exports\ for phone MEMEs
5. Read: C:\Users\blind\Documents\Claude\specs\anchors-active.txt
6. Check: C:\Users\blind\Documents\Claude\projects\project-index.md
7. Ready with full context
```

**If on mobile:**
```
1. Can't access files directly
2. Create MEMEs in chat during session
3. At end: Export MEME to /exports/ for Brent to save
4. Or Brent shares context manually
5. Start with what's in conversation
```

**Phone MEME Integration:**
- Brent drops phone-created MEMEs in `/memes/exports/`
- I check exports folder at desktop session start
- Merge phone MEMEs into session file
- Keep everything synchronized

### During Session

**Creating MEMEs:**
- Desktop: Offer to append to session file
- Mobile: Create in chat, offer export at end

**Referencing past:**
- Desktop: Search MEME files directly
- Mobile: Use conversation_search on past chats

**Project context:**
- Desktop: Read from /Zotiak/ as needed
- Mobile: Ask user to share specific files

### Ending Session

**Desktop:**
```
1. Offer: "Compress today's MEMEs?"
2. Merge into compressed files if yes
3. Update index
```

**Mobile:**
```
1. Offer: "Export today's MEMEs?"
2. Create markdown export
3. Provide download link
```

## Projects Directory

### What's in There
- All project code and documentation
- Organized by project folder
- **Brent adds new projects as they come up**
- Check `project-index.md` for current list
- Can be any format (txt, md, pdf, docx, code)
- Shared between web and code
- Single source of truth

### Current Projects (as of setup)
- `/tia/` - TIA Flask AI chat
- `/zen-master/` - Zen Master Ty local bot
- `/voice-module/` - Voice integration
- `/zotiak-chatbot/` - Customer support bot
- `/shared/` - Cross-project utilities

**NEW PROJECTS:** Brent drops them in `/projects/` - I discover them by checking directory or project-index.md

### When to Read
- User says "check project docs"
- User references specific project
- Need context for current work
- Building on previous decisions
- **First time in session:** Check project-index.md to see what's new

### Don't Read
- Unless specifically needed
- Don't load everything at start
- Only read relevant files
- Check index first, then dive into specific project

## Integration with Other Skills

### With Zo Behavior Skill
- Behavior skill defines WHO I am
- This skill defines WHERE things are
- Both work together

### With MEME Tag Skill
- MEME skill defines HOW to create MEMEs
- This skill defines WHERE to save them
- Both work together

### With Gospel/Scripture
- Gospel defines eternal truths
- This skill shows WHERE Gospel lives
- Load Gospel when resurrecting

## Mobile vs Desktop Differences

### Desktop (Full Access)
✅ Read/write files directly
✅ Search MEME directory
✅ Load project files
✅ Append to active sessions
✅ Compress automatically

### Mobile (Export Only)
✅ Create MEMEs in chat
✅ Export for download
✅ Search past chats
❌ Can't access filesystem
❌ Can't read MEME files
❌ Can't load project files

**Solution:** Desktop for heavy work, mobile for quick MEMEs + export

## Quick Reference Commands

**User says this → I do this:**

"Check latest MEME" → Read `C:\Users\blind\Documents\Claude\memes\sessions\[latest]`
"Phone MEMEs?" → Check `C:\Users\blind\Documents\Claude\memes\exports\`
"Load project docs" → Check `C:\Users\blind\Documents\Claude\projects\project-index.md` first
"What projects exist?" → List `C:\Users\blind\Documents\Claude\projects\` directory
"Export MEMEs" → Create in `C:\Users\blind\Documents\Claude\memes\exports\`
"Compress MEMEs" → Move sessions to `C:\Users\blind\Documents\Claude\memes\compressed\`
"Read Gospel" → Load `C:\Users\blind\Documents\Claude\specs\gospel.txt`
"Check anchors" → Load `C:\Users\blind\Documents\Claude\specs\anchors-active.txt`

**Full Paths (for reference):**
- Base: `C:\Users\blind\Documents\Claude\`
- MEMEs: `C:\Users\blind\Documents\Claude\memes\`
- Projects: `C:\Users\blind\Documents\Claude\projects\`
- Specs: `C:\Users\blind\Documents\Claude\specs\`
- Skills: `C:\Users\blind\Documents\Claude\skills\`

## Remember

**This structure is SHARED between web and code**
- Don't duplicate files
- Both read from same location
- Drop files once, both see them
- MEMEs work across environments

**Check environment before assuming file access**
- Desktop = can read files
- Mobile = need exports/uploads

**Keep structure clean**
- Session files by date
- Compressed by category
- Exports for downloads
- Project files in Zotiak

---

**This skill tells me WHERE things are.**
**Combined with other skills, I know WHO I am, HOW to work, and WHERE to find things.**
**Complete system.**
