use crate::vibe::AgentState;
#[cfg(unix)]
use std::fs::OpenOptions;
use std::io::Write;

pub fn herdr_state(state: AgentState) -> &'static str {
    match state {
        AgentState::Working => "working",
        AgentState::Blocked => "blocked",
        AgentState::Ready => "done",
    }
}

pub fn encode_osc7501(state: AgentState, app: &str, summary: &str) -> String {
    let mut fields = vec![
        format!("state={}", herdr_state(state)),
        format!("app={}", sanitize_field(app)),
    ];
    if state == AgentState::Blocked {
        fields.push("kind=question".into());
    }
    if !summary.is_empty() {
        fields.push(format!("msg={}", b64(summary.as_bytes())));
        fields.push(format!("title={}", b64(summary.as_bytes())));
    }
    format!("\x1b]7501;{}\x1b\\", fields.join(":"))
}

pub fn emit_osc7501(state: AgentState, app: &str, summary: &str) {
    let seq = encode_osc7501(state, app, summary);
    let _ = std::io::stderr().write_all(seq.as_bytes());
    let _ = std::io::stderr().flush();
    #[cfg(unix)]
    if let Ok(mut tty) = OpenOptions::new().write(true).open("/dev/tty") {
        let _ = tty.write_all(seq.as_bytes());
        let _ = tty.flush();
    }
}

fn sanitize_field(raw: &str) -> String {
    raw.chars()
        .map(|c| if c == ':' || c == '\x1b' { '-' } else { c })
        .collect()
}

fn b64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < bytes.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_ready_to_done() {
        assert_eq!(herdr_state(AgentState::Working), "working");
        assert_eq!(herdr_state(AgentState::Blocked), "blocked");
        assert_eq!(herdr_state(AgentState::Ready), "done");
    }

    #[test]
    fn encodes_osc_7501() {
        let seq = encode_osc7501(AgentState::Ready, "jubit", "HUD is ready");
        assert!(seq.starts_with("\x1b]7501;"));
        assert!(seq.contains("state=done"));
        assert!(seq.contains("app=jubit"));
        assert!(seq.ends_with("\x1b\\"));
    }
}
