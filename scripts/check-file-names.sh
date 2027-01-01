#!/usr/bin/env bash
# Fails if two files of the repository have the same name. Case does not count.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Names that a tool requires, and conventional names of entry files.
allowed='^([.].*|agents[.]md|cargo[.](lock|toml)|clippy[.]toml|config[.]toml|index[.].*|isograph[.]config[.]json|lib[.]rs|license.*|main[.](rs|tsx)|package[.]json|readme[.]md|settings[.]json|tsconfig.*[.]json|(tsdown|vite|vitest)[.]config[.]ts)$'

git -c core.quotePath=false ls-files | awk -F/ -v allowed="$allowed" '
  /(^|\/)(__isograph|tests\/fixtures)\// || tolower($NF) ~ allowed { next }
  { name = tolower($NF); count[name]++; paths[name] = paths[name] "\n  " $0 }
  END {
    for (name in count) {
      if (count[name] > 1) {
        print "error: " count[name] " files have the name " name ":" paths[name]
        failed = 1
      }
    }
    exit failed
  }
'
