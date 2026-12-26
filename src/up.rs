use crate::doctor::{is_wsl, subscription_key_warnings, tailscale_dns_name, tailscale_ipv4};
use crate::notify::ping_ntfy_test;
use crate::qr::ascii_qr;
use crate::serve::{run_server_with_options, SecurityConfig};
use std::net::SocketAddr;
use std::path::PathBuf;

pub struct UpRequest {
    pub bind: String,
    pub root: Option<PathBuf>,
    pub ntfy_test: bool,
    pub allow_lan: bool,
}

pub fn run_up(req: UpRequest) -> Result<(), String> {
    let banner = preflight(&req)?;
    print!("{banner}");
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let security = SecurityConfig::from_env(req.allow_lan);
    rt.block_on(run_server_with_options(&req.bind, req.root, security))
}

pub fn preflight(req: &UpRequest) -> Result<String, String> {
    let addr: SocketAddr = req
        .bind
        .parse()
        .map_err(|e| format!("invalid bind address '{}': {e}", req.bind))?;
    let port = addr.port();
    let mut out = String::from("jubit up\n========\n");

    let key_warnings = subscription_key_warnings();
    if key_warnings.is_empty() {
        out.push_str(
            "ok  No provider API keys exported (Claude / Codex / Grok / Cursor subscription billing stays intact)\n",
        );
    } else {
        for warning in key_warnings {
            out.push_str(&format!("! {warning}\n"));
        }
    }

    if is_wsl() {
        out.push_str("note  This shell is WSL. Keep Tailscale on only one side: Windows host OR WSL, never both.\n");
    }

    let ts_ip = tailscale_ipv4();
    match &ts_ip {
        Some(ip) => out.push_str(&format!("ok  Tailscale IPv4 {ip}\n")),
        None => out.push_str(
            "miss Tailscale IPv4 — phones cannot reach this cockpit until Tailscale is up.\n     Hint: tailscale up   (on Windows+WSL, do this on the Windows host only)\n",
        ),
    }

    if req.ntfy_test {
        match ping_ntfy_test() {
            Ok(msg) => out.push_str(&format!("ok  {msg}\n")),
            Err(msg) => out.push_str(&format!("note  {msg}\n")),
        }
    }

    let local = format!("http://127.0.0.1:{port}");
    out.push_str(&format!("\nLocal cockpit     {local}\n"));
    if addr.ip().is_unspecified() {
        out.push_str(&format!("Bound on          http://0.0.0.0:{port}\n"));
    } else if !addr.ip().is_loopback() {
        out.push_str(&format!("Bound on          http://{addr}\n"));
    }

    let phone_url = if let Some(ip) = ts_ip.as_ref() {
        let url = format!("http://{ip}:{port}");
        out.push_str(&format!("Tailscale URL     {url}\n"));
        if addr.ip().is_loopback() {
            out.push_str(
                "                  This bind is localhost-only. For the Tailscale IP URL, re-run:\n                  jubit up --bind 0.0.0.0:7878\n",
            );
        }
        url
    } else {
        local.clone()
    };

    out.push_str(&format!("HTTPS (phones)    tailscale serve --bg {port}\n"));
    if let Some(dns) = tailscale_dns_name() {
        let https = format!("https://{dns}");
        out.push_str(&format!("                  {https}\n"));
    } else {
        out.push_str(
            "                  then open the HTTPS URL Tailscale prints, for example https://rtx-wsl.tailnet-name.ts.net\n",
        );
    }

    let qr_target = if addr.ip().is_loopback() {
        tailscale_dns_name()
            .map(|dns| format!("https://{dns}"))
            .unwrap_or(phone_url)
    } else {
        phone_url
    };
    out.push_str(&format!("\nScan this on iPhone / iPad:\n{qr_target}\n\n"));
    match ascii_qr(&qr_target) {
        Ok(qr) => out.push_str(&qr),
        Err(err) => out.push_str(&format!("(QR unavailable: {err})\n")),
    }
    out.push('\n');
    out.push_str("Starting cockpit…  Ctrl+C to stop.\n\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflight_prints_local_url_and_qr() {
        let banner = preflight(&UpRequest {
            bind: "127.0.0.1:7878".into(),
            root: None,
            ntfy_test: false,
            allow_lan: false,
        })
        .unwrap();
        assert!(banner.contains("http://127.0.0.1:7878"));
        assert!(banner.contains("tailscale serve --bg 7878"));
        assert!(banner.contains('#'));
        assert!(banner.contains("Scan this on iPhone"));
    }
}
