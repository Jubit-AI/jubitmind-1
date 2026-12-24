# Hook configs / 钩子配置

`jubit hook` reads JSON on stdin. Empty stdin is fine. Codex `notify` may also pass JSON as the last argument.

把下面配置复制到对应文件。`jubit` 需要已经在 `PATH` 里。

Replace `jubit` with the full path if a GUI app cannot see your shell PATH.

---

## Claude Code

File: `~/.claude/settings.json` or `.claude/settings.json`

```json
{
  "hooks": {
    "Notification": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook claude Notification"
          }
        ]
      }
    ],
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook claude Stop"
          }
        ]
      }
    ]
  }
}
```

- `Notification` + `permission_prompt` → `blocked`
- `Notification` + `idle_prompt` → `ready`
- `Stop` → `ready`

Keep `ANTHROPIC_API_KEY` unset so Claude uses your Pro/Max subscription.

---

## Codex CLI

Preferred: `~/.codex/hooks.json`

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook codex Stop"
          }
        ]
      }
    ],
    "PermissionRequest": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook codex PermissionRequest"
          }
        ]
      }
    ]
  }
}
```

Legacy notify (JSON arrives as the last argument, not stdin):

```toml
# ~/.codex/config.toml  — keep this key above any [table]
notify = ["jubit", "hook", "codex", "notify"]
```

- `notify` / `Stop` → `ready`
- `PermissionRequest` → `blocked`

Sign in with `codex login` (ChatGPT subscription). Headless: `codex login --device-auth`.

---

## Grok Build

File: `~/.grok/hooks/jubit.json`

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook grok Stop"
          }
        ]
      }
    ],
    "Notification": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "jubit hook grok Notification"
          }
        ]
      }
    ]
  }
}
```

- `Stop` → `ready`
- `Notification` → `blocked` (permission) or `ready` (`idle_prompt` / `task_complete`)

Headless sign-in: `grok login --device-auth`.

---

## Antigravity (`agy`)

File: `~/.gemini/config/hooks.json` or workspace `.agents/hooks.json`

```json
{
  "jubit-status": {
    "Stop": [
      {
        "type": "command",
        "command": "jubit hook agy Stop"
      }
    ]
  }
}
```

`Stop` → `ready` when `fullyIdle` is true. Sign in with `agy login --no-browser`.

Do **not** put hooks in `~/.gemini/antigravity-cli/settings.json` — `agy` does not load that file.

---

## OpenCode

Install the current CLI:

```bash
npm uninstall -g opencode-ai
npm install -g @opencode/cli
```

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

- `session.idle` or `session.execution.succeeded` → `ready`
- `permission.asked` → `blocked`

---

## After a hook fires

Jubit writes `.vibe/status.json`, emits Herdr OSC 7501 (`working` / `blocked` / `done`), and — if `JUBIT_NTFY_TOPIC` is set — posts a phone alert when the agent becomes `blocked` or `ready`. A down network never fails the hook.
