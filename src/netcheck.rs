//! Proxy / VPN coexistence signals for `jubit doctor`.
//!
//! Pure helpers take env maps and Tailscale JSON so unit tests do not need a
//! live tailnet. Live doctor fills those from the process environment and
//! `tailscale status --json`.

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::process::Command;

pub const VPN_DOC: &str = "docs/VPN-AND-NETWORKING.md";

const PROXY_KEYS: &[&str] = &[
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
];

#[derive(Debug, Clone, Serialize, Default)]
pub struct TailscaleNet {
    pub ipv4: Option<String>,
    pub userspace: bool,
    pub direct_peers: usize,
    pub derp_peers: usize,
    pub backend_state: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkHint {
    pub name: String,
    pub ok: bool,
    pub detail: String,
    pub hint: String,
}

pub fn proxy_env_from_process() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for key in PROXY_KEYS {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                map.insert((*key).to_string(), value);
            }
        }
    }
    map
}

pub fn proxy_hints(env: &BTreeMap<String, String>) -> Vec<NetworkHint> {
    let mut hints = Vec::new();
    let proxy_set: Vec<String> = [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ]
    .iter()
    .filter_map(|key| {
        env.get(*key)
            .map(|value| format!("{key}={}", redact_proxy(value)))
    })
    .collect();

    if proxy_set.is_empty() {
        hints.push(NetworkHint {
            name: "proxy-env".into(),
            ok: true,
            detail: "no HTTP_PROXY / HTTPS_PROXY / ALL_PROXY".into(),
            hint: String::new(),
        });
        return hints;
    }

    let joined = proxy_set.join(", ");
    let userspace_proxy = proxy_set.iter().any(|item| item.contains("1055"));
    let no_proxy = env
        .get("NO_PROXY")
        .or_else(|| env.get("no_proxy"))
        .cloned()
        .unwrap_or_default();
    let bypasses_cgnat = no_proxy_covers_tailnet(&no_proxy);

    let hint = if userspace_proxy {
        format!(
            "Proxy points at localhost:1055 (Tailscale userspace SOCKS/HTTP). Use `tailscale ping` instead of system `ping`. See {VPN_DOC}."
        )
    } else if bypasses_cgnat {
        format!(
            "Proxy env is set, and NO_PROXY already mentions Tailscale/CGNAT. Confirm Clash/WARP still bypass 100.64.0.0/10. See {VPN_DOC}."
        )
    } else {
        format!(
            "HTTP(S)_PROXY / ALL_PROXY can steal Tailscale CGNAT traffic (100.64.0.0/10) and MagicDNS (*.ts.net). Add Clash/Mihomo DIRECT rules or WARP split-tunnel excludes, and put 100.64.0.0/10 plus .ts.net in NO_PROXY. See {VPN_DOC}."
        )
    };

    hints.push(NetworkHint {
        name: "proxy-env".into(),
        ok: userspace_proxy || bypasses_cgnat,
        detail: joined,
        hint,
    });
    hints
}

pub fn no_proxy_covers_tailnet(no_proxy: &str) -> bool {
    let lower = no_proxy.to_ascii_lowercase();
    lower.contains("100.64.0.0/10")
        || lower.contains("100.64.")
        || lower.contains(".ts.net")
        || lower.contains("ts.net")
        || lower.contains("100.100.100.100")
}

pub fn parse_tailscale_status(json: &Value) -> TailscaleNet {
    let mut net = TailscaleNet {
        backend_state: json
            .get("BackendState")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        ..TailscaleNet::default()
    };

    if let Some(tun) = json.get("TUN").and_then(|v| v.as_bool()) {
        net.userspace = !tun;
    }

    if let Some(ips) = json
        .pointer("/Self/TailscaleIPs")
        .and_then(|v| v.as_array())
    {
        for ip in ips {
            if let Some(text) = ip.as_str() {
                if text.parse::<Ipv4Addr>().is_ok() {
                    net.ipv4 = Some(text.to_string());
                    break;
                }
            }
        }
    }

    if let Some(peers) = json.get("Peer").and_then(|v| v.as_object()) {
        for peer in peers.values() {
            let online = peer.get("Online").and_then(|v| v.as_bool()).unwrap_or(true);
            if !online {
                continue;
            }
            let cur = peer
                .get("CurAddr")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let relay = peer
                .get("Relay")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !cur.is_empty() {
                net.direct_peers += 1;
            } else if !relay.is_empty() {
                net.derp_peers += 1;
            }
        }
    }
    net
}

pub fn tailscale_hints(net: &TailscaleNet, tun_present: Option<bool>) -> Vec<NetworkHint> {
    let mut hints = Vec::new();
    let userspace = net.userspace || tun_present == Some(false);

    if userspace {
        hints.push(NetworkHint {
            name: "ts-userspace".into(),
            ok: true,
            detail: "Tailscale is in userspace-networking mode (no TUN)".into(),
            hint: format!(
                "System ping cannot reach 100.x peers. Use `tailscale ping <host>`. Fallback: `tailscale up --tun=userspace-networking --socks5-server=localhost:1055`. See {VPN_DOC}."
            ),
        });
    } else if net.ipv4.is_some() || net.backend_state == "Running" {
        hints.push(NetworkHint {
            name: "ts-userspace".into(),
            ok: true,
            detail: "kernel TUN networking".into(),
            hint: String::new(),
        });
    }

    if net.derp_peers > 0 && net.direct_peers == 0 {
        hints.push(NetworkHint {
            name: "ts-path".into(),
            ok: true,
            detail: format!(
                "DERP relay only ({} peer(s) on DERP, 0 direct)",
                net.derp_peers
            ),
            hint: format!(
                "Peers are reaching this node through DERP, not a direct path. A full-tunnel VPN, Clash TUN, or WARP often causes that. Bypass 100.64.0.0/10 and *.ts.net. See {VPN_DOC}."
            ),
        });
    } else if net.direct_peers > 0 {
        hints.push(NetworkHint {
            name: "ts-path".into(),
            ok: true,
            detail: format!(
                "direct {} / DERP {}",
                net.direct_peers, net.derp_peers
            ),
            hint: if net.derp_peers > 0 {
                format!("Some peers are on DERP. If that is unexpected, check VPN coexistence in {VPN_DOC}.")
            } else {
                String::new()
            },
        });
    }

    if let Some(ip) = &net.ipv4 {
        if let Ok(addr) = ip.parse::<Ipv4Addr>() {
            if !is_cgnat(addr) {
                hints.push(NetworkHint {
                    name: "ts-cgnat".into(),
                    ok: false,
                    detail: format!("Tailscale IPv4 {ip} is outside 100.64.0.0/10"),
                    hint: format!("Tailscale IPv4 addresses live in 100.64.0.0/10. See {VPN_DOC}."),
                });
            }
        }
    }

    hints
}

pub fn is_cgnat(addr: Ipv4Addr) -> bool {
    let octets = addr.octets();
    octets[0] == 100 && (64..=127).contains(&octets[1])
}

pub fn live_tailscale_status() -> Option<Value> {
    let output = Command::new("tailscale")
        .args(["status", "--json"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

pub fn tun_device_present() -> Option<bool> {
    if cfg!(target_os = "linux") {
        Some(std::path::Path::new("/sys/class/net/tailscale0").exists())
    } else {
        None
    }
}

fn redact_proxy(value: &str) -> String {
    // Never echo credentials that may sit in user:pass@host proxy URLs.
    if let Some((scheme, rest)) = value.split_once("://") {
        if let Some((_, host)) = rest.rsplit_once('@') {
            return format!("{scheme}://***@{host}");
        }
    }
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn proxy_env_hints_point_at_vpn_doc() {
        let mut env = BTreeMap::new();
        env.insert("HTTP_PROXY".into(), "http://127.0.0.1:7890".into());
        env.insert(
            "HTTPS_PROXY".into(),
            "http://user:secret@127.0.0.1:7890".into(),
        );
        let hints = proxy_hints(&env);
        assert_eq!(hints.len(), 1);
        assert!(!hints[0].ok);
        assert!(hints[0].detail.contains("HTTP_PROXY"));
        assert!(hints[0].detail.contains("***@127.0.0.1:7890"));
        assert!(!hints[0].detail.contains("secret"));
        assert!(hints[0].hint.contains(VPN_DOC));
        assert!(hints[0].hint.contains("100.64.0.0/10"));
    }

    #[test]
    fn no_proxy_cgnat_is_accepted() {
        let mut env = BTreeMap::new();
        env.insert("ALL_PROXY".into(), "socks5://127.0.0.1:7890".into());
        env.insert("NO_PROXY".into(), "localhost,100.64.0.0/10,.ts.net".into());
        let hints = proxy_hints(&env);
        assert!(hints[0].ok);
        assert!(hints[0].hint.contains(VPN_DOC));
    }

    #[test]
    fn userspace_proxy_port_is_detected() {
        let mut env = BTreeMap::new();
        env.insert("ALL_PROXY".into(), "socks5://localhost:1055/".into());
        let hints = proxy_hints(&env);
        assert!(hints[0].ok);
        assert!(hints[0].hint.contains("tailscale ping"));
        assert!(hints[0].hint.contains(VPN_DOC));
    }

    #[test]
    fn tailscale_json_detects_derp_and_userspace() {
        let json = json!({
            "BackendState": "Running",
            "TUN": false,
            "Self": { "TailscaleIPs": ["100.101.102.103", "fd7a:115c:a1e0::1"] },
            "Peer": {
                "n1": { "Online": true, "CurAddr": "", "Relay": "nyc" },
                "n2": { "Online": false, "CurAddr": "", "Relay": "sfo" }
            }
        });
        let net = parse_tailscale_status(&json);
        assert_eq!(net.ipv4.as_deref(), Some("100.101.102.103"));
        assert!(net.userspace);
        assert_eq!(net.derp_peers, 1);
        assert_eq!(net.direct_peers, 0);
        let hints = tailscale_hints(&net, Some(false));
        assert!(hints
            .iter()
            .any(|h| h.name == "ts-userspace" && h.hint.contains("tailscale ping")));
        assert!(hints
            .iter()
            .any(|h| h.name == "ts-path" && h.hint.contains(VPN_DOC)));
        assert!(is_cgnat("100.101.102.103".parse().unwrap()));
        assert!(!is_cgnat("192.168.1.1".parse().unwrap()));
    }

    #[test]
    fn direct_peer_path_is_reported() {
        let json = json!({
            "BackendState": "Running",
            "TUN": true,
            "Self": { "TailscaleIPs": ["100.64.12.34"] },
            "Peer": {
                "n1": { "Online": true, "CurAddr": "203.0.113.9:41641", "Relay": "nyc" }
            }
        });
        let net = parse_tailscale_status(&json);
        assert!(!net.userspace);
        assert_eq!(net.direct_peers, 1);
        let hints = tailscale_hints(&net, Some(true));
        assert!(hints.iter().any(|h| h.detail.contains("direct 1")));
    }
}
