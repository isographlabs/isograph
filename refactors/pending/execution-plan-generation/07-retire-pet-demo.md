# Step 7: `demos/pet-demo` is deleted

Overview: [overview.md](overview.md), decision 1.

`demos/construction` is the only demo. `demos/pet-demo` has no bundler and no runtime. It is used as a set of test fixtures by one crate, as the project the editor opens, and by one CI step. This step moves the fixtures into that crate, points the scripts and the editor at `demos/construction`, and deletes the folder.

This step needs step 6.

## Existing properties this step alters

- `scripts/open-pet-demo.sh` becomes `scripts/open-construction-demo.sh`, and the root script `open-pet-demo` becomes `open-construction-demo`. The script's content names the demo it opens.
- The Rust names `PET_DEMO_SCHEMA`, `PET_DEMO_SOURCES`, `pet_demo_sources`, `pet_demo_with` and the tests named after the pet demo keep their names. They are still the pet demo's files.

## 1. The fixtures move into `crates/graphql_network_protocol`

`crates/graphql_network_protocol/src/tests.rs:732-745` and `:1069-1109` include three schema files and ten source files of the pet demo.

```sh
mkdir -p crates/graphql_network_protocol/tests/fixtures/pet-demo/schema crates/graphql_network_protocol/tests/fixtures/pet-demo/src
git mv demos/pet-demo/schema/schema.graphql demos/pet-demo/schema/extensions.graphql demos/pet-demo/schema/scalars.graphql crates/graphql_network_protocol/tests/fixtures/pet-demo/schema/
git mv demos/pet-demo/src/HomeRoute.ts demos/pet-demo/src/Owner.ts demos/pet-demo/src/Pet.ts demos/pet-demo/src/PetBestFriendCard.ts demos/pet-demo/src/PetCheckinsCard.ts demos/pet-demo/src/PetDetailRoute.ts demos/pet-demo/src/PetStatsCard.ts demos/pet-demo/src/PetSummaryCard.ts demos/pet-demo/src/SetTagline.ts demos/pet-demo/src/SpeciesRoute.ts crates/graphql_network_protocol/tests/fixtures/pet-demo/src/
```

Each of the thirteen `include_str!` paths changes its prefix from `../../../demos/pet-demo/` to `../tests/fixtures/pet-demo/`:

```rust
// from crates/graphql_network_protocol/src/tests.rs, before
        include_str!("../../../demos/pet-demo/schema/schema.graphql"),
```

```rust
// from crates/graphql_network_protocol/src/tests.rs, after
        include_str!("../tests/fixtures/pet-demo/schema/schema.graphql"),
```

The first element of each pair (`"schema/schema.graphql"`, `"src/HomeRoute.ts"`) is the path the test gives the file in its database and does not change.

The moved `.ts` files import `./__isograph/iso`, which does not exist beside them. They are read as text and are not compiled. If `pnpm lint`, `pnpm format-prettier` or a typecheck picks them up and fails, `crates/**/tests/fixtures/**` is added to the ignore list of that tool (`.oxlintrc.json`, `.prettierignore`), beside its `__isograph` entry.

## 2. The folder and its references

```sh
git rm -r demos/pet-demo
pnpm install
```

`pnpm install` removes the package from `pnpm-lock.yaml`.

| File | Change |
| --- | --- |
| `.github/workflows/js.yml:54-56` | The step `Typecheck the pet demo` is removed. |
| `scripts/open-pet-demo.sh` | `git mv` to `scripts/open-construction-demo.sh`. `pet_demo_dir` becomes `demo_dir="$repo_root/demos/construction"`, and every `open-pet-demo:` in a message becomes `open-construction-demo:`. |
| `package.json:28` | `"open-construction-demo": "./scripts/open-construction-demo.sh"` in place of `open-pet-demo`. |
| `scripts/restart-daemon-if-running.sh:3` and `:8` | The default config is `demos/construction/isograph.config.json`, in the comment and in the code. |
| `scripts/watch-rs-build.sh:3`, `bacon.toml:11` | `pet-demo daemon` becomes `construction demo daemon` in the comment. |
| `.vscode/settings.json:295` | `"isograph.rootDirectory": "./demos/construction"`. |
| `.vscode/settings.json:70-95` and `:216-241` | The entries whose key starts with `demos/pet-demo/` are removed. |
| `demos/construction/.vscode/settings.json`, new | `{ "isograph.pathToIsograph": "../../target/debug/isograph" }`, the content of the deleted `demos/pet-demo/.vscode/settings.json`. |
| `docs-website/docs/development-workflow.md:118-128` | `pet-demo` becomes `the construction demo` in prose, `pnpm open-pet-demo` becomes `pnpm open-construction-demo`, and `scripts/open-pet-demo.sh` becomes `scripts/open-construction-demo.sh`. |
| `vscode-extension/README.md:29-49` | The same three replacements, and `demos/pet-demo/.vscode/settings.json` becomes `demos/construction/.vscode/settings.json`. |

`docs-website/docs/expose-field-directives.md:44`, `pagination.md:14` and `mutations.md:6` link to the pet demo in the upstream repository on GitHub. They are upstream's documentation and do not change.

`crates/graphql_schema_parser/tests/fixtures/pet-demo-schema.graphql` and `pet-demo-schema-extension.graphql` are that crate's own copies and do not change.

After the step, `grep -rn "pet-demo" --include='*.sh' --include='*.json' --include='*.yml' --include='*.toml' . --exclude-dir=node_modules --exclude-dir=target` lists nothing outside `crates/*/tests/fixtures`, `refactors/` and `pnpm-lock.yaml`, and `grep -rn "demos/pet-demo" crates` lists nothing.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
pnpm install
pnpm lint
pnpm --filter construction-demo typecheck
pnpm --filter construction-demo build
```

The docs website is not built by this step. Its two changed pages change prose only.

As a PR this step is one commit: `Delete the pet demo and keep its files as fixtures`.
