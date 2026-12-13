# Step 7: `demos/pet-demo` is deleted

Overview: [overview.md](overview.md), decision 1.

`demos/construction` is the only demo. The scripts, the CI steps and the editor settings that named the pet demo name the construction demo.

This step is implemented on `i2` by `bc8e15c9e`, `Delete the pet demo`. It was merged before steps 4 and 5, directly after the network protocol was deleted (`bc43bcfb3`). No test reads a file of the pet demo: the tests that did were in `crates/graphql_network_protocol`, which `bc43bcfb3` deleted. The pet demo's entities came from GraphQL schema files, which the compiler no longer reads. The user decided on 2026-12-10 that the pet demo is deleted and not kept as fixtures. Nothing in this document remains to be written.

## Existing properties this step alters

- `scripts/open-pet-demo.sh` is `scripts/open-construction-demo.sh`, and the root script `open-pet-demo` is `open-construction-demo`. The script's content names the demo it opens.
- `demos/construction/isograph.config.json` is added by step 6. Between this step and step 6, `scripts/open-construction-demo.sh`, `scripts/restart-daemon-if-running.sh` and `.vscode/settings.json` name a config file that does not exist.

## The folder and its references

```sh
git rm -r demos/pet-demo
pnpm install
```

`pnpm install` removes the package from `pnpm-lock.yaml`.

- `.github/workflows/js.yml`: the step `Typecheck the pet demo` is removed. The steps `Typecheck the construction demo` and `Build the construction demo` stay.
- `scripts/open-pet-demo.sh` is moved to `scripts/open-construction-demo.sh`. It sets `demo_dir="$repo_root/demos/construction"`, and every `open-pet-demo:` in a message is `open-construction-demo:`.
- `package.json`: `"open-construction-demo": "./scripts/open-construction-demo.sh"` in place of `open-pet-demo`.
- `scripts/restart-daemon-if-running.sh`: the default config is `demos/construction/isograph.config.json`, in the comment and in the code.
- `scripts/watch-rs-build.sh` and `bacon.toml`: the comments name the construction demo's daemon.
- `.vscode/settings.json`: `"isograph.rootDirectory": "./demos/construction"`, and the entries whose key starts with `demos/pet-demo/` are removed.
- `demos/pet-demo/.vscode/settings.json` is moved to `demos/construction/.vscode/settings.json`. Its content is `{ "isograph.pathToIsograph": "../../target/debug/isograph" }`.
- `docs-website/docs/development-workflow.md` and `vscode-extension/README.md` name the construction demo, `pnpm open-construction-demo` and `scripts/open-construction-demo.sh`.

`docs-website/docs/expose-field-directives.md:44`, `pagination.md:14`, `mutations.md:6`, `docs-website/src/components/Buttons/index.tsx` and the blog post `docs-website/blog/2025-12-14-isograph-0.5.0.md` refer to the pet demo in the upstream repository. They are upstream's documentation and do not change.

`crates/graphql_schema_parser/tests/fixtures/pet-demo-schema.graphql` and `pet-demo-schema-extension.graphql` are that crate's own copies and do not change.

`grep -rn "pet-demo" --include='*.sh' --include='*.json' --include='*.yml' --include='*.toml' . --exclude-dir=node_modules --exclude-dir=target` lists nothing outside `refactors/` and `pnpm-lock.yaml`, and `grep -rn "demos/pet-demo" crates` lists nothing.

## Checks

```sh
cargo clippy --workspace --all-targets
cargo test --workspace
pnpm install
pnpm lint
pnpm --filter construction-demo typecheck
pnpm --filter construction-demo build
```
