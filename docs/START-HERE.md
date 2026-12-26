# Start here — 25 minutes from a cold PC to a phone fleet

This is the complete first-run manual. Follow it in order. You do not need to be a networking expert. Every command is meant to be copied as-is.

You will end with:

- A Windows RTX PC that stays awake and runs Ubuntu 24.04
- Tailscale linking that PC, a MacBook, an iPad mini, and two iPhones
- `jubit` installed, a repo initialized, and the cockpit open on a phone
- Three agents working in parallel, and a blocked agent answered from iPhone in about 10 seconds

Chinese version: [`START-HERE.zh-CN.md`](START-HERE.zh-CN.md)

Related deep dives:

- MacBook-first hub, three RTX bridges, local-only subscriptions: [`MACBOOK-FIRST-HUB.md`](MACBOOK-FIRST-HUB.md)
- Subscriptions and slot budgets: [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md)
- Phones, Tailscale HTTPS, remote runtimes: [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md)
- Daily office-manager routine: [`VIBE-CODER-PLAYBOOK.md`](VIBE-CODER-PLAYBOOK.md)
- Hook copy-paste: [`HOOKS.md`](HOOKS.md)
- VPN / proxy coexistence (Clash, WARP, corporate VPN, phone single-VPN): [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md)

---

## What you need on the table

| Device | Role |
| --- | --- |
| MacBook | Only daily cockpit. Coding UI, diffs, steering. |
| Windows PC with NVIDIA RTX GPU | Headless engine room and storage vault. Agents run here. |
| iPad mini | Radar. Leave the cockpit open. |
| iPhone A | Voice commander. Dictate replies. |
| iPhone B | Live QA. Open preview links. |
| GL.iNet Comet IP-KVM (optional) | Rescue hatch if the PC screen is gone. |

Accounts you already pay for (any subset is fine): Claude Pro/Max/Ultra, ChatGPT Plus/Pro, Grok, Google Antigravity, OpenCode via ChatGPT or local Claude. Sign in on **your** devices. JubitMind does not store those sessions.

**One Tailscale rule, forever:** one machine, one Tailscale. If Windows already runs Tailscale, do **not** also run Tailscale inside WSL.

---

## Step 1 — Windows RTX PC engine room (10 minutes)

### 1.1 Confirm the GPU on Windows

Open **PowerShell** (not Ubuntu) and run:

```powershell
nvidia-smi
```

You should see the RTX card name, driver version, and memory. If this fails, update the **Windows** NVIDIA driver from NVIDIA App or [nvidia.com/drivers](https://www.nvidia.com/drivers). Never reinstall the NVIDIA driver *inside* WSL. WSL uses the Windows driver.

### 1.2 Run the 1-click installer

1. Clone or download this repo onto the Windows PC.
2. Right-click `vibe-mesh-setup/1-Click-Install-Windows.bat` and choose **Run as administrator**. The default is a read-only `--check`.
3. After you read the report, run `1-Click-Install-Windows.bat --apply` as administrator.
4. Approve the UAC prompt.

The script does four things:

- Keeps the PC awake on AC power (`standby` and `hibernate` timeouts set to 0, hibernate off).
- Writes `%USERPROFILE%\.wslconfig` with a WSL memory cap sized from physical RAM. `autoMemoryReclaim=gradual` belongs under `[experimental]`, not `[wsl2]`:
  - 60 GB+ RAM → 48 GB for WSL
  - 30 GB+ RAM → 24 GB
  - 15 GB+ RAM → 10 GB
  - otherwise → 6 GB
  - also sets `networkingMode=mirrored` (and `swapFile=D:\\WSL\\swap.vhdx` when a `D:` drive exists)
  - offloads bulky caches to `D:\JubitVault\cache\*` (or `%LOCALAPPDATA%\JubitVault\cache` on single-drive PCs)
- Installs Ubuntu 24.04 with `wsl --install -d Ubuntu-24.04`.
- Warns you if Windows Tailscale is already installed.

If WSL asks for a reboot, reboot, then open **Ubuntu 24.04** from the Start menu and create your Linux username.

### 1.3 Finish Ubuntu packages

Inside Ubuntu 24.04:

```bash
git clone https://github.com/M1zwell/jubitmind.git ~/jubitmind
cd ~/jubitmind
bash vibe-mesh-setup/scripts/wsl-setup.sh
bash vibe-mesh-setup/scripts/wsl-setup.sh --apply
```

(If you already cloned on Windows under `/mnt/c/Users/<your-windows-user>/jubitmind`, you can `cd` there instead.) The default run is `--check` (read-only). `--apply` installs `git`, `tmux`, Node 22, Tailscale (only if Windows is not already running it), optional Herdr, the Codex / OpenCode CLIs, and `~/.tmux.conf` with `set -g allow-passthrough on`.

Check the GPU from Ubuntu too:

```bash
nvidia-smi
```

You should see the same RTX card. If Windows `nvidia-smi` worked and Ubuntu fails, reboot Windows once so WSL picks up the driver.

### 1.4 Confirm the PC will not sleep

On Windows PowerShell:

```powershell
powercfg /query SCHEME_CURRENT SUB_SLEEP STANDBYIDLE
powercfg /query SCHEME_CURRENT SUB_SLEEP HIBERNATEIDLE
```

Both AC values should be `0`. The 1-click script already set this. Leave the PC plugged in.

---

## Step 2 — Tailscale private mesh (5 minutes)

Tailscale is the private hallway. You do not open ports on the router.

### 2.1 Windows host vs WSL2

Pick **one** place for Tailscale on the RTX machine:

| Situation | What to do |
| --- | --- |
| Tailscale is installed on Windows | Keep it on Windows. In Ubuntu, skip `tailscale up`. |
| Tailscale is **not** on Windows | Install it inside Ubuntu and run `sudo tailscale up --ssh`. |

The WSL setup script already follows this rule.

### 2.2 Bring Tailscale up

**If Tailscale lives in Ubuntu (Windows has none):**

```bash
sudo tailscale up --ssh
```

Sign in with the same Tailscale account you will use on the Mac and phones.

**If Tailscale lives on Windows:**

Open the Windows Tailscale app, sign in, and leave it running. In Ubuntu, confirm you did **not** start a second Tailscale:

```bash
tailscale status || true
```

### 2.3 Rename the engine room to `rtx-wsl`

In the Tailscale admin console ([login.tailscale.com](https://login.tailscale.com/admin/machines)):

1. Find the RTX machine (Windows name, or the WSL name).
2. Rename it to `rtx-wsl`.
3. Optional: disable key expiry for this machine so SSH does not die in 180 days.

On the machine itself you can also run:

```bash
sudo tailscale set --hostname=rtx-wsl
```

### 2.4 MacBook joins and SSHs in

On the Mac:

```bash
bash vibe-mesh-setup/scripts/mac-setup.sh
bash vibe-mesh-setup/scripts/mac-setup.sh --apply
```

Then sign in to Tailscale on the Mac, and:

```bash
ssh rtx-wsl
```

If the name fails:

```bash
tailscale status
```

Use the engine-room hostname or `100.x.y.z` address from that list. The Mac setup script writes this block to `~/.ssh/config`:

```
Host rtx-wsl
  HostName rtx-wsl
  User ubuntu
  ForwardAgent yes
```

Change `User` if your Ubuntu username is not `ubuntu`.

Phones and the iPad: install Tailscale from the App Store, sign in to the **same** account, and leave it connected.

`--apply` on the Mac also writes `~/.tmux.conf` (`set -g allow-passthrough on`), `~/.ssh/config.d/jubit-fleet.conf` with `LocalForward 8082 localhost:8082`, and `~/.jubit/mac-helpers.sh` (`rtx`, `rtx-wt`, `rtx-gate`). Heavy worktrees can be offloaded with `bash vibe-mesh-setup/scripts/rtx-offload.sh`.

If Clash, WARP, Screen Time, or a corporate VPN is running, follow [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md) before you debug SSH.

---

## Step 3 — Install `jubit`, init the repo, open the cockpit (5 minutes)

You can install `jubit` on Windows, Mac, or Ubuntu. Heavy agents still run in Ubuntu on the RTX PC (or over `ssh rtx-wsl`). The packed downloads below are the fastest way to set up a local Windows PC or Mac.

### 3.1 Install the binary

No Rust required.

**Windows — packed zip**

1. Download `jubit-v*-x86_64-pc-windows-msvc.zip` from [GitHub Releases](https://github.com/M1zwell/jubitmind/releases/latest).
2. Unzip it.
3. Double-click `1-Check-Setup.bat` (read-only `jubit doctor` plus the Windows / WSL `--check`).
4. Double-click `2-Apply-Setup.bat`, type `YES`, and approve Administrator if asked.
5. Double-click `3-Start-JubitMind.bat` to run `jubit init` when needed, then `jubit up`.

**Windows — one-line PowerShell installer**

```powershell
irm https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.ps1 | iex
```

The installer verifies the SHA-256 checksum, extracts to `%LOCALAPPDATA%\Programs\JubitMind`, and adds that folder to your User `PATH` if needed. Then open a new terminal:

```powershell
jubit doctor
jubit init
jubit up
```

Dry-run: `.\install.ps1 -Check`. Pin a version: `.\install.ps1 -Version v1.3.0`.

**macOS — packed tarball**

1. Download `jubit-v*-aarch64-apple-darwin.tar.gz` (Apple Silicon) or `jubit-v*-x86_64-apple-darwin.tar.gz` (Intel).
2. Unpack it. If macOS blocks the first launch, right-click the `.command` file and choose **Open**.
3. Double-click `1-Check-Setup.command`, then `2-Apply-Setup.command` (type `YES`), then `3-Start-JubitMind.command`.

**macOS / Linux / WSL — one-line installer**

```bash
curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
```

The installer puts `jubit` in `~/.local/bin`. If that folder is not on `PATH`:

```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

From a git clone you can also build:

```bash
cargo build --release
sudo install -m 755 target/release/jubit /usr/local/bin/jubit
```

Confirm:

```bash
jubit doctor
```

Fix anything marked `miss` before continuing. If you see the `ANTHROPIC_API_KEY` warning:

```bash
unset ANTHROPIC_API_KEY
```

and remove that export from `~/.bashrc`. Claude must use your subscription login, not an API key.

### 3.2 Sign in to the agents you will actually run

```bash
claude setup-token          # or just run `claude` and complete /login
codex login
grok login --device-auth
agy login --no-browser
```

Details and quota budgets: [`SUBSCRIPTIONS.md`](SUBSCRIPTIONS.md).

### 3.3 Initialize the repo

```bash
cd ~/my-app
jubit init
jubit init --install-hooks
```

`jubit init` writes `vibe.toml` (backend / ui / ops lanes), `.vibe/`, `AGENTS.md`, and appends `.vibe/` to `.gitignore` if needed. `--install-hooks` merges hook commands into existing Claude / Codex / Grok / Antigravity / OpenCode configs **without deleting your other keys**.

### 3.4 Start the cockpit

```bash
export JUBIT_NTFY_TOPIC="jubit-$(whoami)-$(hostname)"
jubit up --ntfy-test
```

`jubit up` prints:

- the local URL `http://127.0.0.1:7878`
- the Tailscale URL, for example `http://100.64.12.34:7878`
- the HTTPS one-liner `tailscale serve --bg 7878`
- an ASCII QR code you can scan

Leave this terminal open. The cockpit stays up until you press Ctrl+C.

If you want phones to open the Tailscale IP URL directly:

```bash
jubit up --bind 0.0.0.0:7878
```

Preferred phone path (HTTPS, tailnet only, no open router ports):

```bash
tailscale serve --bg 7878
```

Then open the HTTPS URL Tailscale prints, for example `https://rtx-wsl.tailnet-name.ts.net`, on the phone.

### 3.5 iPad mini and iPhone A — Add to Home Screen

1. On the iPad and iPhone A, confirm Tailscale is connected.
2. Scan the QR from `jubit up`, or type the HTTPS URL from `tailscale serve`.
3. In Safari: Share → **Add to Home Screen**. Name it `JubitMind`.
4. Open the Home Screen icon. You should see **Needs You / Ready to Preview / Working**.

### 3.6 ntfy mobile alerts

1. Install the **ntfy** app on iPhone A.
2. Subscribe to the same topic you exported as `JUBIT_NTFY_TOPIC`.
3. `jubit up --ntfy-test` should produce a “JubitMind test ping” notification.
4. Later, when an agent becomes blocked or ready, ntfy will ping that phone.

### 3.7 iPhone B — live QA

iPhone B is the preview phone. When a Ready card shows a preview URL, open it in Safari.

If your app’s preview server listens on port 8082 **on the engine room**, iPhone B opens:

```
http://rtx-wsl:8082
```

That only works if the preview server binds `0.0.0.0:8082` (not only `127.0.0.1`) **or** you also run:

```bash
tailscale serve --bg --https=8443 8082
```

and open the HTTPS URL Tailscale prints. Keep iPhone B on the same Tailscale account.

---

## Step 4 — First 3 parallel worktrees, then answer a blocked agent (5 minutes)

From the app repo on the engine room:

```bash
jubit wt backend -a codex --lane backend
jubit wt ui -a grok --lane ui
jubit wt review -a claude --lane ops
```

Each command creates a sibling folder `wt-<task>`, writes `.vibe/status.json`, and starts the agent in tmux session `jubit-<task>`. Closing the Mac lid does not kill them.

Give each agent a 20-second prompt (see [`VIBE-CODER-PLAYBOOK.md`](VIBE-CODER-PLAYBOOK.md)). Example for the UI lane:

```
Make the primary button match the attached screenshot.
Folder boundary: src/ui and app only.
Done gate: the button is blue, 44px tall, and jubit set ready -m "UI button matches screenshot" --preview http://127.0.0.1:3000
```

Watch from the PC:

```bash
jubit status
```

Or keep the cockpit open on the iPad.

### Answer a Blocked agent from iPhone in 10 seconds

1. ntfy on iPhone A says **Needs you**.
2. Tap the cockpit (Home Screen icon).
3. On the yellow card, tap **Peek Logs**. Read the last tmux lines so you know *why* it is blocked.
4. Dictate a short reply in the text box (iOS keyboard mic). Example: `use the blue button, keep 44px height`.
5. Tap **Send**. Jubit types that line into the agent’s tmux session and marks the card Working.

You can also reply from the Mac:

```bash
jubit logs ui --lines 30
jubit reply ui "use the blue button, keep 44px height"
```

Ignore Working cards. Only react to Blocked and Ready.

---

## Appendix A — GL.iNet Comet IP-KVM out-of-band rescue

Use this when the RTX PC is on but you cannot see the screen (Windows update, black display, WSL hung before SSH).

1. Plug the Comet into the PC: HDMI in, USB keyboard/mouse, power, Ethernet or Wi-Fi.
2. Put the Comet on the same Tailscale account if it supports Tailscale, or reach it on the LAN.
3. Open the Comet web console from the Mac or iPad.
4. You should see the PC’s real display. Log into Windows, open Ubuntu, run `jubit doctor`.
5. If Windows is stuck on a login screen, use the Comet keyboard. If BIOS virtualization flipped off after a firmware update, enable Intel VT-x or AMD SVM, save, reboot.

The Comet does not replace Tailscale. It is the spare key under the mat.

---

## Appendix B — Quick troubleshooting

| Symptom | Fix |
| --- | --- |
| `nvidia-smi` fails on Windows | Update the Windows NVIDIA driver. Reboot. |
| `nvidia-smi` works on Windows, fails in Ubuntu | Reboot Windows once. Do not install a Linux NVIDIA driver in WSL. |
| WSL says virtualization is off | Reboot → BIOS/UEFI → enable VT-x (Intel) or SVM (AMD) → save. |
| `ssh rtx-wsl` fails | `tailscale status` on both machines. Confirm one Tailscale on the RTX box. Check `~/.ssh/config` User. If Clash / WARP / a corporate VPN is on, see [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md). |
| `jubit doctor` prints a proxy or DERP hint | Bypass `100.64.0.0/10` and `*.ts.net`. In userspace mode use `tailscale ping`. See [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md). |
| `jubit status` reports a worktree collision | Two active sessions share a path or branch. Stop the extra tmux session. One agent, one worktree. |
| Two Tailscale IPs for one PC | Stop Tailscale on either Windows **or** WSL. Keep one. |
| Phone cannot open `http://100.x:7878` | `jubit up --bind 0.0.0.0:7878`, or use `tailscale serve --bg 7878` and the HTTPS URL. |
| Cockpit loads but stays empty | Worktrees need `.vibe/status.json`. Start with `jubit wt …`. Pass `--root` to the parent folder of `wt-*` dirs. |
| Peek Logs says no tmux session | The agent was started with `--no-launch`, or the session died. `tmux ls` then `jubit wt` again. |
| Claude bills API rates | `unset ANTHROPIC_API_KEY`. Avoid `claude --bare`. Run `/status` inside Claude. |
| ntfy silent | Same topic string on phone and `JUBIT_NTFY_TOPIC`. Allow notifications. Re-run `jubit up --ntfy-test`. |
| `jubit wt` says lane is full | A Working or Blocked worktree still occupies the slot. Finish it (`jubit set ready`) or raise `max_slots` in `vibe.toml`. |
| Hook does nothing | `jubit` must be on PATH for the GUI/CLI. Re-run `jubit init --install-hooks`. See [`HOOKS.md`](HOOKS.md). |
| Codex ignores new hooks | In Codex, open `/hooks` and trust the jubit hook definition. |
| PC slept anyway | Confirm AC power. Re-run the 1-click installer as Administrator. |

Stuck on setup? Paste [`../vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md`](../vibe-mesh-setup/AI-SETUP-HELPER-PROMPT.md) into any AI helper.

Daily commands after this manual:

```bash
jubit doctor
jubit up
jubit wt <task> -a <agent> --lane <lane>
jubit status
jubit logs <task>
jubit reply <task> "short answer"
```
