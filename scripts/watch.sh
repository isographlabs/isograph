#!/usr/bin/env bash
# Runs bacon in the terminal, and the servers of the demos next to it. They all
# stop when bacon quits or when this script is killed.
set -uo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
log_dir="$repo_root/target/watch"
processes=()

trap 'kill "${processes[@]}" 2>/dev/null' EXIT
trap 'exit 1' HUP INT TERM

start_server() {
  local demo=$1
  shift
  (cd "$repo_root/demos/$demo" && exec "$@") </dev/null >"$log_dir/$demo.log" 2>&1 &
  processes+=("$!")
}

mkdir -p "$log_dir"
# Vite loads the Babel plugin once, so a new build of the plugin restarts Vite.
start_server presidents node --watch-preserve-output \
  --watch-path "$repo_root/libs/isograph-babel-plugin" \
  node_modules/vite/bin/vite.js
start_server pets node --watch server/main.ts

cd "$repo_root"
# A trap does not run before a command in the foreground ends.
bacon -j build <&0 &
processes+=("$!")
wait "$!"
