#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked -p isograph_test_plugin_cli
config=demos/presidents/isograph.config.json
trap 'target/debug/isograph-test-plugin stop --config "$config"' EXIT
target/debug/isograph-test-plugin graph --config "$config" --format mermaid > demos/presidents/graph.mmd
target/debug/isograph-test-plugin graph --config "$config" --format graphviz > demos/presidents/graph.dot
