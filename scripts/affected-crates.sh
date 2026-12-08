#!/usr/bin/env bash
# Prints the cargo package selection for the changed files given as
# arguments (paths relative to the repository root), one cargo argument
# per line: `--workspace`, or `--package=<name>` for each workspace package
# that owns a changed file, reads a changed file through `include_str!`,
# `include_bytes!`, `include!`, or `#[path]`, or depends on one of those
# packages transitively. Prints nothing when no workspace package is affected.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

if [[ $# -eq 0 ]]; then
  exit 0
fi

clippy_target=""
if [[ -L clippy.toml ]]; then
  clippy_target=$(readlink clippy.toml)
fi

include_files=()
while IFS= read -r -d '' file; do
  include_files+=("$file")
done < <(git grep -lzE 'include(_str|_bytes)?!|#\[path' -- '*.rs' || true)

# `includes` reads the include files as raw input lines, so each program runs
# with -R and -n and receives those files as its inputs.
defs='
  def normalize:
    split("/")
    | reduce .[] as $segment ([];
        if $segment == "" or $segment == "." then .
        elif $segment == ".." and length > 0 and .[-1] != ".." then .[:-1]
        else . + [$segment]
        end)
    | join("/");
  def dirname: split("/") | .[:-1] | join("/");
  def under($dir): . == $dir or startswith($dir + "/");
  def workspace_input:
    . as $file
    | any("Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml",
          "clippy.toml", ".clippy.toml", ($clippy_target | select(. != ""));
          . == $file)
      or under(".cargo");
  def changed_files: $changed | split("\u0000") | map(select(. != ""));
  def includes:
    [inputs | { file: input_filename, line: . }]
    | group_by(.file)
    | map(.[0].file as $file
        | map(.line)
        | join(" ")
        | scan("include(?:_str|_bytes)?!\\(\\s*\"([^\"]*)\"|#\\[path\\s*=\\s*\"([^\"]*)\"")
        | { file: $file, target: (($file | dirname) + "/" + (.[0] // .[1]) | normalize) });
'

# A changed file selects a package only if it is a workspace Cargo input,
# lies under crates/ or under a directory with a Cargo.toml, or is the target
# of an include. When no changed file is any of those, the selection is empty
# and cargo metadata is not read.
selects=$(jq -n -R -r \
  --arg clippy_target "$clippy_target" \
  --rawfile changed <(printf '%s\0' "$@") \
  --rawfile manifests <(git ls-files -z -- ':(glob)**/Cargo.toml') \
  "$defs"'
  ($manifests | split("\u0000") | map(select(. != "") | dirname)) as $manifest_dirs
  | (includes | map(.target)) as $targets
  | any(changed_files[];
      . as $file
      | workspace_input
        or under("crates")
        or any($manifest_dirs[]; . as $dir | $file | under($dir))
        or any($targets[]; . == $file))
  ' ${include_files[@]+"${include_files[@]}"} </dev/null)
if [[ "$selects" == false ]]; then
  exit 0
fi

metadata=$(cargo metadata --format-version 1)

jq -n -R -r \
  --arg clippy_target "$clippy_target" \
  --rawfile changed <(printf '%s\0' "$@") \
  --slurpfile metadata_file <(printf '%s' "$metadata") \
  "$defs"'
  $metadata_file[0] as $metadata
  | $metadata.workspace_root as $root
  | $metadata.workspace_members as $members
  | [ $metadata.packages[]
      | select(.id as $id | $members | index($id))
      | { id, name, dir: (.manifest_path | sub("/Cargo.toml$"; "") | ltrimstr($root + "/")) } ]
    as $packages
  | ($packages | map({ key: .id, value: .name }) | from_entries) as $names
  | [ includes[]
      | { target,
          id: (.file as $file | $packages | map(.dir as $dir | select($file | under($dir))) | max_by(.dir | length) | .id) }
      | select(.id != null) ]
    as $included_by
  | [ changed_files[]
      | . as $file
      | if workspace_input then "workspace"
        elif under("crates/swc_isograph_plugin") then empty
        else
          ($packages | map(.dir as $dir | select($file | under($dir))) | max_by(.dir | length)) as $owner
          | if $owner != null then $owner.id
            elif under("crates") then "workspace"
            else empty
            end,
          ($included_by[] | select(.target == $file) | .id)
        end ]
    as $selected
  | if ($selected | index("workspace")) then "--workspace"
    else
      [ $metadata.resolve.nodes[]
        | select(.id as $id | $members | index($id))
        | { id, deps: [ .deps[].pkg ] } ]
        as $nodes
      | { set: ($selected | unique), done: false }
      | until(.done;
          .set as $set
          | ($set + [ $nodes[] | select(any(.deps[]; . as $dep | $set | index($dep))) | .id ] | unique) as $next
          | { set: $next, done: ($next == $set) })
      | .set[]
      | "--package=" + $names[.]
    end
  ' ${include_files[@]+"${include_files[@]}"} </dev/null
