#!/bin/bash
# Double-click in Finder to init (if needed) and start the JubitMind cockpit.
set -u
cd "$(dirname "$0")" || exit 1
export PATH="$(pwd):${HOME}/.local/bin:${PATH}"

echo "JubitMind cockpit"
echo "================="
echo

JUBIT="./jubit"
if [[ ! -x "$JUBIT" ]]; then
  if command -v jubit >/dev/null 2>&1; then
    JUBIT="$(command -v jubit)"
  else
    echo "./jubit was not found next to this launcher."
    echo
    read -r -p "Press Enter to close this window..."
    exit 1
  fi
fi

if [[ ! -f vibe.toml ]]; then
  echo "No vibe.toml in this folder yet. Running jubit init..."
  "$JUBIT" init
  echo
fi

echo "Starting jubit up. The local URL, Tailscale URL, and QR code print below."
echo "Leave this window open. Press Ctrl+C to stop the cockpit."
echo
"$JUBIT" up
status=$?
echo
echo "JubitMind stopped."
read -r -p "Press Enter to close this window..."
exit "$status"
