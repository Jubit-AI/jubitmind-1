# JubitMind MacBook helpers. Sourced from ~/.zshrc or ~/.bashrc after --apply.
# Heavy worktrees run on rtx-wsl; the Mac stays the daily cockpit.

rtx() {
  ssh rtx-wsl "$@"
}

# Usage: rtx-wt <repo-on-rtx> <task> [--lane ui] [-a grok]
# Default is a dry-run print. Pass --apply as the first argument to create.
rtx-wt() {
  local apply=0
  if [[ "${1:-}" == "--apply" ]]; then
    apply=1
    shift
  fi
  local repo="${1:-}"
  shift || true
  if [[ -z "$repo" || -z "${1:-}" ]]; then
    echo "Usage: rtx-wt [--apply] <repo-on-rtx> <task> [jubit wt flags...]" >&2
    return 2
  fi
  local task="$1"
  shift
  local remote remote_cd="$repo"
  if [[ "$repo" == "~/"* ]]; then
    remote_cd="\$HOME/${repo:2}"
    remote=$(printf 'cd "%s" && jubit wt %q' "$remote_cd" "$task")
  elif [[ "$repo" == "~" ]]; then
    remote=$(printf 'cd "$HOME" && jubit wt %q' "$task")
  else
    remote=$(printf 'cd %q && jubit wt %q' "$repo" "$task")
  fi
  local arg
  for arg in "$@"; do
    remote+=$(printf ' %q' "$arg")
  done
  if [[ "$apply" -eq 0 ]]; then
    echo "check: ssh rtx-wsl $remote"
    echo "Re-run with --apply to create the worktree on rtx-wsl."
    return 0
  fi
  ssh rtx-wsl "$remote"
}

rtx-gate() {
  ssh rtx-wsl 'jubit status; jubit doctor'
}
