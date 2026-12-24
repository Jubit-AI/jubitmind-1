#!/bin/bash
# Double-click in Finder to run a read-only JubitMind check.
set -u
cd "$(dirname "$0")" || exit 1
export PATH="$(pwd):${HOME}/.local/bin:${PATH}"

echo "JubitMind read-only check"
echo "========================"
echo

if [[ -x ./jubit ]]; then
  ./jubit doctor
else
  echo "./jubit was not found next to this launcher."
fi

echo
echo "Mac setup check (--check, read-only)"
echo "------------------------------------"
if [[ -f vibe-mesh-setup/scripts/mac-setup.sh ]]; then
  bash vibe-mesh-setup/scripts/mac-setup.sh --check
else
  echo "vibe-mesh-setup/scripts/mac-setup.sh was not found."
fi

echo
echo "Check finished. Nothing was changed."
echo "Next: double-click 2-Apply-Setup.command if you want to apply Mac setup."
echo
read -r -p "Press Enter to close this window..."
