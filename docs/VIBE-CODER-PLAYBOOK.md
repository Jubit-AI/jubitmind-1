# Vibe Coder playbook — the office manager OS

You are not the typist. You are the office manager. The agents type. You decide, unblock, and accept work.

This page is the daily operating system. Setup lives in [`START-HERE.md`](START-HERE.md). The MacBook-first hub lives in [`MACBOOK-FIRST-HUB.md`](MACBOOK-FIRST-HUB.md). Billing lives in [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md).

---

## The hardware office

Walk through the office in your head:

| Desk | Device | Job |
| --- | --- | --- |
| Daily cockpit | MacBook | 100% of coding UI, diffs, taste checks, agent steering. |
| Engine room + vault | Windows RTX PC + Ubuntu | Headless. Heavy worktrees, CUDA, Blender, Playwright, big files. |
| Radar | iPad mini | Cockpit stays open. Glance, do not hover. |
| Voice commander | iPhone A | ntfy → Peek Logs → dictate → Send. |
| Live QA | iPhone B | Safari previews only. |
| Spare key | GL.iNet Comet | See the PC screen when SSH is not enough. |

Tailscale is the hallway. If a device is not on the tailnet, it is not in the office.

---

## One Agent = One Worktree = One Lane

Never put two agents in one folder. Never let one agent wander across lanes.

1. `vibe.toml` names the lanes, the folders each lane owns, and `max_slots`.
2. `AGENTS.md` tells every agent to stay inside those folders and to self-report with `jubit set`.
3. `jubit wt <task> --lane <lane> -a <agent>` creates `wt-<task>` next to the repo, writes `.vibe/status.json`, and starts tmux session `jubit-<task>`.

Starter lanes from `jubit init`:

| Lane | Default agent | Folders | Slots |
| --- | --- | --- | --- |
| backend | codex | `src`, `server`, `api` | 2 |
| ui | grok | `src/ui`, `app`, `web` | 2 |
| ops | claude | `scripts`, `infra`, `.github` | 1 |

Edit the folder lists so they match *your* repo. A lane with the wrong paths is how agents overwrite each other.

Self-report contract (also in `AGENTS.md`):

```bash
jubit set working -m "Cropping the HUD to the screenshot"
jubit set blocked -m "Need a photo of the current HUD"
jubit set ready -m "HUD matches the screenshot" --preview http://127.0.0.1:3000
```

Hooks do this automatically when they are installed. Agents should still call `jubit set` if a hook is missing.

---

## Ignore Working. Only react to Blocked and Ready.

The cockpit is sorted for this discipline:

1. **Needs You (Blocked)** — answer now.
2. **Ready to Preview** — open the preview, then accept or send back.
3. **Working** — ignore. Watching a Working card does not make it finish.

If you catch yourself reading Working logs for fun, close the card. Peek Logs is for Blocked (why is it stuck?) and Ready (what did it actually do?).

A healthy hour looks like: long quiet stretches, then a 10-second reply, then quiet again.

---

## The 20-second mobile prompt formula

Every task you dictate or paste should fit in 20 seconds and three beats:

1. **What + Screenshot** — the change, plus a picture of now.
2. **Folder Boundary** — which lane folders the agent may touch.
3. **Done Gate** — the check that means Ready.

Template:

```
<What, one sentence>. Screenshot attached.
Folder boundary: <lane paths> only.
Done gate: <visible check>. Then run:
jubit set ready -m "<plain summary>" --preview <url>
```

If you cannot attach a screenshot from the phone, describe the current screen in one sentence and send the photo from iPhone B when you can.

---

## Five copy-paste prompts

### 1. UI button (Grok, ui lane)

```
Make the primary button match the attached screenshot: blue fill, white label "Save", 44px tall, 12px radius.
Folder boundary: src/ui and app only.
Done gate: iPhone B Safari at the preview URL shows that button. Then run:
jubit set ready -m "Save button matches screenshot" --preview http://127.0.0.1:3000
```

### 2. API crop endpoint (Codex, backend lane)

```
Add POST /api/crop that accepts {x,y,w,h} and returns the cropped PNG. Screenshot of the current 404 attached.
Folder boundary: src/api and server only. Do not edit src/ui.
Done gate: curl -s -X POST http://127.0.0.1:3000/api/crop with a sample body returns 200 and image/png. Then run:
jubit set ready -m "crop endpoint returns PNG" --preview http://127.0.0.1:3000
```

### 3. Blocked permission (any agent)

The agent asked: “Allow bash to run npm test?” Peek Logs shows `npm test` inside the ui lane.

```
Yes, run npm test. Stay inside src/ui and app. If a test fails, jubit set blocked with the failing test name.
```

### 4. Ops workflow (Claude, ops lane)

```
Add a GitHub Actions job that runs cargo fmt --check, cargo clippy --all-targets -- -D warnings, and cargo test.
Folder boundary: .github and scripts only.
Done gate: the workflow file exists and the three commands are present. Then run:
jubit set ready -m "CI workflow added" --preview http://127.0.0.1:3000
```

### 5. Ready but wrong (send back)

You opened the preview on iPhone B. The button is blue but 32px tall.

```
The button is blue, but it is still 32px tall. Make it 44px. Do not change the color.
Folder boundary: src/ui and app only.
Done gate: preview shows 44px height. Then jubit set ready again.
```

---

## Daily loop

Morning, engine room:

```bash
jubit doctor
jubit up
tailscale serve --bg 7878
jubit status
```

Launch only what the slot matrix allows:

```bash
jubit wt backend -a codex --lane backend
jubit wt ui -a grok --lane ui
jubit wt review -a claude --lane ops
```

During the day:

- Phone A handles Blocked.
- Phone B handles Ready previews.
- Mac merges Ready work that passed QA.
- iPad stays on the radar.

Evening:

```bash
jubit status
tmux ls
```

Ready worktrees can be merged and removed. Working worktrees stay in tmux overnight if the PC stays awake.

---

## What “done” means

A task is done when all four are true:

1. The agent ran `jubit set ready` (or a hook marked Ready).
2. The preview matches the screenshot / Done Gate.
3. The diff stays inside the lane folders.
4. You merged or explicitly parked the worktree.

A task is **not** done because the agent wrote a long summary. Open the preview.

---

## Phrases that keep the office calm

- To an agent: “Stay in the ui lane. I attached the screenshot. Done means the button is 44px.”
- To yourself: “Working is not my job. Blocked and Ready are.”
- To a helper AI: “Give me the next single command. Do not start a second Tailscale.”

That is the whole operating system.
