#!/usr/bin/env bash
# Idempotent MacBook setup for the JubitMind executive desk.
# Default is --check (read-only). Pass --apply to install packages or write files.
set -euo pipefail

MODE="check"
for arg in "$@"; do
  case "$arg" in
    --check) MODE="check" ;;
    --apply) MODE="apply" ;;
    -h|--help)
      echo "Usage: bash mac-setup.sh [--check|--apply]"
      echo "  --check  read-only dry run (default)"
      echo "  --apply  install Tailscale/Herdr and write SSH + tmux snippets"
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      echo "Usage: bash mac-setup.sh [--check|--apply]" >&2
      exit 2
      ;;
  esac
done

echo "JubitMind Mac setup  mode=${MODE}"
echo "-------------------"

would() { echo "check: would $*"; }
did() { echo "apply: $*"; }

if ! command -v brew >/dev/null 2>&1; then
  if [[ "$MODE" == "check" ]]; then
    would "install Homebrew"
  else
    echo "Installing Homebrew..."
    /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    if [[ -x /opt/homebrew/bin/brew ]]; then
      eval "$(/opt/homebrew/bin/brew shellenv)"
    fi
  fi
fi

if command -v tailscale >/dev/null 2>&1 || [[ -d /Applications/Tailscale.app ]]; then
  echo "Tailscale already present."
elif [[ "$MODE" == "check" ]]; then
  would "brew install --cask tailscale"
else
  echo "Installing Tailscale..."
  brew install --cask tailscale || true
fi

if [[ "${JUBIT_SKIP_HERDR:-}" != "1" ]]; then
  if [[ "$MODE" == "check" ]]; then
    would "brew install --cask herdr-app (optional)"
  else
    echo "Installing optional Herdr desktop app..."
    brew install --cask herdr-app || echo "Herdr app cask skipped (optional)."
  fi
fi

SSH_DIR="${HOME}/.ssh"
CONFIG="${SSH_DIR}/config"
CONFIG_D="${SSH_DIR}/config.d"
FLEET_CONF="${CONFIG_D}/jubit-fleet.conf"
INCLUDE_LINE='Include config.d/*'

TMUX_CONF="${HOME}/.tmux.conf"
TMUX_LINE='set -g allow-passthrough on'

if [[ "$MODE" == "check" ]]; then
  would "ensure ~/.ssh exists with mode 700"
  if [[ -f "$CONFIG" ]] && grep -qE '^Include[[:space:]]+config\.d/\*' "$CONFIG"; then
    echo "ok   ~/.ssh/config already includes config.d/*"
  else
    would "add '$INCLUDE_LINE' to ~/.ssh/config"
  fi
  if [[ -f "$FLEET_CONF" ]] && grep -q 'LocalForward 8082 localhost:8082' "$FLEET_CONF"; then
    echo "ok   ~/.ssh/config.d/jubit-fleet.conf"
  else
    would "write ~/.ssh/config.d/jubit-fleet.conf with LocalForward 8082 localhost:8082"
  fi
  if [[ -f "$TMUX_CONF" ]] && grep -qF "$TMUX_LINE" "$TMUX_CONF"; then
    echo "ok   ~/.tmux.conf allow-passthrough"
  else
    would "append '$TMUX_LINE' to ~/.tmux.conf (Herdr OSC 7501)"
  fi
  echo
  echo "Mac check finished. Re-run with --apply to make changes."
  exit 0
fi

mkdir -p "$SSH_DIR" "$CONFIG_D"
chmod 700 "$SSH_DIR" "$CONFIG_D"
touch "$CONFIG"
chmod 600 "$CONFIG"

if ! grep -qE '^Include[[:space:]]+config\.d/\*' "$CONFIG"; then
  tmp="$(mktemp)"
  {
    echo "$INCLUDE_LINE"
    echo
    cat "$CONFIG"
  } > "$tmp"
  mv "$tmp" "$CONFIG"
  chmod 600 "$CONFIG"
  did "added Include config.d/* to ~/.ssh/config"
fi

cat > "$FLEET_CONF" <<'EOF'
# JubitMind fleet SSH. Safe to re-apply.
Host rtx-wsl
  HostName rtx-wsl
  User ubuntu
  ForwardAgent yes
  LocalForward 8082 localhost:8082

Host rtx-pc
  HostName rtx-pc
  User ubuntu
  LocalForward 8082 localhost:8082
EOF
chmod 600 "$FLEET_CONF"
did "wrote ~/.ssh/config.d/jubit-fleet.conf"
echo "Edit User / HostName if your Tailscale machine name or Ubuntu user is different."

if [[ -f "$CONFIG" ]] && grep -qE '^Host[[:space:]]+rtx-wsl$' "$CONFIG"; then
  echo "SSH host rtx-wsl already present in ~/.ssh/config (config.d also defines it)."
fi

if [[ -f "$TMUX_CONF" ]] && grep -qF "$TMUX_LINE" "$TMUX_CONF"; then
  echo "~/.tmux.conf already has allow-passthrough on"
else
  printf '\n# JubitMind / Herdr OSC 7501\n%s\n' "$TMUX_LINE" >> "$TMUX_CONF"
  did "updated ~/.tmux.conf"
fi

echo
echo "Mac setup finished. Next: tailscale up, then ssh rtx-wsl"
