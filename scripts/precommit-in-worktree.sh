#!/usr/bin/env bash
set -euo pipefail

PATH="${PATH}:/opt/homebrew/bin:${HOME}/.local/share/mise/shims"

if ! paths=$(git rev-parse --path-format=absolute --git-common-dir --git-dir --show-toplevel --git-path index 2>/dev/null); then
  echo "precommit-in-worktree: not a git worktree" >&2
  exit 1
fi
{
  IFS= read -r common
  IFS= read -r git_dir
  IFS= read -r toplevel
  IFS= read -r index_file
} <<<"$paths"
common=$(cd "$common" && pwd -P)
git_dir=$(cd "$git_dir" && pwd -P)
toplevel=$(cd "$toplevel" && pwd -P)
wt="$(cd "$common/.." && pwd -P)-precommit"

if [[ "$toplevel" == "$wt" ]]; then
  echo "precommit-in-worktree: refusing to commit from the dedicated precommit worktree $wt" >&2
  exit 1
fi

# Whether this worktree's own index and its files are exactly the tree $1,
# apart from ignored files. `ls-files -v` marks with another letter than H
# the files whose changes git does not report.
worktree_is() (
  unset $(git rev-parse --local-env-vars)
  cd "$toplevel"
  git diff --cached --quiet --no-ext-diff "$1" -- &&
    git diff --quiet --no-ext-diff -- &&
    [[ -z "$(git ls-files --others --exclude-standard)" ]] &&
    [[ -z "$(git ls-files -v | grep -v '^H ')" ]]
)

lockfile="$common/precommit-worktree.lock"
in_place=false

if [[ -z "${PRECOMMIT_WORKTREE_LOCK_FD:-}" && "$git_dir" != "$common" ]]; then
  if tree=$(git write-tree 2>/dev/null) && worktree_is "$tree"; then
    in_place=true
  else
    echo "precommit-in-worktree: the index or the files of this worktree differ from the commit, so the checks run in $wt, one commit at a time" >&2
  fi
fi

if [[ "$in_place" == false && -z "${PRECOMMIT_WORKTREE_LOCK_FD:-}" ]]; then
  if ! command -v python3 >/dev/null; then
    echo "precommit-in-worktree: python3 not on PATH" >&2
    exit 1
  fi
  exec python3 -c '
import fcntl, os, sys
lock_path = sys.argv[1]
script = sys.argv[2]
rest = sys.argv[3:]
fd = os.open(lock_path, os.O_CREAT | os.O_RDWR, 0o644)
os.set_inheritable(fd, True)
fcntl.flock(fd, fcntl.LOCK_EX)
os.environ["PRECOMMIT_WORKTREE_LOCK_FD"] = str(fd)
os.execvp("bash", ["bash", script] + rest)
' "$lockfile" "$0" "$@"
fi

if [[ -n "$(git ls-files --unmerged)" ]]; then
  echo "Unmerged files. Resolve before committing." >&2
  exit 1
fi

intent=$(git diff --no-ext-diff --ignore-submodules --diff-filter=A --name-only || true)
if [[ -n "$intent" ]]; then
  echo "Intent-to-add files in the index. git add them for real, or git reset them, before committing." >&2
  echo "$intent" >&2
  exit 1
fi

local_env_vars=$(git rev-parse --local-env-vars)
tree=$(git write-tree)
parents=()
from_ref_args=(--all-files)
if parent=$(git rev-parse --verify --quiet HEAD); then
  parents=(-p "$parent")
  from_ref_args=(--from-ref "$parent" --to-ref HEAD)
fi
if [[ -f "$git_dir/MERGE_HEAD" ]]; then
  while read -r p; do
    parents+=(-p "$p")
  done <"$git_dir/MERGE_HEAD"
fi
if [[ ${#parents[@]} -gt 0 ]]; then
  snapshot=$(git commit-tree --no-gpg-sign "$tree" "${parents[@]}" -m "precommit snapshot")
else
  snapshot=$(git commit-tree --no-gpg-sign "$tree" -m "precommit snapshot")
fi

unset $local_env_vars

if [[ "$in_place" == true ]]; then
  # HEAD of this worktree is still the parent.
  wt=$toplevel
  if [[ ${#from_ref_args[@]} -gt 1 ]]; then
    from_ref_args=(--from-ref "$parent" --to-ref "$snapshot")
  fi
elif [[ -e "$wt/.git" ]]; then
  got=$(cd "$(git -C "$wt" rev-parse --path-format=absolute --git-common-dir)" && pwd -P)
  if [[ "$got" != "$common" ]]; then
    echo "precommit-in-worktree: $wt exists and is not this repo's precommit worktree" >&2
    exit 1
  fi
  git -C "$wt" reset --hard "$snapshot"
  git -C "$wt" clean -fd
  manifests=$'\n'$(git -C "$wt" ls-files -- ':(glob)crates/*/Cargo.toml' ':(glob)crates/*/package.json' ':(glob)libs/*/Cargo.toml' ':(glob)libs/*/package.json')$'\n'
  for dir in "$wt"/crates/*/ "$wt"/libs/*/; do
    [[ -d "$dir" ]] || continue
    rel=${dir#"$wt"/}
    rel=${rel%/}
    if [[ "$manifests" != *$'\n'"$rel/Cargo.toml"$'\n'* && "$manifests" != *$'\n'"$rel/package.json"$'\n'* ]]; then
      git -C "$wt" clean -ffdXq -- "$rel"
      if [[ -d "$dir" && -z "$(ls -A "$dir")" ]]; then
        rmdir "$dir"
      fi
    fi
  done
elif git --git-dir="$common" worktree list --porcelain | grep -F -x "worktree $wt" >/dev/null; then
  git --git-dir="$common" worktree remove --force "$wt"
  git --git-dir="$common" worktree add --detach --lock --reason "pre-commit checks" "$wt" "$snapshot"
elif [[ -e "$wt" ]]; then
  echo "precommit-in-worktree: $wt exists and is not this repo's precommit worktree" >&2
  exit 1
else
  git --git-dir="$common" worktree add --detach --lock --reason "pre-commit checks" "$wt" "$snapshot"
fi

if [[ -f "$wt/pnpm-lock.yaml" ]]; then
  if ! command -v pnpm >/dev/null; then
    echo "precommit-in-worktree: pnpm not on PATH" >&2
    exit 1
  fi
  if [[ "$in_place" == true ]]; then
    # The author installs here too, so only pnpm can tell whether node_modules
    # matches the lockfile. It takes half a second when nothing changed.
    (cd "$wt" && pnpm install --frozen-lockfile)
  else
    # The index entries of every file pnpm install reads, including the node and
    # pnpm versions mise pins. When they match the last successful install,
    # node_modules already holds that install.
    install_inputs=$(git -C "$wt" ls-files -s -- pnpm-lock.yaml pnpm-workspace.yaml .npmrc .pnpmfile.cjs patches mise.toml .node-version .tool-versions ':(glob)**/package.json' | git hash-object --stdin)
    install_stamp="$wt/node_modules/.precommit-install-inputs"
    if [[ ! -f "$install_stamp" || "$(<"$install_stamp")" != "$install_inputs" ]]; then
      (cd "$wt" && pnpm install --frozen-lockfile)
      mkdir -p "$wt/node_modules"
      echo "$install_inputs" >"$install_stamp"
    fi
  fi
fi

if ! command -v prek >/dev/null; then
  echo "precommit-in-worktree: prek not on PATH (brew install prek)" >&2
  exit 1
fi

set +e
(cd "$wt" && prek run "${from_ref_args[@]}" --stage pre-commit)
status=$?
set -e
if [[ "$status" -ne 0 ]]; then
  if [[ "$in_place" == false ]] && ! git -C "$wt" diff --quiet; then
    echo "Hooks modified the snapshot. Those fixes were not copied back." >&2
    git -C "$wt" --no-pager diff >&2
  fi
  exit "$status"
fi

tree_now=$(GIT_INDEX_FILE="$index_file" git --git-dir="$git_dir" write-tree)
if [[ "$tree_now" != "$tree" ]]; then
  echo "index changed while pre-commit ran; aborting commit" >&2
  exit 1
fi
if [[ "$in_place" == true ]] && ! worktree_is "$tree"; then
  echo "files changed while pre-commit ran; aborting commit" >&2
  git -C "$wt" status --short >&2
  exit 1
fi
