#!/usr/bin/env bash
set -eu

mkdir -p dist
node --watch-preserve-output --watch-path ../../libs/isograph-babel-plugin \
  node_modules/vite/bin/vite.js build --watch &
vite_pid=$!
node node_modules/wrangler/bin/wrangler.js dev --local --live-reload "$@" &
wrangler_pid=$!

trap 'kill "$vite_pid" "$wrangler_pid" 2>/dev/null || true; wait' EXIT
trap 'exit 1' HUP INT TERM
wait "$wrangler_pid"
