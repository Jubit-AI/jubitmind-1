# VPN, proxy, and Tailscale coexistence

JubitMind’s cockpit, SSH, MagicDNS, and phone previews all ride Tailscale. A second VPN, a Clash/Mihomo TUN, Cloudflare WARP, Apple Screen Time, or a corporate client can steal `100.x` traffic, break `*.ts.net`, or occupy the only VPN slot on a phone.

`jubit doctor` looks for `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY`, Tailscale userspace mode, and DERP-only paths, then points back here.

Related: [`START-HERE.md`](START-HERE.md) · [`MOBILE-AND-REMOTE.md`](MOBILE-AND-REMOTE.md) · [`START-HERE.zh-CN.md`](START-HERE.zh-CN.md)

---

## Tailscale address space (keep this card)

| Item | Value | Notes |
| --- | --- | --- |
| IPv4 CGNAT pool | `100.64.0.0/10` | Device addresses `100.64.0.0`–`100.127.255.255` |
| IPv6 ULA prefix | `fd7a:115c:a1e0::/48` | Device IPv6 addresses |
| Reserved, not allocatable | `100.100.0.0/24` | Tailscale internal use |
| Reserved, not allocatable | `100.100.100.0/24` | Tailscale internal use |
| Reserved, not allocatable | `100.115.92.0/23` | Tailscale internal use |
| Quad100 | `100.100.100.100` | Device-local MagicDNS on port **53**, local web UI on port **80** |
| Quad100 IPv6 | `fd7a:115c:a1e0::53` | Same local services |
| Example device IP | `100.101.102.103` | Also reserved as the `tshello` example address; treat real nodes as ordinary `100.x` peers |

**Never put Quad100 (`100.100.100.100`) in Tailnet ACLs or grants.** Traffic to Quad100 stays on the local device. Other nodes cannot reach your Quad100, and ACL rules that target it do nothing useful.

Bypass and split-tunnel rules should cover the whole CGNAT block `100.64.0.0/10` and the IPv6 prefix `fd7a:115c:a1e0::/48`, plus MagicDNS names under `*.ts.net`.

One machine, one Tailscale: if Windows already runs Tailscale, do not start a second copy inside WSL.

---

## ClashX / Clash Verge / Mihomo

Clash fake-ip mode (`198.18.0.0/16`) plus a TUN that captures `100.64.0.0/10` is the usual reason Tailscale shows NeedsLogin, MagicDNS dies, or `ssh rtx-wsl` hangs.

Put Tailscale on DIRECT and keep `*.ts.net` out of fake-ip. Merge these into your existing config; do not replace the whole rule list.

### Rules (copy-paste)

```yaml
rules:
  - IP-CIDR,100.64.0.0/10,DIRECT,no-resolve
  - IP-CIDR,100.100.100.100/32,DIRECT,no-resolve
  - DOMAIN-SUFFIX,ts.net,DIRECT
  - DOMAIN-SUFFIX,tailscale.com,DIRECT
  - DOMAIN-SUFFIX,tailscale.io,DIRECT
```

### DNS fake-ip filter (copy-paste)

```yaml
dns:
  enable: true
  fake-ip-filter:
    - "*.ts.net"
    - "+.ts.net"
    - "*.tailscale.com"
    - "+.tailscale.com"
    - "*.tailscale.io"
    - "100.64.0.0/10"
```

If your Mihomo build uses `fake-ip-filter-mode: rule`:

```yaml
dns:
  fake-ip-filter-mode: rule
  fake-ip-filter:
    - DOMAIN-SUFFIX,ts.net,real-ip
    - DOMAIN-SUFFIX,tailscale.com,real-ip
    - DOMAIN-SUFFIX,tailscale.io,real-ip
    - IP-CIDR,100.64.0.0/10,real-ip
```

### TUN route exclude

```yaml
tun:
  enable: true
  route-exclude-address:
    - 100.64.0.0/10
    - fd7a:115c:a1e0::/48
```

Optional nameserver policy so MagicDNS stays on Quad100:

```yaml
dns:
  nameserver-policy:
    "+.ts.net": "100.100.100.100"
```

ClashX on macOS: Mode → Rule, then add the same DIRECT rules in the config editor. After reload, confirm:

```bash
tailscale status
tailscale ping rtx-wsl
```

Shell proxy vars must not swallow the tailnet:

```bash
export NO_PROXY="localhost,127.0.0.1,100.64.0.0/10,.ts.net,100.100.100.100"
export no_proxy="$NO_PROXY"
```

---

## Cloudflare WARP

WARP’s default exclude list sometimes already mentions CGNAT, but WARP still grabs the default route and DNS. On a machine that must keep WARP:

1. Zero Trust → Settings → WARP Client → Device settings → Profile → Split Tunnels.
2. Mode: **Exclude IPs and domains**.
3. Add at least:

```
100.64.0.0/10
fd7a:115c:a1e0::/48
```

Also exclude Tailscale control / DERP names if login still fails:

```
controlplane.tailscale.com
login.tailscale.com
*.tailscale.com
*.ts.net
```

4. If WARP DNS filtering is on, add Local Domain Fallback: `ts.net` → `100.100.100.100`.

Do not run WARP “full tunnel / include only” mode on the RTX engine room. The fleet needs a stable Tailscale path more than a second default route.

---

## Apple Screen Time

Screen Time and Content & Privacy Restrictions can disable VPN configurations, block the Tailscale app, or stop “Always On” VPN on iPhone and iPad.

On the phone that must stay on the cockpit:

1. Settings → Screen Time → Content & Privacy Restrictions.
2. Allow VPN configuration changes, or turn the restriction off for this device.
3. Confirm Tailscale is allowed under App Limits / Always Allowed.
4. Re-open Tailscale and confirm the VPN toggle stays connected.

If a child’s Screen Time profile manages the device, the fleet phones should be the unrestricted adult devices (iPhone A / iPhone B), not a restricted profile.

---

## Corporate VPNs

GlobalProtect, FortiClient, Cisco Umbrella (AnyConnect / Secure Client), and Netskope commonly:

- install a full-tunnel default route
- enable a kill switch that drops non-VPN packets
- intercept DNS
- reuse or blackhole CGNAT `100.64.0.0/10`

That combination drops Tailscale even when the Tailscale app still says Connected.

### What to ask IT for

- Split tunnel (or split DNS) that excludes `100.64.0.0/10`, `fd7a:115c:a1e0::/48`, and `*.ts.net`
- Permission to keep Tailscale’s UDP path (direct + DERP) while the corporate VPN is up
- An exception so the kill switch does not drop `tailscaled`

### Per client

| Client | Typical conflict | Practical split |
| --- | --- | --- |
| **Palo Alto GlobalProtect** | Full tunnel + HIP checks | Gateway split-tunnel exclude for CGNAT and `*.ts.net`. Keep Tailscale off the corporate tunnel. |
| **FortiClient** | Always-up tunnel, DNS proxy | SSL VPN split tunneling; exclude `100.64.0.0/10`. Disable “prefer DTLS tunnel for all traffic” if it blackholes UDP 41641. |
| **Cisco Umbrella / AnyConnect** | DNS intercept, roaming client | Bypass `*.ts.net` and Quad100 in Umbrella; exclude CGNAT from the AnyConnect tunnel. |
| **Netskope** | Steering client + GRE/IPsec | Steer-bypass for Tailscale processes and CGNAT destinations. Do not send `tailscaled` through the Netskope proxy. |

If IT cannot split-tunnel, use Tailscale **userspace networking** on the Linux engine room (below) and reach the cockpit through `tailscale serve` from a device that is allowed to run Tailscale.

Never export corporate VPN passwords into `vibe.toml` or shell history on the fleet.

---

## iOS and Android: one VPN handle

iPhone, iPad, and most Android builds allow **one** active VPN at a time. Starting Clash, WARP, or a corporate VPN disconnects Tailscale, and the cockpit URL dies.

Workarounds that keep a single handle:

1. **Tailscale Exit Node** — leave Tailscale as the only VPN. Route public internet through a tailnet exit node (or Mullvad via Tailscale) instead of a second VPN app.
2. **Remote Relay** — leave Tailscale as the only VPN. Reach the other network through a relay you already control: Tailscale subnet router, SSH jump on `rtx-wsl`, or `tailscale serve` HTTPS. The phone never starts a second VPN.

Do not try to run Tailscale userspace mode on iOS; the phone client is a Network Extension VPN. Userspace/SOCKS is a Linux/container fallback.

On the two iPhones:

- iPhone A (voice commander) and iPhone B (live QA) stay on Tailscale only.
- If a corporate profile forces another VPN, switch that work to the Mac or to a relay, then switch the phone back to Tailscale before opening the cockpit.

---

## Userspace networking fallback

Use this when `/dev/net/tun` is missing, a container cannot create `tailscale0`, or a kernel VPN fight cannot be split-tunneled.

Copy-paste form requested for this fleet:

```bash
tailscale up --tun=userspace-networking --socks5-server=localhost:1055
```

On many installs the TUN flag belongs on the daemon:

```bash
sudo tailscaled --tun=userspace-networking --socks5-server=localhost:1055 --outbound-http-proxy-listen=localhost:1055 &
sudo tailscale up --ssh
```

Then point apps at the local proxy:

```bash
export ALL_PROXY=socks5://localhost:1055/
export HTTP_PROXY=http://localhost:1055/
export HTTPS_PROXY=http://localhost:1055/
```

**System `ping` does not work in userspace mode.** There is no TUN, so ICMP never enters the tailnet. Use:

```bash
tailscale ping rtx-wsl
tailscale ping 100.101.102.103
```

`jubit doctor` reports userspace mode when status JSON has `"TUN": false` or Linux has no `tailscale0` while Tailscale is running.

---

## Quick diagnosis

```bash
jubit doctor
echo "HTTP_PROXY=$HTTP_PROXY HTTPS_PROXY=$HTTPS_PROXY ALL_PROXY=$ALL_PROXY"
tailscale status
tailscale ping rtx-wsl
# userspace fallback check:
tailscale ping 100.101.102.103
```

| Symptom | First fix |
| --- | --- |
| Tailscale NeedsLogin while Clash TUN is on | fake-ip-filter `*.ts.net` / `*.tailscale.com`; DIRECT `100.64.0.0/10` |
| `ssh rtx-wsl` times out, `tailscale ping` works | A proxy or VPN is eating CGNAT; add DIRECT / split-tunnel excludes |
| Phone cockpit dies when Clash opens | iOS/Android single VPN: use Exit Node or Remote Relay |
| MagicDNS names fail, raw `100.x` works | DNS is not reaching Quad100 `:53`; keep `*.ts.net` off fake-ip and WARP DNS |
| `ping 100.x` fails, `tailscale ping` works | Userspace mode, or ICMP blocked; trust `tailscale ping` |
| Two Tailscale IPs on the RTX box | Stop Tailscale on Windows **or** WSL |

When `jubit doctor` prints a proxy or DERP hint, apply the matching section above, then run `jubit doctor` again.
