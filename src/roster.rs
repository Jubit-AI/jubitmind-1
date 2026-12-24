//! Subscription CLI roster detected by `jubit doctor` and `jubit init`.
//!
//! Core tools are the original fleet. Extra tools are the Orca-ecosystem
//! CLIs. Detection is PATH-only: no API keys or tokens are read or stored.

/// Core subscription CLIs. Cursor ships as `cursor` and/or `agent`.
pub const CORE_CLIS: &[&str] = &[
    "claude", "codex", "grok", "cursor", "agent", "agy", "opencode",
];

/// Additional CLIs commonly used beside the core fleet.
pub const EXTRA_CLIS: &[&str] = &["copilot", "deepseek", "hermes", "cline", "kimi", "qwen"];

/// Cockpit helpers that are not coding agents.
pub const HELPER_CLIS: &[&str] = &["herdr"];

pub fn all_agent_clis() -> impl Iterator<Item = &'static str> {
    CORE_CLIS.iter().copied().chain(EXTRA_CLIS.iter().copied())
}

pub fn is_known_cli(name: &str) -> bool {
    let needle = name.trim().to_ascii_lowercase();
    all_agent_clis().any(|bin| bin == needle) || needle == "cursor-agent" || needle == "antigravity"
}

pub fn launch_binary(agent: &str) -> String {
    match agent.trim().to_ascii_lowercase().as_str() {
        "cursor" | "cursor-agent" => {
            if crate::doctor::which("agent") {
                "agent".into()
            } else if crate::doctor::which("cursor-agent") {
                "cursor-agent".into()
            } else {
                "agent".into()
            }
        }
        "antigravity" => "agy".into(),
        other if !other.is_empty() => other.into(),
        _ => "claude".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_covers_core_and_orca_clis() {
        for bin in [
            "claude", "codex", "grok", "cursor", "agent", "agy", "opencode",
        ] {
            assert!(CORE_CLIS.contains(&bin), "missing core CLI {bin}");
        }
        for bin in ["copilot", "deepseek", "hermes", "cline", "kimi", "qwen"] {
            assert!(EXTRA_CLIS.contains(&bin), "missing extra CLI {bin}");
        }
        assert!(is_known_cli("kimi"));
        assert!(is_known_cli("Cursor"));
        assert!(!is_known_cli("not-a-real-cli"));
        let detected: Vec<_> = all_agent_clis().collect();
        assert_eq!(detected.len(), CORE_CLIS.len() + EXTRA_CLIS.len());
    }
}
