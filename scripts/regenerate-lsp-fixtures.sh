#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
UPDATE_ISOGRAPH_LSP_FIXTURES=1 cargo test --locked -p isograph_cli --lib -- --exact \
  state::tests::lsp_fixtures::lsp_fixtures \
  state::tests::plugin_fixtures::plugin_fixtures \
  state::tests::project_fixtures::compile_fixtures \
  state::tests::project_fixtures::format_fixtures
