#!/usr/bin/env bash
# The command of bacon's `build` job. A part that fails does not stop the next.
set -uo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
extension_dir="$repo_root/vscode-extension"
failed=0

# If one part prints an error, bacon hides the lines of the other parts, except
# those below a line that starts with `error:`.
fail() {
  printf 'error: %s\n' "$@" >&2
  failed=1
}

cd "$repo_root"
cargo build --color always \
  && "$repo_root/scripts/restart-daemon-if-running.sh" "$@" \
  || failed=1

output=$(pnpm --filter @isograph/babel-plugin build 2>&1) || fail "the build of the Babel plugin failed" "$output"

output=$(pnpm compile-libs 2>&1) || fail "pnpm compile-libs failed" "$output"

if [[ ! -d "$extension_dir/node_modules" ]]; then
  fail "$extension_dir/node_modules is missing. Run 'npm install' in $extension_dir."
else
  output=$(npm --prefix "$extension_dir" run esbuild 2>&1) || fail "the build of the VS Code extension failed" "$output"
fi

exit "$failed"
