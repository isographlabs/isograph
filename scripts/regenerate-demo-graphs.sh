#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked -p ts_graphql_react_isograph_cli
config=demos/presidents/isograph.config.json
trap 'target/debug/isograph stop --config "$config"' EXIT
target/debug/isograph graph --config "$config" --format mermaid > demos/presidents/graph.mmd
target/debug/isograph graph --config "$config" --format graphviz > demos/presidents/graph.dot
