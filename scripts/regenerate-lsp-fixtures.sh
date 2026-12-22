#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
UPDATE_ISOGRAPH_LSP_FIXTURES=1 cargo test --locked -p isograph_cli --lib state::tests::lsp_fixtures::lsp_fixtures -- --exact
