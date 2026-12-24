#!/usr/bin/env bash
# Idempotent Ubuntu 24.04 setup for the JubitMind engine room.
# Default is --check (read-only). Pass --apply to install packages or write files.
set -euo pipefail

MODE="check"
for arg in "$@"; do
  case "$arg" in
    --check) MODE="check" ;;
    --apply) MODE="apply" ;;
    -h|--help)
      echo "Usage: bash wsl-setup.sh [--check|--apply]"
      echo "  --check  read-only dry run (default)"
      echo "  --apply  install packages and write ~/.tmux.conf / ~/.bashrc helpers"
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      echo "Usage: bash wsl-setup.sh [--check|--apply]" >&2
      exit 2
      ;;
  esac
done

echo "JubitMind WSL setup (Ubuntu 24.04)  mode=${MODE}"
echo "----------------------------------"

need_cmd() { command -v "$1" >/dev/null 2>&1; }

would() { echo "check: would $*"; }
did() { echo "apply: $*"; }

ensure_tmux_conf() {
  local conf="${HOME}/.tmux.conf"
  local line='set -g allow-passthrough on'
  if [[ -f "$conf" ]] && grep -qF "$line" "$conf"; then
    echo "~/.tmux.conf already has allow-passthrough on"
    return
  fi
  if [[ "$MODE" == "check" ]]; then
    would "append '$line' to ~/.tmux.conf (Herdr OSC 7501)"
    return
  fi
  touch "$conf"
  printf '\n# JubitMind / Herdr OSC 7501\n%s\n' "$line" >> "$conf"
  did "updated ~/.tmux.conf"
}

if [[ "$MODE" == "check" ]]; then
  echo "Read-only check. Re-run with --apply to install packages or write files."
  echo
  for bin in git curl unzip tmux; do
    if need_cmd "$bin"; then
      echo "ok   $bin"
    else
      would "apt-get install $bin"
    fi
  done
  if need_cmd node && node --version | grep -q '^v22\.'; then
    echo "ok   Node $(node --version)"
  else
    would "install Node 22"
  fi
else
  sudo apt-get update -y
  sudo apt-get install -y git curl unzip tmux ca-certificates gnupg

  if ! need_cmd node || ! node --version | grep -q '^v22\.'; then
    echo "Installing Node 22..."
    curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
    sudo apt-get install -y nodejs
  else
    echo "Node 22 already present: $(node --version)"
  fi
fi

windows_tailscale=0
if need_cmd tailscale.exe || [[ -x "/mnt/c/Program Files/Tailscale/tailscale.exe" ]]; then
  windows_tailscale=1
fi

if [[ "$windows_tailscale" -eq 1 ]]; then
  echo
  echo "WARNING: Tailscale is already installed on the Windows host."
  echo "Do NOT run Tailscale inside WSL2 at the same time."
  echo "Skipping 'tailscale up --ssh' inside Ubuntu."
  echo
else
  if ! need_cmd tailscale; then
    if [[ "$MODE" == "check" ]]; then
      would "install Tailscale inside WSL"
    else
      echo "Installing Tailscale inside WSL..."
      curl -fsSL https://tailscale.com/install.sh | sh
    fi
  fi
  if [[ "$MODE" == "check" ]]; then
    would "run: sudo tailscale up --ssh   (Windows host has no Tailscale)"
  else
    echo "Starting Tailscale SSH inside WSL (Windows host has no Tailscale)..."
    sudo tailscale up --ssh
  fi
fi

if [[ "${JUBIT_SKIP_HERDR:-}" != "1" ]]; then
  if need_cmd hc || need_cmd herdr; then
    echo "Herdr already installed."
  elif [[ "$MODE" == "check" ]]; then
    would "install optional Herdr Core"
  else
    echo "Installing optional Herdr Core..."
    curl -fsSL https://releases.herdr.dev/core/install.sh | sh || {
      echo "Herdr Core install skipped (optional)."
    }
  fi
fi

if need_cmd npm; then
  if [[ "$MODE" == "check" ]]; then
    would "npm install -g @opencode/cli @openai/codex"
  else
    echo "Installing subscription CLIs..."
    sudo npm install -g @opencode/cli @openai/codex
  fi
else
  echo "npm not found; install Node 22 first."
fi

if ! grep -q 'jubit wt' "${HOME}/.bashrc" 2>/dev/null; then
  if [[ "$MODE" == "check" ]]; then
    would "append wt() helper to ~/.bashrc"
  else
    cat >> "${HOME}/.bashrc" <<'EOF'

# JubitMind: start a sibling worktree + agent
wt() { jubit wt "$@"; }
EOF
    did "added wt() helper to ~/.bashrc"
  fi
else
  echo "wt() helper already in ~/.bashrc"
fi

HEAP_LINE='export NODE_OPTIONS="${NODE_OPTIONS:+$NODE_OPTIONS }--max-old-space-size=4096"'
if grep -q 'max-old-space-size=4096' "${HOME}/.bashrc" 2>/dev/null; then
  echo "Node 4 GB heap already in ~/.bashrc"
elif [[ "$MODE" == "check" ]]; then
  would "append NODE_OPTIONS 4 GB heap to ~/.bashrc (tsc --noEmit)"
else
  printf '\n# JubitMind: 4 GB Node heap for tsc --noEmit and Playwright\n%s\n' "$HEAP_LINE" >> "${HOME}/.bashrc"
  did "added Node 4 GB heap to ~/.bashrc"
fi

ensure_tmux_conf

if need_cmd jubit; then
  echo
  echo "Running jubit doctor..."
  jubit doctor || true
else
  echo
  echo "jubit is not on PATH yet. Install the release binary:"
  echo "  curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh"
  echo "Or from the repo root: cargo build --release && sudo install -m 755 target/release/jubit /usr/local/bin/jubit"
  echo "Then run: jubit init && jubit doctor && jubit up"
fi

echo
if [[ "$MODE" == "check" ]]; then
  echo "WSL check finished. Re-run with --apply to make changes."
else
  echo "WSL setup finished. Sign in to your agents next (see README)."
fi
