# Run the fleet on subscriptions you already pay for

JubitMind is built so 8–16 coding agents share the **flat monthly plans** on your accounts. This page is the billing and sign-in manual. Copy the commands. Do not paste API keys into the engine room unless you *want* pay-as-you-go charges.

Related: [`START-HERE.md`](START-HERE.md) · [`MACBOOK-FIRST-HUB.md`](MACBOOK-FIRST-HUB.md) · [`HOOKS.md`](HOOKS.md) · [`VIBE-CODER-PLAYBOOK.md`](VIBE-CODER-PLAYBOOK.md) · [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md)

`jubit doctor` and `jubit init` detect two rosters on `PATH`. Nothing in `vibe.toml` stores secrets.

## Your subscriptions stay on your devices

JubitMind cooperates with the plans you already pay for. It is an integration tool. It does not warehouse vendor passwords, proxy logins through a JubitMind server, or copy tokens into git.

- Sign in on the machine that will run the work: MacBook apps for the daily cockpit, `rtx-wsl` CLIs for overnight worktrees, phone apps only to approve a device-auth code.
- Sessions stay in each vendor’s own store: macOS keychain / app data, `~/.codex`, `~/.grok`, `~/.claude`, and the matching phone app.
- Type credentials on **your** hardware. Do not paste tokens into chat, issues, `vibe.toml`, or a cloud helper.
- A remote helper can prepare scripts. It cannot read your Mac keychain or your phone. Complete login later, locally.

Device-auth is the safe bridge for a headless RTX box: the CLI prints a URL and code; you approve it on the Mac or phone that already holds the subscription.

| Roster | Binaries |
| --- | --- |
| Core | `claude`, `codex`, `grok`, `cursor` / `agent`, `agy`, `opencode` |
| Extra (Orca-ecosystem) | `copilot`, `deepseek`, `hermes`, `cline`, `kimi`, `qwen` |

Launch any detected binary with `jubit wt <task> -a <binary>`. Until a dedicated hook adapter exists, the agent (or you) still runs `jubit set working|blocked|ready`.

---

## The one rule that saves money

Subscription CLIs look at environment variables **before** they look at your logged-in plan.

| If this is set | What happens |
| --- | --- |
| `ANTHROPIC_API_KEY` | Claude Code bills Anthropic API rates, even if you are on Pro/Max/Ultra. |
| `OPENAI_API_KEY` / `CODEX_API_KEY` | Codex can leave the ChatGPT plan and bill the API. |
| `XAI_API_KEY` | Grok Build can bill the xAI API instead of your Grok login. |
| `CURSOR_API_KEY` | Cursor Agent CLI can bypass your Cursor subscription session. |

`jubit doctor` and `jubit up` warn whenever any of those five variables is exported. Unset them:

```bash
unset ANTHROPIC_API_KEY OPENAI_API_KEY CODEX_API_KEY XAI_API_KEY CURSOR_API_KEY
```

Remove the same exports from `~/.bashrc`, `~/.zshrc`, `~/.profile`, and any `.env` the agents inherit.

---

## Claude Code (Pro / Max / Ultra)

### Sign in

Interactive (engine room with a browser, or SSH with a pasted URL):

```bash
claude
```

Then `/login` and choose your claude.ai account.

Headless / long-lived token for scripts:

```bash
claude setup-token
```

Copy the printed token and, only if you need it in CI, export:

```bash
export CLAUDE_CODE_OAUTH_TOKEN="the-token-claude-setup-token-printed"
```

That token bills the **subscription**. It lasts about a year. It cannot start Remote Control sessions.

Daily check:

```bash
claude auth status
```

Inside a session, `/status` shows which credential is active.

### Headless one-shot

```bash
claude -p "Summarize the failing test in one sentence."
```

In `-p` mode, if `ANTHROPIC_API_KEY` is present it is **always** used. Unset the key first.

### Remote Control

`claude remote-control` (and the Remote Control UI) needs a **full claude.ai subscription login**. It does **not** work with:

- `ANTHROPIC_API_KEY`
- `claude setup-token` / `CLAUDE_CODE_OAUTH_TOKEN`

If Remote Control says it needs a full-scope login:

```bash
unset CLAUDE_CODE_OAUTH_TOKEN
unset ANTHROPIC_API_KEY
claude auth login
```

Then start Remote Control again.

### Why `ANTHROPIC_API_KEY` and `--bare` break subscription billing

Claude Code credential order (highest wins):

1. Cloud-provider flags (`CLAUDE_CODE_USE_BEDROCK` and friends)
2. `ANTHROPIC_AUTH_TOKEN`
3. `ANTHROPIC_API_KEY`
4. `apiKeyHelper`
5. `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`
6. Other profile credentials
7. Subscription OAuth from `/login`

So an exported API key outranks both the setup-token and `/login`.

`claude --bare` ignores the subscription login **and** ignores `CLAUDE_CODE_OAUTH_TOKEN`. Bare mode wants an API key. Do not use `--bare` for fleet work.

### 5-hour and weekly quota budgeting

Claude plans use rolling windows, not a single daily bucket:

- A **5-hour** window refills through the day.
- A **weekly** cap sits above that. Hitting the weekly cap stops work even if the 5-hour window looks free.

Practical fleet rules:

- Treat Claude as the **review / hard-question** lane, not the bulk coder.
- Pro: 1 concurrent Claude worktree.
- Max: 2 concurrent Claude worktrees.
- Ultra: 3 concurrent Claude worktrees.
- Leave one Claude slot free for a human-steered rescue.
- When a 5-hour window is close, park Claude (`jubit set blocked` is wrong here — just stop launching new Claude worktrees) and let Codex / Grok / Antigravity carry the queue.
- `/usage` inside Claude Code is the source of truth. Check it before you open a fourth Claude session.

Hooks (so the cockpit sees Blocked / Ready):

```bash
jubit init --install-hooks
```

Or copy [`HOOKS.md`](HOOKS.md). Keep `jubit` on PATH.

---

## OpenAI Codex CLI

### Sign in

```bash
codex login
```

Choose **Sign in with ChatGPT**. That uses your ChatGPT Plus or Pro plan.

Headless:

```bash
codex login --device-auth
```

Confirm:

```bash
codex login status
```

Do **not** run `codex login --with-api-key` for fleet work.

### Headless one-shot

```bash
codex exec "Add a unit test for the crop helper. Stay inside src/api."
```

### Hooks

Preferred file: `~/.codex/hooks.json`

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [{ "type": "command", "command": "jubit hook codex Stop" }] }
    ],
    "PermissionRequest": [
      { "hooks": [{ "type": "command", "command": "jubit hook codex PermissionRequest" }] }
    ]
  }
}
```

Legacy notify (JSON arrives as the last argument):

```toml
# ~/.codex/config.toml — keep this key above any [table]
notify = ["jubit", "hook", "codex", "notify"]
```

- `Stop` / `notify` → Ready
- `PermissionRequest` → Blocked

Codex requires you to **trust** new hooks. If a hook does not fire, run `codex`, open `/hooks`, and approve the jubit definition.

### ChatGPT Plus / Pro slot budgets

Codex usage is shared with ChatGPT. Parallel CLI sessions burn the same pool.

- Plus: 2 concurrent Codex worktrees.
- Pro: 4 concurrent Codex worktrees.
- If Codex starts asking you to wait, stop launching new Codex worktrees and move UI work to Grok or Antigravity.

---

## Grok Build

### Sign in

```bash
grok login --device-auth
```

This prints a URL and a code. Open the URL on your phone or Mac, enter the code, wait until the RTX terminal says you are signed in.

Browser machines can use `grok login`.

### Headless one-shot

```bash
grok -p "List the files you would change for the HUD crop."
```

### Hooks

File: `~/.grok/hooks/jubit.json`

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [{ "type": "command", "command": "jubit hook grok Stop" }] }
    ],
    "Notification": [
      { "hooks": [{ "type": "command", "command": "jubit hook grok Notification" }] }
    ]
  }
}
```

- `Stop` → Ready
- `Notification` + `permission_prompt` → Blocked
- `Notification` + `idle_prompt` / `task_complete` → Ready

Project hooks under `.grok/hooks/` need `/hooks-trust` the first time.

Grok is a good **UI lane** default: fast iteration, device-auth works over SSH, hooks match the cockpit.

Budget: 2 concurrent Grok worktrees on a standard plan; 3 if you are not also running a heavy Grok chat on the phone.

---

## Antigravity (`agy`)

### Sign in

```bash
agy login --no-browser
```

Open the printed URL on a device with a browser, paste the code back. Check:

```bash
agy login --status
```

### Headless one-shot

```bash
agy -p "What does this failing test assert?"
```

Headless mode needs a cached login. Authenticate once before you script it.

### Hooks

File: `~/.gemini/config/hooks.json` or workspace `.agents/hooks.json`

```json
{
  "jubit-status": {
    "Stop": [
      { "type": "command", "command": "jubit hook agy Stop" }
    ]
  }
}
```

`Stop` → Ready when `fullyIdle` is true. Do **not** put hooks in `~/.gemini/antigravity-cli/settings.json`.

Antigravity Mobile can watch a session from the phone. Use it as a second screen, not as a replacement for the JubitMind cockpit. The cockpit is the one place that sees **every** agent.

Budget: 2 concurrent `agy` worktrees. Google plan limits move; if `agy` starts refusing, drop to 1 and shift work to Codex.

---

## OpenCode (`@opencode/cli` 2.x)

Install the current CLI, not the old package name:

```bash
npm uninstall -g opencode-ai
npm install -g @opencode/cli
opencode --version
```

### Sign in

OpenCode can reuse:

- ChatGPT Plus / Pro (`opencode auth login` and pick the ChatGPT / OpenAI path your install offers)
- A local Claude Code login already on the machine

Do not export provider API keys into the fleet environment if you want subscription billing.

### Plugin hook

File: `~/.config/opencode/plugins/jubit.js`

```js
export const JubitStatus = async ({ $ }) => ({
  event: async ({ event }) => {
    const ready = event.type === "session.idle" || event.type === "session.execution.succeeded";
    const blocked = event.type === "permission.asked";
    if (ready || blocked) {
      const mapped = blocked ? "permission.asked" : "session.idle";
      const payload = JSON.stringify(event);
      await $`printf '%s\n' ${payload} | jubit hook opencode ${mapped}`;
    }
  },
});
```

- `session.idle` or `session.execution.succeeded` → Ready
- `permission.asked` → Blocked

OpenCode 2.x plugin format changed from 1.x. If the plugin does not load, confirm you installed `@opencode/cli` 2.x and that the file sits in `~/.config/opencode/plugins/`.

Budget: 2 concurrent OpenCode worktrees. Remember they may share the same ChatGPT or Claude pool as Codex / Claude Code. Count them against that pool.

---

## Cursor CLI (`cursor` / `agent`)

Cursor’s current CLI binary is `agent`. Older installs also ship `cursor-agent`. The editor helper may still be named `cursor`. `jubit doctor` looks for `cursor` and `agent`, and for `cursor-agent` when `agent` is missing.

### Sign in

```bash
agent login          # or: cursor-agent login
```

Use the Cursor account session. Do not export `CURSOR_API_KEY` into the fleet environment if you want the subscription pool.

### Headless one-shot

```bash
agent -p "List the files you would change for the HUD crop."
```

Budget: Cursor CLI draws the same plan as the IDE. Count concurrent `agent` worktrees against that plan. Start with 2 slots.

---

## GitHub Copilot CLI (`copilot`)

```bash
copilot
# or: copilot -p "Summarize the failing test."
```

Sign in with the Copilot CLI login flow (`/login` inside the session) or a GitHub token already on the machine. Prefer the interactive login. Do not commit `GH_TOKEN` / `GITHUB_TOKEN` into the repo.

Budget: 2 concurrent Copilot worktrees unless your plan is already busy in the IDE.

---

## DeepSeek CLI (`deepseek`)

```bash
deepseek
```

Sign in with the vendor login or a local config under `~/.deepseek`. Keep keys out of `vibe.toml`. If the CLI bills an API wallet rather than a flat plan, cap it at 1 slot.

---

## Hermes Agent (`hermes`)

```bash
hermes
# first run: hermes setup --portal
```

Config lives in `~/.hermes`. Treat Hermes as an extra review / research lane, not a replacement for Claude’s ops slot.

---

## Cline CLI (`cline`)

```bash
cline
```

Cline asks before edits. That is useful on the ops lane and noisy on a bulk UI lane. Budget: 1 concurrent Cline worktree.

---

## Kimi Code (`kimi`)

```bash
kimi
# then /login inside the session
```

Budget: 2 concurrent Kimi worktrees on a paid membership. Confirm `/login` before launching overnight tmux sessions.

---

## Qwen Code (`qwen`)

```bash
qwen
```

Qwen Code may use a Qwen plan, a local model, or an API key. If you must use a key, keep it in the vendor’s own config, never in `vibe.toml`, and never echo it from `jubit doctor`.

---

## 12–16 slot allocation matrix

Use this as the default office layout. “Slots” here means **simultaneous Working or Blocked worktrees**, which is what `vibe.toml` `max_slots` enforces.

The numbers are conservative on purpose. They keep you under typical simultaneous rate limits. If a vendor raises your plan, add slots in `vibe.toml`, do not launch past the matrix on day one.

### Stack A — 12 slots (Plus + Pro + Grok)

| Lane | Agent | Slots | Why |
| --- | --- | --- | --- |
| backend | Codex (Plus) | 2 | API and server edits |
| ui | Grok | 2 | Screenshot-driven UI |
| ops | Claude (Pro) | 1 | Review, hooks, CI |
| mobile-qa | Antigravity | 2 | Preview and copy |
| docs | OpenCode | 1 | Markdown and scripts |
| spare Codex | Codex | 1 | Overflow backend |
| spare Grok | Grok | 1 | Overflow UI |
| review-2 | Claude | 1 | Second look, only when Pro 5-hour window is healthy |
| spike | Antigravity | 1 | Throwaway experiments |
| **Total** |  | **12** |  |

### Stack B — 16 slots (Max + Pro + Grok + Antigravity)

| Lane | Agent | Slots |
| --- | --- | --- |
| backend | Codex (Pro) | 4 |
| ui | Grok | 3 |
| ops | Claude (Max) | 2 |
| review | Claude (Max) | 1 |
| mobile-qa | Antigravity | 2 |
| docs | OpenCode (ChatGPT) | 2 |
| infra | Codex | 1 |
| spike | Grok | 1 |
| **Total** |  | **16** |

Count OpenCode against ChatGPT if that is how it is signed in. Count a second Claude against the same 5-hour / weekly windows.

### How to encode the matrix

`jubit init` writes a starter `vibe.toml`. For Stack B backend:

```toml
[[lanes]]
name = "backend"
agent = "codex"
paths = ["src", "server", "api"]
max_slots = 4
```

Launch with the lane name:

```bash
jubit wt api-crop --lane backend -a codex
```

If the lane is full, Jubit refuses. That refusal is the rate-limit guardrail.

### Daily quota routine (2 minutes)

1. `jubit doctor` — keys unset, Tailscale up, CLIs present, no worktree collisions, proxy/VPN hints clear.
2. Open Claude `/usage` if any Claude card is Working.
3. `jubit status` — count Blocked + Working per agent.
4. If one vendor is near its cap, stop launching that agent. Do not “just start one more”.

When a card turns Ready, the slot is free. Merge or park the worktree, then launch the next task.
