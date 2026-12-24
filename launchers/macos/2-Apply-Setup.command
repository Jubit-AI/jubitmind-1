#!/bin/bash
# Double-click in Finder to install jubit and apply Mac setup.
set -u
cd "$(dirname "$0")" || exit 1
export PATH="$(pwd):${HOME}/.local/bin:${PATH}"

echo "JubitMind Mac setup"
echo "==================="
echo "This will copy ./jubit to ${HOME}/.local/bin/jubit and run mac-setup.sh --apply."
echo "Homebrew, Tailscale, SSH helpers, and tmux config may be installed or written."
echo
read -r -p "Type YES to apply these changes: " confirm
if [[ "${confirm}" != "YES" ]]; then
  echo "Cancelled. Nothing was changed."
  echo
  read -r -p "Press Enter to close this window..."
  exit 1
fi

if [[ ! -x ./jubit ]]; then
  echo "./jubit was not found next to this launcher."
  echo
  read -r -p "Press Enter to close this window..."
  exit 1
fi

mkdir -p "${HOME}/.local/bin"
cp ./jubit "${HOME}/.local/bin/jubit"
chmod 755 "${HOME}/.local/bin/jubit"
echo "Installed ${HOME}/.local/bin/jubit"

echo
if [[ -f vibe-mesh-setup/scripts/mac-setup.sh ]]; then
  bash vibe-mesh-setup/scripts/mac-setup.sh --apply
else
  echo "vibe-mesh-setup/scripts/mac-setup.sh was not found."
  echo
  read -r -p "Press Enter to close this window..."
  exit 1
fi

echo
echo "Apply finished. If ${HOME}/.local/bin is not on PATH, add it, then run: jubit doctor"
echo "Next: double-click 3-Start-JubitMind.command"
echo
read -r -p "Press Enter to close this window..."
