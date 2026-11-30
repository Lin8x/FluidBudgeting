# shellcheck shell=bash
# Shared helpers for scripts/*.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 1
say() { printf '\033[1m==> %s\033[0m\n' "$*"; }
warn() { printf '\033[33mwarning:\033[0m %s\n' "$*" >&2; }
die() { printf '\033[31merror:\033[0m %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
export VERSION
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/ s/^version *= *"\(.*\)"/\1/p' Cargo.toml)"
export WASM_BINDGEN_VERSION
WASM_BINDGEN_VERSION="$(sed -n '/name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;q}' Cargo.lock)"
# Tauri CLI from web/node_modules, run where it can find src-tauri/tauri.conf.json.
tauri() { (cd "$ROOT/apps/desktop" && "$ROOT/web/node_modules/.bin/tauri" "$@"); }
