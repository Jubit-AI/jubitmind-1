# AGENTS.md — lane locking for Vibe Coders

This repo uses **lanes** so 8–16 coding agents can work at the same time without stepping on each other.

1. Read `vibe.toml`. Each `[[lanes]]` entry owns a folder list (`paths`) and a `max_slots` cap.
2. Start work with `jubit wt <task> --lane <lane>`. Jubit refuses a new worktree when that lane is already full.
3. Stay inside your lane folders. Do not edit another lane's paths.
4. Write status with `jubit set working|blocked|ready -m "plain summary"`.
5. When blocked, wait. The human replies from the phone cockpit; your tmux session stays alive.

The 20-second prompt contract:

- **What + Screenshot** — say the change and attach a picture of the current screen.
- **Folder Boundary** — name the lane folders you may touch.
- **Done Gate** — name the check that means "ready to preview".
