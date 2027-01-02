#!/usr/bin/env bash
# Runs bacon in the terminal, and the servers of the demos next to it. They all
# stop when bacon quits or when this script is killed.
set -uo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
log_dir="$repo_root/target/watch"
processes=()

trap 'kill "${processes[@]}" 2>/dev/null; wait' EXIT
trap 'exit 1' HUP INT TERM

start_server() {
  local demo=$1
  local log=$2
  shift 2
  (cd "$repo_root/demos/$demo" && exec "$@") </dev/null >"$log_dir/$log.log" 2>&1 &
  processes+=("$!")
}

# Vite loads the Babel plugin once, so a new build of the plugin restarts Vite.
start_vite() {
  start_server "$1" "$1" node --watch-preserve-output \
    --watch-path "$repo_root/libs/isograph-babel-plugin" \
    node_modules/vite/bin/vite.js
}

cd "$repo_root"
pnpm install --frozen-lockfile || exit 1
[[ -d vscode-extension/node_modules ]] || npm --prefix vscode-extension ci || exit 1

mkdir -p "$log_dir"
start_vite presidents
start_vite pets
start_vite silly-pets
start_server github-demo github-demo bash "$repo_root/scripts/watch-github-demo.sh"
start_server pets pets-server node --watch server/main.ts

# A trap does not run before a command in the foreground ends.
bacon -j build <&0 &
processes+=("$!")
wait "$!"
