# `Type*` and `Type(*name)` in front of a selection set are validated: the type can stand there, and the parentheses hold one name

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) accepts can get one of three new errors, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

## What

### What is enforced

This PR checks each type in front of a selection set by itself, in each of the three places where one can stand: after the `=>` of a field declaration, after the `=>` of a `fn`, and after an alias. It does not check an entry before a field, which [pr-entry-validation.md](./pr-entry-validation.md) does.

1. A type in front of a selection set is defined.

   ```tsx
   // Pet.name: Async<String>. The project has no type `Loading`.
   export const PetCard = iso(`field Pet.PetCard => Async* { name }`)(({ data }) => …);
   // Error at `Loading`: Entity `Loading` is not defined.
   export const PetCard = iso(`field Pet.PetCard => Loading* { name }`)(({ data }) => …);
   ```

2. A type in front of a selection set is `Async`, `Result`, `Option` or `Cell`.

   ```tsx
   // Pet.name: Result<String>. `Stay` is an enum of the project.
   export const PetCard = iso(`field Pet.PetCard => Result* { name }`)(({ data }) => …);
   // Error at `Stay`: `Stay` cannot stand in front of a selection set. Only `Async`, `Result`, `Option` and `Cell` can.
   export const PetCard = iso(`field Pet.PetCard => Stay* { name }`)(({ data }) => …);
   ```

3. The parentheses of a type that introduces a name hold exactly one name.

   ```tsx
   // Pet.name: Async<String>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
   // Error at `Async`: The parentheses after a type in front of a selection set hold exactly one name, as in `(*await)`.
   export const PetCard = iso(`field Pet.PetCard => Async(*await, *now) { *await name }`)(({ data }) => …);
   ```

### Where the facts come from

Rule 2 needs one fact about a type, which is whether it can stand in front of a selection set. The definition of an entity holds this fact. `EntityDefinition` is the private struct that an entity of a literal and an entity of a plugin both become ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L49-L56)), and it gets one field.

```rust
// crates/isograph_compiler/src/entity_definition.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InFrontOfSelectionSet { Allowed, NotAllowed }
struct EntityDefinition {
    // description, type_parameters, every_type_parameter_parsed and body as today
    in_front_of_selection_set: InFrontOfSelectionSet,
}
const ALLOWED_IN_FRONT_OF_SELECTION_SET: [&str; 4] = ["Async", "Result", "Option", "Cell"];
#[memo]
pub(crate) fn in_front_of_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> DiagnosticResult<InFrontOfSelectionSet>;
// crates/isograph_compiler/src/validation.rs
fn check_block_enums<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, enums: impl Iterator<Item = &'a WithSpan<BlockEnum>>, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

The two functions that build an `EntityDefinition` set the field, and no other code writes it.

- `definition_of_literal` sets `Allowed` if the name of the declaration is one of the four names of `ALLOWED_IN_FRONT_OF_SELECTION_SET`, and `NotAllowed` otherwise ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L102-L145)). `Async`, `Result`, `Option` and `Cell` are declarations of [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso). The compiler reads that file as it reads a file of the project ([isograph_database.rs](../../../crates/isograph_compiler/src/isograph_database.rs#L95-L97)), so this function builds their definitions. The four names are written in the constant and in no other code.
- `definition_of_plugin_entity` sets `NotAllowed` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L147-L192)). `Entity` of the API for plugins has a description, type parameters and a body, and none of them is a place for this fact.
- An enum of a project and an enum of a plugin have `NotAllowed` until the PR for the declaration syntax, [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md). That PR gives a literal the syntax and a plugin a field. Both functions then set `in_front_of_selection_set` from what the entity declares, and the constant is deleted.
- The field is on `EntityDefinition` and not on `EntityDefinitionBody::Enum`, because an entity without variants can have the fact too.

The memo `in_front_of_selection_set` returns the field for one entity. Its arguments are the database, the client and the `EntityName` that the caller has from the literal.

- It reads `entity_definition(db, client, name)` and nothing else. `type_parameters` and `every_type_parameter_parsed` return a field of the definition in the same way ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L234-L253)).
- It returns `Allowed` for `Async`, `Result`, `Option` and `Cell`.
- It returns `NotAllowed` for every other entity that is defined: `Array`, `String` and the other entities of `built_ins.iso`, each entity of a project, such as a struct `Pet` or an enum `Stay`, and each entity of a plugin.
- It returns `unknown_entity_diagnostic(name)` for a name without a definition, as `id_member` does ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L369-L370)). This error is the message of rule 1.

`check_block_enums` is the only caller of the memo. It calls it once for each type in front of a selection set, with the name that the author wrote, and reports each error at that name. It reports the error of the memo for rule 1 and the message of rule 2 for `NotAllowed`. For rule 3 it reads only the parentheses. `check_names_in_item` calls it in its arm for `Block`, and `selectable_declaration_errors` calls it for the types after the `=>` of a field declaration. `check_names_in_item` visits the item after the `=>` of a `fn` as it visits an item after an alias: `loadable_errors` calls it for a top-level `fn`, and its arm for `Loadable` calls it for a nested `fn` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L283-L287), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L903-L907)). The three places therefore need no code of their own, and `loadFacts: fn() => Stay* { name }` gets the message of rule 2 at `Stay`.

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the call of the memo in `check_block_enums`:

- Does the caller use everything that it gets? It reports the error, reports the message of rule 2 for `NotAllowed`, and reports nothing for `Allowed`. The result has no other part.
- Does the caller need one item? It asks for one entity.
- If another part of the definition is broken, does the caller still get its answer? The field is set from the name of the declaration. A type parameter, a key or a variant that did not parse, and a missing body, do not change it.

The same questions for the call of `entity_definition` in the memo:

- The memo reads one field of the definition and does not use the rest. It exists for that reason. Its result changes only when the fact changes, so a new key in `struct Pet` runs the memo again and runs none of its readers.
- It asks for the definition of one entity.
- `entity_definition` returns a definition for every declaration of a literal that has a name, whatever else in it is broken.

### An example from start to end

```tsx
// `Stay` is an enum of the project, and the project has no type `Loading`.
export const PetCard = iso(`
  field Pet.PetCard => Cell* Loading(*await) Result(*catch, *fail) Stay* {
    name
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `check_block_enums` with the `enums` of the declaration.
2. `check_block_enums` calls `in_front_of_selection_set(db, client, Cell)`. The memo reads `entity_definition` of `Cell`, which `definition_of_literal` has built from the declaration in `built_ins.iso` with `Allowed`, and returns `Allowed`. Nothing is reported.
3. For `Loading`, `entity_definition` returns `None`. The memo returns the error, and the author gets ``Entity `Loading` is not defined.`` at `Loading`.
4. The memo returns `Allowed` for `Result`. The parentheses hold two names, so the author gets the message of rule 3 at `Result`.
5. `definition_of_literal` has built the definition of `Stay` with `NotAllowed`. The memo returns it, and the author gets `` `Stay` cannot stand in front of a selection set. Only `Async`, `Result`, `Option` and `Cell` can.`` at `Stay`.

## Why

After [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), `Foo* { name }` compiles, and nothing says that `Foo` removes no layer. The definition of an entity is the one place that says whether the entity can stand in front of a selection set, for an entity of a literal and for one of a plugin, and the memo is the one way to read it. The PR that adds the declaration syntax changes the two functions that set the field, and no reader.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) is built.

1. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L49-L56) gets `InFrontOfSelectionSet`, the field of `EntityDefinition` and the constant. `definition_of_literal` and `definition_of_plugin_entity` set the field. The memo `in_front_of_selection_set` stands after `id_member` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L363-L384)).
2. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909) gets `check_block_enums`. It reports the message of rule 3 if `every_item` of the names is `Some` with another length than 1, as `check_wrapper` does ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)). `check_names_in_item` calls it in its arm for `Block`, before `check_names_in_set`, and `selectable_declaration_errors` calls it for `declaration.enums` before line 735.
3. In [reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91), the condition of line 87 also holds for `EntityNameWrapperParent::BlockEnum`, so that go to definition, references and rename treat a type in front of a selection set as a use of its entity.
4. The section that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the three rules. `scripts/regenerate-lsp-fixtures.sh` writes the new errors into `responses.expected` of the two fixtures of that PR, for each literal there that has one. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

The API for plugins does not change, so `plugin-api.md` and `writing-a-plugin.md` stay as they are.

## Tests and demo

The tests are in the new `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, with `mod enum_blocks;` in [mod.rs](../../../crates/isograph_compiler/src/iso_type_tests/mod.rs#L1-L7).

- One test for each of the three rules asserts the message and the text at the span, with the literal of the rule that breaks it.
- One test asserts no error for `=> Cell* Async(*await) Result* Option(*nonNull) { name }`.
- A test of `literal_references` asserts that the `Async` of `later: Async* { name }` is a reference to the entity `Async`.

The demo changes no declaration. The types that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) writes in front of the selection sets of `PetCard`, `PetDetails` and `RevealFunFact` have no error, so both demos compile, and that is what the demos show. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
```

## Depends on

- [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), which is not on `i2`, for `BlockEnum`, `BlockEnumForm`, `Block.enums` and `SelectableDeclaration.enums`.
- [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md), which is not on `i2`, only for the name `Cell` to resolve. That PR declares the entity `Cell` in `built_ins.iso`. Without it, `Cell*` breaks rule 1, and nothing else of this PR changes.

Everything else that it reads is on `i2`. `Async`, `Result` and `Option` are enums of `built_ins.iso` since commits 3a956dd2a4 and 55f1802aff.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- `definition_of_literal` sets `Allowed` by the name of the declaration, in whichever file the declaration is. A project that declares a second `Async` gets the error of today for an entity that is defined more than once.
- The message of rule 2 writes the four names as text. The other option builds that part of the text from the constant.
- This PR has no rule for a name that two types introduce. [pr-entry-validation.md](./pr-entry-validation.md) says to which of them an entry refers. The other option is an error at the second type, which is a check of this PR.
- A type can introduce the name `_`, which no entry can use. The PR for `*_` in [pr-stays-entry.md](./pr-stays-entry.md) makes it an error.
- Go to definition, references and rename treat a type in front of a selection set as a use of its entity from this PR on, and not from the syntax PR on.
- The names of the enum, the field, the constant, the memo and the function and the texts of the messages are proposals.
