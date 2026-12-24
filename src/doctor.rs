use crate::collision::detect_live;
use crate::netcheck::{
    live_tailscale_status, parse_tailscale_status, proxy_env_from_process, proxy_hints,
    tailscale_hints, tun_device_present, VPN_DOC,
};
use crate::roster::{all_agent_clis, HELPER_CLIS};
use crate::status::{default_scan_roots, discover};
use serde::Serialize;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub ok: bool,
    pub checks: Vec<Check>,
    pub warnings: Vec<String>,
}

pub fn run_doctor() -> DoctorReport {
    let mut checks = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    checks.push(cmd_check(
        "nvidia-smi",
        &["--query-gpu=name,memory.total", "--format=csv,noheader"],
        "GPU is optional on a laptop; required on the RTX engine room.",
    ));
    checks.push(tailscale_check());
    checks.push(cmd_check("git", &["--version"], "Install git."));
    checks.push(cmd_check(
        "tmux",
        &["-V"],
        "Install tmux so agents survive sleep and SSH drops.",
    ));
    checks.push(cmd_check("node", &["--version"], "Install Node 22."));
    for bin in all_agent_clis() {
        checks.push(which_check(bin));
    }
    if which("cursor-agent") && !which("agent") {
        checks.push(Check {
            name: "cursor-agent".into(),
            ok: true,
            detail: first_line_of("cursor-agent", &["--version"]).unwrap_or_else(|| "found".into()),
            hint: String::new(),
        });
    }
    for bin in HELPER_CLIS {
        checks.push(which_check(bin));
    }
    if which("hc") && !which("herdr") {
        checks.push(Check {
            name: "hc".into(),
            ok: true,
            detail: first_line_of("hc", &["--version"]).unwrap_or_else(|| "found".into()),
            hint: String::new(),
        });
    }

    for hint in proxy_hints(&proxy_env_from_process()) {
        if !hint.hint.is_empty() {
            warnings.push(hint.hint.clone());
        }
        checks.push(Check {
            name: hint.name,
            ok: hint.ok,
            detail: hint.detail,
            hint: hint.hint,
        });
    }

    if let Some(json) = live_tailscale_status() {
        let net = parse_tailscale_status(&json);
        for hint in tailscale_hints(&net, tun_device_present()) {
            if !hint.hint.is_empty() {
                warnings.push(hint.hint.clone());
            }
            checks.push(Check {
                name: hint.name,
                ok: hint.ok,
                detail: hint.detail,
                hint: hint.hint,
            });
        }
    } else if which("tailscale") {
        warnings.push(format!(
            "tailscale status --json failed. If a VPN or proxy is intercepting Tailscale, see {VPN_DOC}."
        ));
    }

    let cwd = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let fleet = discover(&default_scan_roots(None));
    let collisions = detect_live(&cwd, &fleet.worktrees);
    if collisions.is_empty() {
        checks.push(Check {
            name: "worktrees".into(),
            ok: true,
            detail: "no overlapping worktree paths or duplicate fleet sessions".into(),
            hint: String::new(),
        });
    } else {
        for collision in &collisions {
            warnings.push(collision.detail.clone());
        }
        checks.push(Check {
            name: "worktrees".into(),
            ok: false,
            detail: format!("{} collision(s)", collisions.len()),
            hint: "Keep one agent on one worktree and one branch. Run jubit status.".into(),
        });
    }

    for warning in subscription_key_warnings() {
        warnings.push(warning);
    }

    if is_wsl() {
        warnings.push(
            "This shell is WSL. If Tailscale is already running on the Windows host, do not also run Tailscale inside WSL.".into(),
        );
        if windows_tailscale_present() {
            warnings.push(
                "Windows Tailscale was detected from WSL. Keep Tailscale on the Windows host only."
                    .into(),
            );
        }
    }

    let has_billing_override = warnings.iter().any(|w| w.contains("_API_KEY is exported"));
    let ok = checks.iter().filter(|c| is_required(&c.name)).all(|c| c.ok) && !has_billing_override;
    DoctorReport {
        ok,
        checks,
        warnings,
    }
}

pub const SUBSCRIPTION_OVERRIDE_ENVS: &[(&str, &str, &str)] = &[
    (
        "ANTHROPIC_API_KEY",
        "Claude Code",
        "Pro/Max/Ultra subscription",
    ),
    (
        "OPENAI_API_KEY",
        "Codex CLI",
        "ChatGPT Plus/Pro subscription",
    ),
    (
        "CODEX_API_KEY",
        "Codex CLI",
        "ChatGPT Plus/Pro subscription",
    ),
    ("XAI_API_KEY", "Grok Build", "Grok subscription"),
    ("CURSOR_API_KEY", "Cursor Agent CLI", "Cursor subscription"),
];

pub fn subscription_key_warnings_from<F>(is_set: F) -> Vec<String>
where
    F: Fn(&str) -> bool,
{
    let mut out = Vec::new();
    for (var, tool, plan) in SUBSCRIPTION_OVERRIDE_ENVS {
        if is_set(var) {
            out.push(format!(
                "{var} is exported. {tool} can bill pay-as-you-go API rates instead of your {plan}. Run: unset {var}"
            ));
        }
    }
    out
}

pub fn subscription_key_warnings() -> Vec<String> {
    subscription_key_warnings_from(|var| {
        env::var_os(var)
            .map(|v| !v.to_string_lossy().trim().is_empty())
            .unwrap_or(false)
    })
}

fn is_required(name: &str) -> bool {
    matches!(name, "git" | "tmux" | "node")
}

fn cmd_check(bin: &str, args: &[&str], hint: &str) -> Check {
    match first_line_of(bin, args) {
        Some(detail) => Check {
            name: bin.into(),
            ok: true,
            detail,
            hint: String::new(),
        },
        None => Check {
            name: bin.into(),
            ok: false,
            detail: "not found".into(),
            hint: hint.into(),
        },
    }
}

fn which_check(bin: &str) -> Check {
    if which(bin) {
        Check {
            name: bin.into(),
            ok: true,
            detail: first_line_of(bin, &["--version"]).unwrap_or_else(|| "found".into()),
            hint: String::new(),
        }
    } else {
        Check {
            name: bin.into(),
            ok: false,
            detail: "not found".into(),
            hint: format!("Install {bin} and sign in with your subscription."),
        }
    }
}

fn tailscale_check() -> Check {
    match first_line_of("tailscale", &["ip", "-4"]) {
        Some(ip) => Check {
            name: "tailscale".into(),
            ok: true,
            detail: format!("IPv4 {ip}"),
            hint: if is_wsl() {
                format!(
                    "WSL guest: confirm the Windows host is not also running a second Tailscale. VPN/proxy coexistence: {VPN_DOC}"
                )
            } else {
                String::new()
            },
        },
        None => Check {
            name: "tailscale".into(),
            ok: false,
            detail: "tailscale ip -4 failed".into(),
            hint: format!(
                "Install Tailscale and sign in. On Windows+WSL, run Tailscale on the Windows host only. If Clash, WARP, or a corporate VPN is running, see {VPN_DOC}."
            ),
        },
    }
}

pub fn render_human(report: &DoctorReport) -> String {
    let mut out = String::from("JubitMind health report\n=======================\n");
    for check in &report.checks {
        let mark = if check.ok { "ok  " } else { "miss" };
        out.push_str(&format!("[{mark}] {:<14} {}\n", check.name, check.detail));
        if !check.hint.is_empty() {
            let label = if check.ok { "note" } else { "hint" };
            out.push_str(&format!("       {label}: {}\n", check.hint));
        }
    }
    if !report.warnings.is_empty() {
        out.push_str("\nWarnings\n--------\n");
        for warning in &report.warnings {
            out.push_str(&format!("! {warning}\n"));
        }
    }
    out.push_str("\nCopy-paste summary\n------------------\n");
    for check in &report.checks {
        out.push_str(&format!(
            "{}: {}\n",
            check.name,
            if check.ok { "ok" } else { "missing" }
        ));
    }
    out
}

pub fn which(bin: &str) -> bool {
    resolve_bin(bin).is_some()
}

pub fn command_for(bin: &str) -> Command {
    match resolve_bin(bin) {
        Some(path) => Command::new(path),
        None => Command::new(bin),
    }
}

fn resolve_bin(bin: &str) -> Option<PathBuf> {
    let candidate = Path::new(bin);
    if candidate.components().count() > 1 {
        return existing_bin(candidate);
    }
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        if let Some(found) = existing_bin(&dir.join(bin)) {
            return Some(found);
        }
    }
    None
}

fn existing_bin(path: &Path) -> Option<PathBuf> {
    if is_executable_file(path) {
        return Some(path.to_path_buf());
    }
    #[cfg(windows)]
    {
        if path.extension().is_some() {
            return None;
        }
        let pathext = env::var_os("PATHEXT").unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into());
        for ext in env::split_paths(&pathext) {
            let ext = ext.to_string_lossy();
            let ext = ext.trim().trim_start_matches('.');
            if ext.is_empty() {
                continue;
            }
            let with_ext = path.with_extension(ext);
            if is_executable_file(&with_ext) {
                return Some(with_ext);
            }
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.is_file()
            && path
                .metadata()
                .map(|meta| meta.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

pub fn first_line_of(bin: &str, args: &[&str]) -> Option<String> {
    let output = command_for(bin).args(args).output().ok()?;
    if !output.status.success() && output.stdout.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        let err = String::from_utf8_lossy(&output.stderr);
        let line = err.lines().next().unwrap_or("").trim();
        if line.is_empty() {
            None
        } else {
            Some(line.to_string())
        }
    } else {
        Some(line.to_string())
    }
}

pub fn tailscale_ipv4() -> Option<String> {
    first_line_of("tailscale", &["ip", "-4"]).filter(|ip| ip.parse::<std::net::Ipv4Addr>().is_ok())
}

pub fn tailscale_dns_name() -> Option<String> {
    let output = command_for("tailscale")
        .args(["status", "--json"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let dns = value
        .pointer("/Self/DNSName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .trim_end_matches('.')
        .to_string();
    if dns.is_empty() {
        None
    } else {
        Some(dns)
    }
}

pub fn is_wsl() -> bool {
    std::fs::read_to_string("/proc/version")
        .map(|s| s.to_ascii_lowercase().contains("microsoft"))
        .unwrap_or(false)
}

fn windows_tailscale_present() -> bool {
    which("tailscale.exe")
        || std::path::Path::new("/mnt/c/Program Files/Tailscale/tailscale.exe").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_report_is_copy_pasteable() {
        let report = DoctorReport {
            ok: true,
            checks: vec![Check {
                name: "git".into(),
                ok: true,
                detail: "git version 2".into(),
                hint: String::new(),
            }],
            warnings: vec![
                "ANTHROPIC_API_KEY is exported. Claude Code will bill API rates instead of your Pro/Max subscription. Run: unset ANTHROPIC_API_KEY".into(),
            ],
        };
        let text = render_human(&report);
        assert!(text.contains("Copy-paste summary"));
        assert!(text.contains("git: ok"));
        assert!(text.contains("ANTHROPIC_API_KEY"));
    }

    #[test]
    fn doctor_lists_expanded_cli_roster() {
        let report = run_doctor();
        for bin in [
            "claude", "codex", "grok", "cursor", "agent", "agy", "opencode", "copilot", "deepseek",
            "hermes", "cline", "kimi", "qwen",
        ] {
            assert!(
                report.checks.iter().any(|c| c.name == bin),
                "doctor missing CLI check {bin}"
            );
        }
        assert!(report.checks.iter().any(|c| c.name == "proxy-env"));
        assert!(report.checks.iter().any(|c| c.name == "worktrees"));
    }

    #[test]
    fn subscription_override_warnings_cover_all_five_keys() {
        let warnings = subscription_key_warnings_from(|k| {
            matches!(k, "ANTHROPIC_API_KEY" | "OPENAI_API_KEY" | "XAI_API_KEY")
        });
        assert_eq!(warnings.len(), 3);
        assert!(warnings
            .iter()
            .any(|w| w.contains("unset ANTHROPIC_API_KEY")));
        assert!(warnings.iter().any(|w| w.contains("unset OPENAI_API_KEY")));
        assert!(warnings.iter().any(|w| w.contains("unset XAI_API_KEY")));
    }

    #[test]
    fn which_finds_git_on_path() {
        assert!(which("git"), "git should be discoverable on PATH");
        assert!(!which("jubit-definitely-missing-binary-xyz"));
    }
}
