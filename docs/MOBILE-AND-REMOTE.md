# Desktop, mobile, and remote runtime

This page is how the cockpit leaves the RTX desk and shows up on phones, iPad, and machines that are not in your house.

Start with [`START-HERE.md`](START-HERE.md) if Tailscale is not up yet. The MacBook-first bridges (Herdr SSH, Remote-SSH, SMB, Moonlight) are in [`MACBOOK-FIRST-HUB.md`](MACBOOK-FIRST-HUB.md). If Clash, WARP, Screen Time, or a corporate VPN is in the path, read [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md) before opening phone URLs.

---

## Expose `jubit serve` with `tailscale serve`

The cockpit listens on the engine room. Phones should reach it over Tailscale, not over a public port.

### Local only (safest default)

```bash
jubit up
# same server as:
jubit serve --bind 127.0.0.1:7878
```

On the engine room, open `http://127.0.0.1:7878`.

### Tailscale IP (HTTP, tailnet only)

```bash
jubit up --bind 0.0.0.0:7878
```

`jubit up` prints a URL such as `http://100.64.12.34:7878` and an ASCII QR. Anyone on your tailnet can open that URL. The public internet cannot, unless you also opened a router port (do not).

### HTTPS, tailnet only, zero open ports (preferred for iPhone)

Leave the cockpit on localhost, then:

```bash
jubit up
tailscale serve --bg 7878
```

Tailscale prints an HTTPS URL like:

```
https://rtx-wsl.tailnet-name.ts.net
```

That certificate is trusted on devices signed into the same tailnet. Safari can Add to Home Screen. You did not open port 443 on the home router.

Useful checks:

```bash
tailscale serve status
tailscale status
```

Stop serving later:

```bash
tailscale serve reset
```

### Preview servers (iPhone B)

A Ready card’s preview URL must be reachable from the phone.

If the app listens on `127.0.0.1:8082` only, the phone cannot open it. Either bind the app to `0.0.0.0:8082`, or:

```bash
tailscale serve --bg --https=8443 8082
```

Then iPhone B opens the HTTPS URL, or `http://rtx-wsl:8082` when the app is bound on all interfaces and MagicDNS works.

The Mac SSH snippet in `~/.ssh/config.d/jubit-fleet.conf` forwards the same preview port:

```
LocalForward 8082 localhost:8082
```

After `ssh rtx-wsl`, the Mac can open `http://127.0.0.1:8082` while the engine room keeps the preview server on localhost.

---

## SMB vault and rare GUI 3D work

Most fleet work stays in tmux. Two exceptions are worth a dedicated path.

### SMB vault — `smb://rtx-pc/jubit-vault`

Keep large assets, screenshots, and Blender caches on the RTX PC and mount them from the Mac (and optionally the iPad Files app):

1. On Windows, share a folder such as `D:\JubitVault` as `jubit-vault` (SMB). Allow only your user. Do not publish the share on the public internet.
2. Confirm Tailscale is up on the Mac and the PC (`rtx-pc` is the Windows Tailscale name; `rtx-wsl` is the Ubuntu guest).
3. On the Mac: Finder → Go → Connect to Server → `smb://rtx-pc/jubit-vault`
4. Copy screenshots into the vault, then attach them to the 20-second prompt. Agents on WSL can read the same files under `/mnt/d/JubitVault` when the D: drive is mounted.

The vault is a file drop, not a second cockpit. Status still lives in `.vibe/status.json`.

### Sunshine / Moonlight — Blender GUI

Headless agents can bake and export, but a human still needs a desktop 3D GUI for rare lighting, sculpt, or camera checks.

1. Install [Sunshine](https://github.com/LizardByte/Sunshine) on the Windows RTX host. Leave the PC awake on AC power.
2. Install [Moonlight](https://moonlight-stream.org/) on the MacBook, iPad mini, or a phone.
3. Pair over Tailscale (Sunshine host = `rtx-pc` or the Windows Tailscale IP). Do not open Sunshine ports on the home router.
4. Stream only when a Ready card needs a 3D eyeball. End the stream when you are done so the GPU returns to CUDA / Playwright / typecheck work.
5. Keep bulky 3D and model caches on `D:\JubitVault\cache\*` so the Windows system disk does not fill during a long build.

Moonlight is a viewer. Approvals still go through the JubitMind cockpit (Blocked / Ready).

---

## Approve and Go — phones stay light

Away from the desk, install only what you need over Tailscale:

1. Herdr Mobile or the JubitMind cockpit Home Screen icon — Blocked / Ready only.
2. Grok Build + ChatGPT (Codex) — dictate a 20-second task or tap Approve.
3. GitHub Mobile + Safari — Vercel preview or `http://rtx-wsl:8082` on real iOS glass.

Leave terminals and repo checkouts on the MacBook and `rtx-wsl`.

## Three screens, three jobs

### iPhone A — Voice Commander

This phone exists to unblock agents.

1. Install Tailscale, ntfy, and add the cockpit to the Home Screen.
2. Subscribe ntfy to `JUBIT_NTFY_TOPIC`.
3. When a push arrives:
   - Tap the cockpit link (or the Home Screen icon).
   - Open the yellow **Needs You** card.
   - Tap **Peek Logs**. Read the last 30 tmux lines. That is usually the permission prompt or the missing screenshot.
   - Dictate a 10-second reply. Tap **Send**.
4. Put the phone down. Do not watch Working cards.

Dictation tips:

- Say the decision, not a pep talk: “Use the blue button. Keep 44 pixels. Do not touch backend.”
- If the agent asked two questions, answer both in one send.
- If Peek Logs shows a permission prompt, reply `yes` or `allow` only when the command stays inside the lane.

CLI equivalent from the Mac:

```bash
jubit logs hud --lines 30
jubit reply hud "use the blue button, keep 44px"
```

HTTP equivalent (cockpit uses this):

```
GET  /api/logs/hud?lines=30
POST /api/reply/hud    {"message":"use the blue button"}
```

### iPhone B — Live QA Safari

This phone never replies to agents. It only opens preview links.

1. Same Tailscale account.
2. When a green Ready card appears on the iPad, open the preview URL on iPhone B.
3. Check the real layout: thumb reach, safe area, font size, the thing the screenshot promised.
4. If it is wrong, tell iPhone A the one-sentence fix. iPhone A dictates it. You stay on QA.

Keep iPhone B in Safari, not inside the cockpit, so a reload is one tap.

### iPad mini — Radar / Sidecar

The iPad is the always-on board.

1. Add the cockpit to the Home Screen.
2. Enable Guided Access or just leave Safari open on a stand.
3. Optional: Sidecar from the MacBook if you want the cockpit beside the editor.
4. Glance. If Blocked is 0 and Ready is 0, walk away.

The iPad can Peek Logs too. Use it when iPhone A is in another room.

---

## Peek Logs on the phone

Every Blocked, Ready, and Working card has a **Peek Logs** toggle. It calls `GET /api/logs/:task` and shows the last tmux lines from `jubit-<task>`.

If the pane is gone, the toggle still opens and explains that no tmux session is running. Start the agent again with `jubit wt`, or attach with:

```bash
tmux attach -t jubit-hud
```

Detach with `Ctrl+B` then `D`. The agent keeps running.

---

## Remote runtimes beyond the home RTX PC

The same `jubit` binary works anywhere you have git, tmux, and the agent CLIs. Tailscale is still the hallway.

### Cloud VM (Ubuntu)

```bash
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up --ssh --hostname=jubit-vm
curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
cd ~/app
jubit init --install-hooks
jubit up --bind 0.0.0.0:7878
```

Sign in to each agent with device-auth (`grok login --device-auth`, `codex login --device-auth`, `agy login --no-browser`, `claude setup-token`). Do not copy `ANTHROPIC_API_KEY` onto the VM if you want subscription billing.

Point the Mac at it:

```
Host jubit-vm
  HostName jubit-vm
  User ubuntu
```

```bash
ssh jubit-vm
```

### GitHub Codespaces

Codespaces already give you a Linux VM and a browser terminal.

1. Open the repo in a Codespace.
2. Install Tailscale inside the Codespace **or** use the Codespace forwarded port for a quick look. Tailscale is better for phones.
3. `install.sh`, `jubit init`, `jubit up`.
4. Device-auth each CLI. Codespaces have no GPU; that is fine for non-CUDA work.

Codespaces sleep. tmux helps inside one session, but a stopped Codespace stops the agents. Prefer the RTX PC or a always-on VM for overnight fleets.

### DevPod

DevPod is a local or cloud workspace with your editor attached.

1. Create an Ubuntu workspace with the repo.
2. Install tmux, Tailscale, `jubit`.
3. Run `jubit up` inside the workspace.
4. If DevPod is on your laptop, Tailscale on the laptop is enough for the iPad to open the cockpit. Do not also run a second Tailscale inside a nested container on the same laptop.

### Grok Build Cloud Agents

Grok Build Cloud Agents run away from your desk. Treat them as extra workers, not as a second cockpit.

- Keep JubitMind as the status board for agents that write `.vibe/status.json` or fire `jubit hook`.
- If a cloud agent cannot call `jubit`, have it finish by writing the same status file, or run the work inside a tmux session on a machine that has `jubit`.
- Do not export API keys into the cloud agent environment if a subscription login is available.

### Herdr OSC 7501 interop

Every `jubit set`, `jubit hook`, and cockpit reply emits Herdr OSC 7501 on the terminal:

- Jubit `working` → Herdr `working`
- Jubit `blocked` → Herdr `blocked` (`kind=question`)
- Jubit `ready` → Herdr `done`

If Herdr Core is installed (`jubit doctor` looks for `herdr` or `hc`), the desktop radar and the phone cockpit stay in sync. You can keep Herdr on the Mac and JubitMind on the iPad. They read the same state transitions.

tmux must pass OSC 7501 through. `vibe-mesh-setup` writes this line to `~/.tmux.conf` when you run the setup scripts with `--apply`:

```
set -g allow-passthrough on
```

---

## Security checklist

- Tailscale only. No router port forwards.
- If a second VPN or proxy is required, follow [`VPN-AND-NETWORKING.md`](VPN-AND-NETWORKING.md). Never put Quad100 (`100.100.100.100`) in Tailnet ACLs.
- Prefer `tailscale serve` HTTPS for phones.
- By default, `jubit up` and `jubit serve` reject peer IPs outside loopback and Tailscale CGNAT (`100.64.0.0/10`, `fd7a:115c:a1e0::/48`) unless `--allow-lan` is passed, and block cross-origin `POST` requests. On a shared tailnet, export `JUBIT_COCKPIT_TOKEN="<secret>"` and open the cockpit once with `?token=<secret>` to lock API access to your devices.
- `.vibe/` stays gitignored. Status files are local.
- ntfy topics are unguessable. Do not use `jubit` as the topic name.
- Peek Logs shows whatever the agent printed, including secrets the agent echoed. Do not screenshot those panes into public issues.

---

## Pocket card

```bash
# engine room
jubit up
tailscale serve --bg 7878

# phone A
# ntfy → cockpit → Peek Logs → dictate → Send

# phone B
# open preview URL in Safari

# iPad
# Home Screen cockpit, glance at Blocked and Ready
```
