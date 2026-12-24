#!/usr/bin/env bash
# Idempotent Ubuntu 24.04 setup for the JubitMind engine room.
set -euo pipefail

echo "JubitMind WSL setup (Ubuntu 24.04)"
echo "----------------------------------"

need_cmd() { command -v "$1" >/dev/null 2>&1; }

sudo apt-get update -y
sudo apt-get install -y git curl unzip tmux ca-certificates gnupg

if ! need_cmd node || ! node --version | grep -q '^v22\.'; then
  echo "Installing Node 22..."
  curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
  sudo apt-get install -y nodejs
else
  echo "Node 22 already present: $(node --version)"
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
    echo "Installing Tailscale inside WSL..."
    curl -fsSL https://tailscale.com/install.sh | sh
  fi
  echo "Starting Tailscale SSH inside WSL (Windows host has no Tailscale)..."
  sudo tailscale up --ssh
fi

if [[ "${JUBIT_SKIP_HERDR:-}" != "1" ]]; then
  if need_cmd hc || need_cmd herdr; then
    echo "Herdr already installed."
  else
    echo "Installing optional Herdr Core..."
    curl -fsSL https://releases.herdr.dev/core/install.sh | sh || {
      echo "Herdr Core install skipped (optional)."
    }
  fi
fi

echo "Installing subscription CLIs..."
if need_cmd npm; then
  sudo npm install -g @opencode/cli @openai/codex
else
  echo "npm not found; install Node 22 first."
fi

if ! grep -q 'jubit wt' "${HOME}/.bashrc" 2>/dev/null; then
  cat >> "${HOME}/.bashrc" <<'EOF'

# JubitMind: start a sibling worktree + agent
wt() { jubit wt "$@"; }
EOF
  echo "Added wt() helper to ~/.bashrc"
else
  echo "wt() helper already in ~/.bashrc"
fi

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
echo "WSL setup finished. Sign in to your agents next (see README)."
