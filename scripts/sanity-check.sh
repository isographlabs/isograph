#!/usr/bin/env bash

set -e

pnpm format
cargo clippy
./scripts/check-git-status.sh
