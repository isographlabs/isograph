# `Type*` and `Type(*name)` in front of a selection set are validated: the type can stand there, the parentheses hold one name, and a name is introduced once

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) accepts can get one of four new errors, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

## What

### What is enforced

This PR checks each type in front of a selection set, in each of the three places where one can stand: after the `=>` of a field declaration, after the `=>` of a `fn`, and after an alias. It does not check an entry before a field, which [pr-entry-validation.md](./pr-entry-validation.md) does.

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

4. A name is introduced once, so no type introduces a name that a type in front of the same selection set or of one around it already introduces.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) Result(*catch) { *catch *await name }`)(({ data }) => …);
   // Error at the second `*x`: `Async` already introduces the name `*x`.
   export const PetCard = iso(`field Pet.PetCard => Async(*x) Result(*x) { *x name }`)(({ data }) => …);
   ```

A type itself can stand in front more than once. It can be starred and introduce a name in front of one selection set, and it can stand in front of a selection set and of one inside it.

### Where the facts come from

Rule 2 needs one fact about a type, which is whether it can stand in front of a selection set. The definition of an entity holds this fact. `EntityDefinition` is the private struct that an entity of a literal and an entity of a plugin both become ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L49-L56)), and it gets one field. Rule 4 needs the types in front of the same selection set and of the selection sets around it, which `enclosing_types` returns.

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
pub(crate) fn in_front_of_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Option<InFrontOfSelectionSet>;
// crates/isograph_compiler/src/enclosing_types.rs
type TypesInFront<'a> = Box<dyn Iterator<Item = &'a WithSpan<TypeInFront>> + 'a>;
pub(crate) fn enclosing_types<'a>(parent: &TypeInFrontParent<'a>) -> TypesInFront<'a>;
// crates/isograph_compiler/src/validation.rs
fn check_types_in_front<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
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
- It returns `None` for a name for which `entity_definition` returns `None`. That is a name without a definition, and also an entity for which a plugin returned an error.

`check_types_in_front` reports the four rules, and it is the only caller of the memo. It visits the path of each `TypeInFront` of the literal in one walk, as `undeclared_variable_errors` visits each variable ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L460-L476)). `loadable_errors` (line 280) and `selectable_declaration_errors` (line 738) call it after that function.

- The walk covers the three places of a type in front of a selection set with no code for each, so `loadFacts: fn() => Stay* { name }` gets the message of rule 2 at `Stay`. It also reports an error in the braces of a field that is not defined, as the check of undeclared variables does.
- A path has its parents, so the walk knows what is around a type, which rule 4 needs. `check_names_in_item` starts again at the braces of each field ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1065)) and does not know it.
- For rules 1 and 2, it calls the memo once for each type, with the name that the author wrote, and reports at that name. For `NotAllowed` it reports the message of rule 2. For `None` it reports `undefined_entity_message(db, client, name)` if that function returns a message, as `resolve_entity_type_with` does ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L403-L411)). For a name without a definition, the message is ``Entity `Loading` is not defined.`` For an entity for which a plugin returned an error, and for a name when the config of a plugin has an error, the function returns the message of the plugin or nothing ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L31-L44)), so `Stay*` never says that an entity of a plugin with an error is not defined.
- For rule 3, it reads only the parentheses, and reports at the name of the type.
- For rule 4, it takes the first type of `enclosing_types` that introduces the same name. If that type is another one than the type that it checks, it reports at the name, and the message has that first type. If three types introduce `*x`, the second and the third get the error, and both messages have the first type.
- For rule 4, a type introduces a name only if its parentheses hold exactly one name. A type that breaks rule 3 introduces none, so its names get no message of rule 4, and no later type gets one because of them.
- `Async(*x, *x)` therefore gets only the message of rule 3.
- `_` is a name like every other one here, so the second `*_` of `Async(*_) Result(*_)` gets the message of rule 4.

`enclosing_types` gets the parent of one type in front of a selection set. It returns the types in front of that selection set and of the selection sets around it, as the parser wrote them. It is a plain function over the parse of one literal, it reads no memo, and it adds no struct.

- The types are in written order: the types after the `=>` of the field declaration are first, and the types in front of the selection set of the type itself are last, with the type itself among them. A top-level `fn` has no field declaration around it, so its result starts with the types of the `fn`.
- It goes on through a nested `fn`. A name that a type outside a nested `fn` introduces therefore cannot be introduced again inside that `fn`, although no entry inside the `fn` can use the name from outside, which is rule 2 of [pr-entry-validation.md](./pr-entry-validation.md).

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the call of the memo in `check_types_in_front`:

- Does the caller use everything that it gets? It reports the message of rule 2 for `NotAllowed`, reports nothing for `Allowed`, and asks `undefined_entity_message` for `None`. The result has no other part.
- Does the caller need one item? It asks for one entity.
- If another part of the definition is broken, does the caller still get its answer? The field is set from the name of the declaration. A type parameter, a key or a variant that did not parse, and a missing body, do not change it. If a plugin returned an error for the entity, the answer is `None`, and the caller reports no false message.

The same questions for the call of `entity_definition` in the memo:

- The memo reads one field of the definition and does not use the rest. It exists for that reason. Its result changes only when the fact changes, so a new key in `struct Pet` runs the memo again and runs none of its readers.
- It asks for the definition of one entity.
- `entity_definition` returns a definition for every declaration of a literal that has a name, whatever else in it is broken. It returns `None` for an entity for which a plugin returned an error.

### An example from start to end

```tsx
// `Stay` is an enum of the project, and the project has no type `Loading`.
export const PetCard = iso(`
  field Pet.PetCard => Cell* Loading(*await) Result(*catch, *fail) Stay* {
    later: Option(*await) {
      name
    }
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `check_types_in_front(db, client, parsed, report)`. It visits the five types in front.
2. For `Cell`, it calls `in_front_of_selection_set(db, client, Cell)`. The memo reads `entity_definition` of `Cell`, which `definition_of_literal` has built from the declaration in `built_ins.iso` with `Allowed`, and returns `Some(Allowed)`. Nothing is reported.
3. For `Loading`, `entity_definition` returns `None`, and so does the memo. `undefined_entity_message` returns a message, and the author gets ``Entity `Loading` is not defined.`` at `Loading`.
4. The memo returns `Some(Allowed)` for `Result`. The parentheses hold two names, so the author gets the message of rule 3 at `Result`.
5. `definition_of_literal` has built the definition of `Stay` with `NotAllowed`. The memo returns it, and the author gets `` `Stay` cannot stand in front of a selection set. Only `Async`, `Result`, `Option` and `Cell` can.`` at `Stay`.
6. `Option(*await)` has no error of rules 1 to 3. `enclosing_types` returns the four types of the declaration and then `Option(*await)`. The first of them that introduces `await` is `Loading(*await)`, which is another type than `Option(*await)`. The author gets `` `Loading` already introduces the name `*await`. `` at the `*await` of `Option`.

## Why

After [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), `Foo* { name }` compiles, and nothing says that `Foo` removes no layer. The definition of an entity is the one place that says whether the entity can stand in front of a selection set, for an entity of a literal and for one of a plugin, and the memo is the one way to read it. The PR that adds the declaration syntax changes the two functions that set the field, and no reader. A name that is introduced once refers to one type, so [pr-entry-validation.md](./pr-entry-validation.md) needs no rule for which of two types an entry means.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) is built.

1. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L49-L56) gets `InFrontOfSelectionSet`, the field of `EntityDefinition` and the constant. `definition_of_literal` and `definition_of_plugin_entity` set the field. The memo `in_front_of_selection_set` stands after `id_member` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L363-L384)).
2. The PR adds `crates/isograph_compiler/src/enclosing_types.rs`, with `mod enclosing_types;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L7-L8). `enclosing_types` follows the parents of the path of a `TypeInFront`, as `declaration_around_item` does ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L328-L346)).
3. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L460-L476) gets `check_types_in_front`, and `loadable_errors` (line 280) and `selectable_declaration_errors` (line 738) call it after `undeclared_variable_errors`. It reports the message of rule 3 if `every_item` of the names is `Some` with another length than 1, as `check_wrapper` does ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)).
4. In [reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91), the condition of line 87 also holds for the variant of `EntityNameWrapperParent` that the syntax PR adds for a `TypeInFront`, so that go to definition, references and rename treat a type in front of a selection set as a use of its entity.
5. The section that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the four rules. `scripts/regenerate-lsp-fixtures.sh` writes the new errors into `responses.expected` of the two fixtures of that PR, for each literal there that has one. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

The API for plugins does not change, so `plugin-api.md` and `writing-a-plugin.md` stay as they are.

## Tests and demo

The tests are in the new `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs`, with `mod types_in_front;` in [mod.rs](../../../crates/isograph_compiler/src/iso_type_tests/mod.rs#L1-L7).

- One test for each of the rules 1, 2 and 3 asserts the message and the text at the span, with the literal of the rule that breaks it.
- One test asserts the message of rule 4 at the second `*x` of three literals: `=> Async(*x) Result(*x) { name }`, `=> Async(*x) { later: Result(*x) { name } }` and `=> Async(*x) { load: fn() => Result(*x) { name } }`. They are the same selection set, a selection set inside it, and a nested `fn`.
- One test asserts no error for `=> Cell* Async(*await) Result* Option(*nonNull) { name }`.
- One test in [fields.rs](../../../crates/isograph_compiler/src/iso_type_tests/fields.rs) asserts that `Stay*` gets no error if a plugin returned an error for `Stay`.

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

- [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), which is not on `i2`, for `TypeInFront`, `TypeInFrontForm`, `Block.types_in_front`, `SelectableDeclaration.types_in_front` and the paths of a `Block` and of a `TypeInFront`.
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
- Rule 4 holds across a nested `fn`. The other option ends the names that count at the `fn`, so that a name of a type outside can be introduced again inside.
- `enclosing_types` returns the parsed types, which is all that rule 4 reads. [pr-entry-validation.md](./pr-entry-validation.md) adds what its rules read about each type.
- A type can introduce the name `_`, which no entry can use, and rule 4 has no case of its own for it. The PR for `*_` in [pr-stays-entry.md](./pr-stays-entry.md) makes the name an error.
- Go to definition, references and rename treat a type in front of a selection set as a use of its entity from this PR on, and not from the syntax PR on.
- The names of the enum, the field, the constant and the memo and the texts of the messages are proposals.
