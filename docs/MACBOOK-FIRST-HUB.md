# MacBook-first hub and spoke

JubitMind is a **tool** that helps you run the coding subscriptions you already pay for. It does not collect those subscriptions, proxy them through a JubitMind server, or store vendor passwords in this repo.

You stay on the MacBook. The Windows RTX PC stays headless. Phones and the iPad only approve, preview, or dispatch.

Related: [`START-HERE.md`](START-HERE.md) · [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md) · [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md) · [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md) · [中文](MACBOOK-FIRST-HUB.zh-CN.md)

---

## Subscriptions stay in your territory

When you sign in, the token or session lives **only** where you typed it:

| Where you signed in | Where the session stays |
| --- | --- |
| MacBook Grok Build / Cursor / ChatGPT / Antigravity apps | That Mac’s app data and OS keychain |
| `rtx-wsl` CLIs (`codex login`, `grok login --device-auth`, `agy login --no-browser`, `claude setup-token`) | That Ubuntu user’s home (`~/.codex`, `~/.grok`, `~/.claude`, …) |
| Phone apps | That phone. Use them to approve a device-auth code, then put the phone down. |

Rules:

1. Type credentials on **your** Mac, **your** RTX Ubuntu, or **your** phone. Do not paste tokens into chat, issues, `vibe.toml`, or a cloud helper.
2. JubitMind never asks for a vendor password. `jubit doctor` looks at `PATH` and warns if `ANTHROPIC_API_KEY` is exported. It does not read token files.
3. A remote cloud VM (this kind of helper session) can edit docs and scripts. It cannot see your Mac keychain, your Windows disk, or your phone. Sign-in happens later, on those devices.
4. Device-auth is the safe bridge: the headless CLI on `rtx-wsl` prints a URL/code; you approve it on the Mac or phone that already holds the subscription.

`vibe.toml` stores tool names and lane caps only. See [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md).

---

## Roles

| Device | Role | Daily job |
| --- | --- | --- |
| **MacBook** | Only daily cockpit | 100% of coding UI, taste checks, diff review, agent steering. Stays cool, silent, light on SSD. |
| **Windows RTX 3080** | Headless GPU + big-storage vault | Ethernet + AC, never the daily desk. Heavy datasets, many worktrees, CUDA, Blender, Playwright. |
| **iPad mini** | Radar | Second screen at the desk; away from the desk, glance at Blocked / Ready. |
| **iPhone A** | Voice commander | Blocked / PR Ready only. Dictate a 1-sentence A/B answer. |
| **iPhone B** | Live QA glass | Safari preview, for example `http://rtx-wsl:8082`. |

```mermaid
flowchart TB
  Mac["MacBook<br/>daily cockpit"]
  RTX["RTX 3080 + WSL2<br/>headless GPU + vault"]
  iPad["iPad mini<br/>radar"]
  PhoneA["iPhone A<br/>approve and go"]
  PhoneB["iPhone B<br/>live QA glass"]

  Mac -->|"Herdr SSH / Remote-SSH / SMB"| RTX
  iPad -->|"cockpit glance"| RTX
  PhoneA -->|"Blocked / PR Ready"| RTX
  PhoneB -->|"preview :8082"| RTX
  RTX -->|"tmux worktrees keep running"| Mac
```

Keep at most 3–4 worktrees that you personally review on the Mac. Put the heavy lanes on `rtx-wsl`. Cloud agents take background lanes. One agent, one worktree, one lane.

---

## Three bridges from the MacBook to the RTX PC

Set the Windows PC to never sleep on AC power. Install WSL2 Ubuntu 24.04 with the **Windows** NVIDIA driver (CUDA shows up inside Ubuntu as `nvidia-smi`). Join Tailscale. Then use these three bridges. You do not sit at the Windows desk.

### 1. Agents and builds — Herdr on the Mac → `rtx-wsl` SSH

1. On `rtx-wsl`: `sudo tailscale up --ssh` **only if** Windows is not already running Tailscale. One machine, one Tailscale.
2. Install Herdr Core on `rtx-wsl`. Open the Herdr app on the MacBook.
3. Spawn heavy Codex / Grok Build worktrees, `tsc --noEmit` (4 GB Node heap), and 4-shard Playwright on `rtx-wsl` tabs inside the Mac Herdr window.
4. Closing the Mac lid does not kill those tmux sessions. Herdr / JubitMind chime when an agent is Blocked or Ready.

From the Mac:

```bash
ssh rtx-wsl
jubit wt backend -a codex --lane backend
jubit status
```

Or offload without leaving the Mac shell:

```bash
bash vibe-mesh-setup/scripts/rtx-offload.sh --repo '~/apps/my-app' hud --lane ui -a grok
bash vibe-mesh-setup/scripts/rtx-offload.sh --apply --repo '~/apps/my-app' hud --lane ui -a grok
```

Default is `--check` (prints the SSH plan). `--apply` creates the worktree on `rtx-wsl`.

### 2. Editor and previews — Grok Build / Cursor Remote-SSH

Point Remote-SSH at `rtx-wsl` for disk-heavy repos (tile sets, Blender/GNM assets, multi-worktree games). The Mac keeps trackpad, shortcuts, and UI. `node_modules`, `.venv`, and port `:8082` live on the PC’s RAM and NVMe.

`~/.ssh/config.d/jubit-fleet.conf` already forwards the preview port:

```
LocalForward 8082 localhost:8082
```

After `ssh rtx-wsl`, open `http://127.0.0.1:8082` on the Mac.

### 3. Storage vault and rare GUI 3D — Finder SMB + Sunshine / Moonlight

Keep big files on the Windows PC: GNM weights, LandsD HK 3DPN/DEMs, `.blend` masters, `.mp4` renders, Hugging Face / torch caches under `D:\JubuddyAssetFactory\cache\*`.

On the Mac: Finder → Go → Connect to Server → `smb://rtx-pc/jubit-vault`

For the rare Blender 5.2 or Unity GUI check, open Moonlight on the Mac, paired to Sunshine on Windows, over Tailscale. End the stream when the eyeball check is done so the GPU returns to CUDA / Playwright.

Add a GL.iNet Comet KVM or a Wake-on-LAN plug only if you want remote reboot insurance. See [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md).

---

## Where the three paid providers live (from the MacBook)

| From MacBook | Primary role | Where compute runs |
| --- | --- | --- |
| **Grok Build (Cursor) Desktop** | Fast UI / Three.js / CSS, visual diff review, launching a few Cloud Agents | Grok Cloud VMs + `rtx-wsl` via Remote-SSH |
| **ChatGPT Codex (Herdr + web)** | Heavy background logic, Python/Rust, GNM/Blender scripts, parallel unit-test waves | 2–4 Codex CLI worktrees on `rtx-wsl` + Codex Cloud tasks |
| **Antigravity (browser tab)** | Multi-repo architect, independent PR/release audits, migrations, promote | Persistent Antigravity Cloud VM |

Sign in to each product on the Mac (or approve device-auth from the Mac). The RTX box runs the CLIs after **you** complete login there. JubitMind only launches whatever is already on `PATH`.

---

## iPhone Duo and iPad mini — Approve and Go

Keep terminal clutter off the phones. Over Tailscale, these are enough:

1. **Herdr Mobile / JubitMind cockpit** — push only when a `rtx-wsl` or Mac agent is Blocked. Tap and reply `1`, or dictate one sentence.
2. **Grok Build app + ChatGPT (Codex) app** — dictate a 20-second task while out, check status on the iPad, tap Merge/Approve when a PR is Ready.
3. **GitHub Mobile + Safari** — open a Vercel preview or `http://rtx-wsl:8082` and check 3D framerate, touch HUD, and audio on real iOS glass. iPad mini for bigger diffs; iPhone Duo for pocket approvals.

Notification discipline: **Blocked** and **PR Ready** only. Ignore Working.

20-second prompt:

1. Goal + screenshot
2. Directory boundary
3. Acceptance criteria

---

## Ready-to-paste files

Copy from this repo; setup scripts write the same content when you pass `--apply`.

| File | Path |
| --- | --- |
| [`.wslconfig`](../vibe-mesh-setup/templates/wslconfig) | `%USERPROFILE%\.wslconfig` — `autoMemoryReclaim=gradual` under `[experimental]` |
| [Mac SSH fleet config](../vibe-mesh-setup/templates/ssh-jubit-fleet.conf) | `~/.ssh/config.d/jubit-fleet.conf` |
| [Mac helpers](../vibe-mesh-setup/templates/mac-helpers.sh) | `rtx`, `rtx-wt`, `rtx-gate` |

`.wslconfig` memory cap: 24 GB when the PC has ~32 GB RAM, 48 GB when it has ~64 GB. The Windows setup script sizes this from physical RAM.

Worktrees and `node_modules` stay on the Ubuntu ext4 disk. Bulky caches go to `D:\JubuddyAssetFactory\cache\*`.

---

## One-time physical checklist

These commands run on **your** hardware after `git pull`. A cloud helper cannot type them onto the PC or the Mac for you.

**Windows RTX (PowerShell as Administrator), default check first:**

```powershell
vibe-mesh-setup\1-Click-Install-Windows.bat
vibe-mesh-setup\1-Click-Install-Windows.bat --apply
```

**Ubuntu 24.04 inside WSL:**

```bash
nvidia-smi
bash vibe-mesh-setup/scripts/wsl-setup.sh
bash vibe-mesh-setup/scripts/wsl-setup.sh --apply
# only if Windows is not already running Tailscale:
sudo tailscale up --ssh
```

**MacBook:**

```bash
bash vibe-mesh-setup/scripts/mac-setup.sh
bash vibe-mesh-setup/scripts/mac-setup.sh --apply
ssh rtx-wsl
```

Then sign in to the CLIs **on that machine**, with your own subscriptions.

---

## What a cloud helper session can finish

| Can do in the JubitMind repo | Must happen on your devices |
| --- | --- |
| Docs, templates, `--check` / `--apply` scripts, `jubit` tests | MacBook Homebrew, Tailscale, Herdr, SSH, subscription app logins |
| Dry-run `mac-setup.sh --check` and `wsl-setup.sh --check` | Windows never-sleep, `.wslconfig`, WSL2, NVIDIA, SMB share, Sunshine |
| Keep secrets out of git | iPhone / iPad Tailscale + Approve-and-Go apps |

If Clash, WARP, Screen Time, or a corporate VPN is on, read [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md) before debugging SSH.
