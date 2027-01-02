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

# The daemon of an earlier build would refuse the command `compile`. The new
# one keeps running and writes the generated files after each later change.
compile_demo() {
  local config="$repo_root/demos/$1/isograph.config.json"
  local isograph="$repo_root/target/debug/$2"
  local output
  output=$("$isograph" restart --config "$config" 2>&1 && "$isograph" compile --config "$config" 2>&1) \
    || fail "the demo $1 did not compile" "$output"
}

cd "$repo_root"
if cargo build --color always; then
  compile_demo presidents isograph
  compile_demo pets isograph
  compile_demo github-demo isograph
  compile_demo silly-pets isograph-test-plugin
else
  failed=1
fi

output=$(pnpm --filter @isograph/babel-plugin build 2>&1) || fail "the build of the Babel plugin failed" "$output"

output=$(pnpm compile-libs 2>&1) || fail "pnpm compile-libs failed" "$output"

output=$(npm --prefix "$extension_dir" run esbuild 2>&1) || fail "the build of the VS Code extension failed" "$output"

exit "$failed"
