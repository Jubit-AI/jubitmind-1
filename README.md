# JubitMind — Subscription Fleet OS + Vibe Mesh Kit

Run **8–16 AI coding agents** on the subscriptions you already pay for — Claude Code, Codex CLI, Grok Build, Cursor (`agent`), Antigravity (`agy`), OpenCode, plus Copilot / DeepSeek / Hermes / Cline / Kimi / Qwen when those CLIs are on `PATH`.

JubitMind is the integration tool. Your vendor logins stay on **your** Mac, **your** RTX Ubuntu, or **your** phone. Nothing in this repo stores those sessions.

Simple is beauty: one Rust binary, a quiet phone cockpit, and a 25-minute setup.

[中文说明](README.zh-CN.md)

## The office (MacBook-first hub and spoke)

| Device | Role |
| --- | --- |
| **MacBook** | Only daily cockpit. Coding UI, diffs, taste checks, agent steering. |
| **Windows RTX PC** | Headless GPU + big-storage vault. WSL2 runs the heavy agents. |
| **iPad mini** | Radar. Keep the cockpit open. |
| **iPhone A** | Voice commander. Dictate a reply when an agent is blocked. |
| **iPhone B** | Live QA. Open preview links. |
| **GL.iNet Comet IP-KVM** | Optional recovery hatch if the PC screen is gone. |

Tailscale is the private hallway between these devices. You do not open ports on your router.

MacBook-first runbook: [`docs/MACBOOK-FIRST-HUB.md`](docs/MACBOOK-FIRST-HUB.md) · [中文](docs/MACBOOK-FIRST-HUB.zh-CN.md)

## 25-minute setup

1. **Windows (10 min).** Run `vibe-mesh-setup/1-Click-Install-Windows.bat` (read-only `--check` by default), then `--apply` as administrator. Apply keeps the PC awake, writes a safe `.wslconfig`, and installs Ubuntu 24.04.
2. **Ubuntu (10 min).** Open Ubuntu 24.04 and run `bash vibe-mesh-setup/scripts/wsl-setup.sh --apply` after the default `--check`.
3. **Mac (3 min).** Run `bash vibe-mesh-setup/scripts/mac-setup.sh --apply` after `--check`, then `ssh rtx-wsl`.
4. **Phones (2 min).** Install Tailscale, open the cockpit URL from `tailscale serve`.

Full 25-minute manual: [`docs/START-HERE.md`](docs/START-HERE.md) · [中文](docs/START-HERE.zh-CN.md)

Stuck? Paste [`vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md`](vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md) into any AI helper.

**Tailscale rule:** one machine, one Tailscale. If Windows already has Tailscale, do not start a second copy inside WSL.

## Install `jubit`

No Rust required. Pick the path for this PC.

**Windows packed zip (download, unzip, double-click):**

1. Open [GitHub Releases](https://github.com/M1zwell/jubitmind/releases/latest) and download `jubit-v*-x86_64-pc-windows-msvc.zip`.
2. Unzip it.
3. Double-click `1-Check-Setup.bat`, then `2-Apply-Setup.bat`, then `3-Start-JubitMind.bat`.

**Windows one-line installer (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.ps1 | iex
```

That installs `jubit.exe` to `%LOCALAPPDATA%\Programs\JubitMind` and adds it to your User `PATH`. Dry-run: `.\install.ps1 -Check`. Pin a release: `.\install.ps1 -Version v1.3.0`.

**macOS packed tarball (download, unpack, double-click):**

1. Download `jubit-v*-aarch64-apple-darwin.tar.gz` (Apple Silicon) or `jubit-v*-x86_64-apple-darwin.tar.gz` (Intel).
2. Unpack it and open the folder.
3. Double-click `1-Check-Setup.command`, then `2-Apply-Setup.command`, then `3-Start-JubitMind.command`.

**macOS / Linux / WSL one-line installer:**

```bash
curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
```

Or build from source:

```bash
cargo build --release
sudo install -m 755 target/release/jubit /usr/local/bin/jubit
jubit doctor
```

Then, in your app repo:

```bash
jubit init                 # vibe.toml, .vibe/, AGENTS.md
jubit init --install-hooks # merge agent hooks without deleting your keys
jubit up                   # preflight, phone URLs, ASCII QR, cockpit
```

## Daily commands

```bash
jubit doctor                 # health report you can paste to a helper
jubit init                   # scaffold this repo
jubit up                     # start the cockpit and print a phone QR
jubit wt hud --lane ui       # new worktree + tmux agent (survives Mac sleep)
jubit status                 # ⚙️ working  🟡 blocked  🟢 ready
jubit logs hud               # last tmux lines — why is it blocked?
jubit reply hud "use the blue button"
jubit set ready -m "HUD matches the screenshot" --preview http://127.0.0.1:3000
jubit serve                  # cockpit on http://127.0.0.1:7878
```

Put the cockpit on your Tailscale network:

```bash
tailscale serve --bg 7878
```

Then open the `https://rtx-wsl.tailnet-name.ts.net` link on iPhone or iPad.

## Sign in with subscriptions (not API keys)

| Agent | Sign in | Headless / one-shot |
| --- | --- | --- |
| **Claude Code** | `claude setup-token` then keep `ANTHROPIC_API_KEY` **unset** | `claude -p "…"` |
| **Codex CLI** | `codex login` | `codex exec "…"` |
| **Grok Build** | `grok login --device-auth` | `grok -p "…"` |
| **Antigravity** | `agy login --no-browser` | `agy -p "…"` |
| **OpenCode** | install `@opencode/cli` (not `opencode-ai`) | `opencode` |
| **Cursor CLI** | `agent login` | `agent -p "…"` |
| **Copilot / Kimi / Qwen / Cline / Hermes / DeepSeek** | each vendor login; no keys in `vibe.toml` | the matching binary on `PATH` |

Claude warnings:

- If `ANTHROPIC_API_KEY` is exported, Claude bills API rates instead of Pro/Max. `jubit doctor` warns about this.
- Avoid `claude --bare` for subscription work. Bare mode ignores the setup-token login.

Hook copy-paste configs: [`docs/HOOKS.md`](docs/HOOKS.md).

## Guides

| Guide | What it covers |
| --- | --- |
| [`docs/START-HERE.md`](docs/START-HERE.md) | 25-minute zero-to-fleet manual |
| [`docs/START-HERE.zh-CN.md`](docs/START-HERE.zh-CN.md) | Same manual in Simplified Chinese |
| [`docs/MACBOOK-FIRST-HUB.md`](docs/MACBOOK-FIRST-HUB.md) | MacBook daily cockpit, three RTX bridges, local-only subscriptions |
| [`docs/MACBOOK-FIRST-HUB.zh-CN.md`](docs/MACBOOK-FIRST-HUB.zh-CN.md) | Same hub runbook in Simplified Chinese |
| [`docs/SUBSCRIPTIONS.md`](docs/SUBSCRIPTIONS.md) | Claude / Codex / Grok / Antigravity / OpenCode billing and slot matrix |
| [`docs/MOBILE-AND-REMOTE.md`](docs/MOBILE-AND-REMOTE.md) | `tailscale serve`, two iPhones, iPad, cloud VMs, Herdr |
| [`docs/VIBE-CODER-PLAYBOOK.md`](docs/VIBE-CODER-PLAYBOOK.md) | Office-manager loop and 20-second prompts |
| [`docs/HOOKS.md`](docs/HOOKS.md) | Copy-paste hook configs |
| [`docs/VPN-AND-NETWORKING.md`](docs/VPN-AND-NETWORKING.md) | Tailscale coexistence with Clash, WARP, corporate VPNs, and phone single-VPN limits |

## Lanes and the 20-second prompt

`vibe.toml` + [`AGENTS.md`](AGENTS.md) lock each agent to a folder lane and a slot cap.

Every task prompt should fit in 20 seconds:

1. **What + Screenshot** — the change, plus a picture of now.
2. **Folder Boundary** — which lane folders the agent may touch.
3. **Done Gate** — the check that means ready to preview.

## Open Agent Status Protocol

Each worktree writes `.vibe/status.json`:

```json
{
  "v": 1,
  "agent": "claude",
  "lane": "ui",
  "state": "blocked",
  "summary": "Need a screenshot of the HUD",
  "preview_url": "http://127.0.0.1:3000",
  "tmux_session": "jubit-hud",
  "updated_at": "2026-12-24T15:00:00Z"
}
```

`state` is `working`, `blocked`, or `ready`. Agents can call `jubit hook …` or `jubit set …`. The cockpit reads the same files.

## License

Apache-2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE), and [TRADEMARKS.md](TRADEMARKS.md).
