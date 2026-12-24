use crate::doctor::{render_human as render_doctor, run_doctor};
use crate::hook::{apply_hook, parse_payload, HookAgent};
use crate::init::{default_home, render_human as render_init, run_init, InitRequest};
use crate::logs::{peek_logs_default, render_human as render_logs};
use crate::notify::maybe_notify;
use crate::osc::emit_osc7501;
use crate::serve::{apply_reply, run_server_with_options, SecurityConfig};
use crate::status::{default_scan_roots, discover, render_human};
use crate::up::{run_up, UpRequest};
use crate::vibe::{read_status, write_status, AgentState};
use crate::wt::{create_worktree, WtRequest};
use clap::{Parser, Subcommand};
use std::io::{self, Read};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "jubit", version, about = "JubitMind Subscription Fleet OS")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Check GPU, Tailscale, tools, and subscription CLIs
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Create a sibling worktree and optionally launch an agent in tmux
    Wt {
        task: String,
        #[arg(short = 'a', long)]
        agent: Option<String>,
        #[arg(long)]
        lane: Option<String>,
        #[arg(long, default_value = "origin/main")]
        base: String,
        #[arg(long)]
        no_launch: bool,
    },
    /// Show sibling worktree agent status
    Status {
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        watch: bool,
        #[arg(long)]
        json: bool,
    },
    /// Translate an agent hook event into .vibe/status.json
    Hook {
        agent: String,
        event: String,
        #[arg(long, default_value = ".")]
        worktree: PathBuf,
        /// Optional JSON payload (Codex notify passes JSON as the last argument)
        payload: Option<String>,
    },
    /// Set this worktree's status directly
    Set {
        state: String,
        #[arg(short = 'm', long)]
        summary: Option<String>,
        #[arg(long)]
        preview: Option<String>,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long)]
        lane: Option<String>,
    },
    /// Send a reply into a task tmux session
    Reply {
        task: String,
        message: String,
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Serve the Tailscale PWA cockpit
    Serve {
        #[arg(long, default_value = "127.0.0.1:7878")]
        bind: String,
        #[arg(long)]
        root: Option<PathBuf>,
        /// Allow private LAN IPs outside Tailscale CGNAT when bound on 0.0.0.0
        #[arg(long)]
        allow_lan: bool,
    },
    /// Scaffold vibe.toml, .vibe/, AGENTS.md, and optional hook configs
    Init {
        #[arg(long)]
        force: bool,
        /// Merge hook configs into the current user's agent settings
        #[arg(long)]
        install_hooks: bool,
    },
    /// Preflight, print phone URLs + QR, then start the cockpit
    Up {
        #[arg(long, default_value = "127.0.0.1:7878")]
        bind: String,
        #[arg(long)]
        root: Option<PathBuf>,
        /// Fire a test ntfy ping when JUBIT_NTFY_TOPIC is set
        #[arg(long)]
        ntfy_test: bool,
        /// Allow private LAN IPs outside Tailscale CGNAT when bound on 0.0.0.0
        #[arg(long)]
        allow_lan: bool,
    },
    /// Peek the last N lines of a task tmux pane
    Logs {
        task: String,
        #[arg(long, default_value_t = 30)]
        lines: usize,
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

pub fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Doctor { json } => {
            let report = run_doctor();
            if json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                print!("{}", render_doctor(&report));
            }
            Ok(())
        }
        Commands::Wt {
            task,
            agent,
            lane,
            base,
            no_launch,
        } => {
            let dest = create_worktree(&WtRequest {
                task,
                agent,
                lane,
                base,
                launch: !no_launch,
            })?;
            println!("Created {}", dest.display());
            Ok(())
        }
        Commands::Status { root, watch, json } => {
            loop {
                let roots = default_scan_roots(root.as_deref());
                let report = discover(&roots);
                if json {
                    println!("{}", serde_json::to_string_pretty(&report).unwrap());
                } else {
                    if watch {
                        print!("\x1b[2J\x1b[H");
                    }
                    print!("{}", render_human(&report));
                }
                if !watch {
                    break;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
            Ok(())
        }
        Commands::Hook {
            agent,
            event,
            worktree,
            payload,
        } => {
            let agent = HookAgent::parse(&agent)?;
            let mut stdin = String::new();
            let _ = io::stdin().read_to_string(&mut stdin);
            let value = parse_payload(&stdin, payload.as_deref());
            apply_hook(&worktree, agent, &event, &value)?;
            Ok(())
        }
        Commands::Set {
            state,
            summary,
            preview,
            agent,
            lane,
        } => {
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            let mut status = read_status(&cwd).unwrap_or_else(|_| {
                crate::vibe::StatusFile::new(
                    agent.clone().unwrap_or_else(|| "claude".into()),
                    lane.clone().unwrap_or_default(),
                    AgentState::Working,
                    "",
                    "",
                    "",
                )
            });
            let previous = status.state;
            status.state = AgentState::parse(&state)?;
            if let Some(summary) = summary {
                status.summary = summary;
            }
            if let Some(preview) = preview {
                status.preview_url = preview;
            }
            if let Some(agent) = agent {
                status.agent = agent;
            }
            if let Some(lane) = lane {
                status.lane = lane;
            }
            status.touch();
            write_status(&cwd, &status)?;
            emit_osc7501(status.state, "jubit", &status.summary);
            maybe_notify(&cwd, Some(previous), &status);
            println!(
                "{} {} — {}",
                status.state.emoji(),
                status.state.as_str(),
                status.summary
            );
            Ok(())
        }
        Commands::Reply {
            task,
            message,
            root,
        } => {
            let roots = default_scan_roots(root.as_deref());
            apply_reply(&roots, &task, &message)?;
            println!("Sent reply to {task}");
            Ok(())
        }
        Commands::Serve {
            bind,
            root,
            allow_lan,
        } => {
            let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
            let security = SecurityConfig::from_env(allow_lan);
            rt.block_on(run_server_with_options(&bind, root, security))
        }
        Commands::Init {
            force,
            install_hooks,
        } => {
            let repo = std::env::current_dir().map_err(|e| e.to_string())?;
            let report = run_init(&InitRequest {
                force,
                install_hooks,
                repo,
                home: default_home(),
            })?;
            print!("{}", render_init(&report));
            Ok(())
        }
        Commands::Up {
            bind,
            root,
            ntfy_test,
            allow_lan,
        } => run_up(UpRequest {
            bind,
            root,
            ntfy_test,
            allow_lan,
        }),
        Commands::Logs { task, lines, root } => {
            let peek = peek_logs_default(root.as_deref(), &task, lines)?;
            print!("{}", render_logs(&peek));
            Ok(())
        }
    }
}
