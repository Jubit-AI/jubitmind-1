#!/usr/bin/env bash
# Idempotent MacBook setup for the JubitMind executive desk.
set -euo pipefail

echo "JubitMind Mac setup"
echo "-------------------"

if ! command -v brew >/dev/null 2>&1; then
  echo "Installing Homebrew..."
  /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
  if [[ -x /opt/homebrew/bin/brew ]]; then
    eval "$(/opt/homebrew/bin/brew shellenv)"
  fi
fi

echo "Installing Tailscale..."
brew install --cask tailscale || true

if [[ "${JUBIT_SKIP_HERDR:-}" != "1" ]]; then
  echo "Installing optional Herdr desktop app..."
  brew install --cask herdr-app || echo "Herdr app cask skipped (optional)."
fi

SSH_DIR="${HOME}/.ssh"
CONFIG="${SSH_DIR}/config"
mkdir -p "$SSH_DIR"
chmod 700 "$SSH_DIR"
touch "$CONFIG"
chmod 600 "$CONFIG"

if grep -qE '^Host[[:space:]]+rtx-wsl$' "$CONFIG"; then
  echo "SSH host rtx-wsl already present in ~/.ssh/config"
else
  cat >> "$CONFIG" <<'EOF'

Host rtx-wsl
  HostName rtx-wsl
  User ubuntu
  ForwardAgent yes
EOF
  echo "Added Host rtx-wsl to ~/.ssh/config"
  echo "Edit HostName if your Tailscale machine name is different."
fi

echo
echo "Mac setup finished. Next: tailscale up, then ssh rtx-wsl"
