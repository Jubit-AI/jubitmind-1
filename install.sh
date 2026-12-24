#!/bin/sh
# One-line install: curl -fsSL https://raw.githubusercontent.com/M1zwell/jubitmind/main/install.sh | sh
set -eu

REPO="M1zwell/jubitmind"
PREFIX="${JUBIT_INSTALL_DIR:-$HOME/.local/bin}"

need() { command -v "$1" >/dev/null 2>&1; }

os=$(uname -s | tr '[:upper:]' '[:lower:]')
arch=$(uname -m)
case "$os-$arch" in
  linux-x86_64|linux-amd64) target="x86_64-unknown-linux-gnu" ;;
  linux-aarch64|linux-arm64) target="aarch64-unknown-linux-gnu" ;;
  darwin-arm64|darwin-aarch64) target="aarch64-apple-darwin" ;;
  darwin-x86_64) target="x86_64-apple-darwin" ;;
  *) target="" ;;
esac

install_from_release() {
  [ -n "$target" ] || return 1
  need curl || return 1
  need tar || return 1
  latest=$(curl -fsSL -H "User-Agent: jubit-install" -H "Accept: application/vnd.github+json" "https://api.github.com/repos/${REPO}/releases/latest" | sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)
  [ -n "$latest" ] || return 1
  name="jubit-${latest}-${target}"
  url="https://github.com/${REPO}/releases/download/${latest}/${name}.tar.gz"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  curl -fsSL "$url" -o "$tmp/${name}.tar.gz" || return 1
  if curl -fsSL "${url}.sha256" -o "$tmp/${name}.tar.gz.sha256"; then
    expected=$(awk '{print $1}' "$tmp/${name}.tar.gz.sha256")
    if need sha256sum; then
      actual=$(sha256sum "$tmp/${name}.tar.gz" | awk '{print $1}')
    else
      actual=$(shasum -a 256 "$tmp/${name}.tar.gz" | awk '{print $1}')
    fi
    [ "$expected" = "$actual" ] || {
      echo "checksum mismatch for ${name}.tar.gz" >&2
      return 1
    }
  fi
  tar -C "$tmp" -xzf "$tmp/${name}.tar.gz"
  mkdir -p "$PREFIX"
  cp "$tmp/${name}/jubit" "$PREFIX/jubit"
  chmod 755 "$PREFIX/jubit"
  echo "Installed $PREFIX/jubit from GitHub Release ${latest} (${target})"
  case ":$PATH:" in
    *":$PREFIX:"*) ;;
    *) echo "Add $PREFIX to PATH, then run: jubit doctor" ;;
  esac
}

install_from_cargo() {
  if ! need cargo; then
    echo "No matching GitHub Release binary, and cargo is not installed." >&2
    echo "Install Rust from https://rustup.rs then re-run, or wait for a published release." >&2
    return 1
  fi
  if [ -f Cargo.toml ] && grep -q '^name = "jubit"' Cargo.toml; then
    echo "Falling back to: cargo install --path ."
    cargo install --path . --force
  else
    echo "Falling back to: cargo install --git https://github.com/${REPO}.git --locked"
    cargo install --git "https://github.com/${REPO}.git" --locked --force
  fi
}

if install_from_release; then
  exit 0
fi

echo "Release download unavailable; trying cargo install."
install_from_cargo
