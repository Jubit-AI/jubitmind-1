#!/usr/bin/env bash
# Offload a JubitMind worktree to the headless RTX engine room.
# Default is --check (print the SSH plan). Pass --apply to create it on rtx-wsl.
set -euo pipefail

MODE="check"
HOST="${JUBIT_RTX_HOST:-rtx-wsl}"
REPO="${JUBIT_RTX_REPO:-}"

usage() {
  cat <<'EOF'
Usage: bash rtx-offload.sh [--check|--apply] [--host rtx-wsl] --repo <path-on-rtx> <task> [jubit wt flags...]

  --check   print the remote jubit wt command (default)
  --apply   ssh to the RTX host and create the worktree there
  --host    Tailscale / SSH name (default: rtx-wsl)
  --repo    app repo path on the RTX host (or set JUBIT_RTX_REPO)

The MacBook stays the daily cockpit. Worktrees, node_modules, and agent tmux
sessions stay on rtx-wsl so the laptop SSD and fans stay quiet.
EOF
}

POSITIONAL=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --check) MODE="check"; shift ;;
    --apply) MODE="apply"; shift ;;
    --host)
      HOST="${2:-}"
      shift 2
      ;;
    --repo)
      REPO="${2:-}"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    --)
      shift
      POSITIONAL+=("$@")
      break
      ;;
    -*)
      POSITIONAL+=("$1")
      shift
      ;;
    *)
      POSITIONAL+=("$1")
      shift
      ;;
  esac
done

if [[ ${#POSITIONAL[@]} -lt 1 ]]; then
  usage >&2
  exit 2
fi

if [[ -z "$REPO" ]]; then
  echo "Missing --repo <path-on-rtx> (or JUBIT_RTX_REPO)." >&2
  usage >&2
  exit 2
fi

TASK="${POSITIONAL[0]}"
WT_ARGS=("${POSITIONAL[@]:1}")

# Expand a leading ~/ on the remote host, not on this Mac.
remote_cd="$REPO"
if [[ "$REPO" == "~/"* ]]; then
  remote_cd="\$HOME/${REPO:2}"
elif [[ "$REPO" == "~" ]]; then
  remote_cd='$HOME'
fi

remote_cmd=$(printf 'cd %q && jubit wt %q' "$remote_cd" "$TASK")
# cd "$HOME/..." must stay expandable on the remote shell.
if [[ "$remote_cd" == '$HOME'* ]]; then
  remote_cmd=$(printf 'cd "%s" && jubit wt %q' "$remote_cd" "$TASK")
fi
for arg in "${WT_ARGS[@]+"${WT_ARGS[@]}"}"; do
  remote_cmd+=$(printf ' %q' "$arg")
done

echo "JubitMind RTX offload  mode=${MODE}  host=${HOST}"
echo "check: ssh ${HOST} ${remote_cmd}"

if [[ "$MODE" == "check" ]]; then
  echo "Re-run with --apply to create the worktree on ${HOST}."
  exit 0
fi

ssh "$HOST" "$remote_cmd"
