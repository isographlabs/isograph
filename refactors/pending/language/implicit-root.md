# `Root` is a built-in entity, and every loadable starts at it

`Root` becomes a built-in entity beside `String`, `Number` and `Boolean`. It has one value, which holds no data. In TypeScript that value is `null`. An application does not declare `Root` and does not pass its value.

Every loadable is a field of `Root`, so the function of a loadable takes only the arguments of the field.

```tsx
// from demos/presidents/src/application/App.tsx, before
return iso(`loadable Root.GalleryPage`)(null, route.number);
// from demos/presidents/src/application/App.tsx, after
return iso(`loadable Root.GalleryPage`)(route.number);
```

The literal still names `Root`, in `field Root.x` and in `loadable Root.x`. [anonymous-fields.md](anonymous-fields.md) removes the name from `loadable`. `field Root.x` keeps it, because a declaration has to say on which type the field is.

## What an application author writes

- The author declares fields on `Root` without a declaration of `Root`. The lines ``export const Root = iso(`entity Root`)<null>();`` go away.
- A loadable names a field of `Root`. Another type is an error.
- A loadable is called with the arguments of its field and nothing else. A loadable of a field without parameters is called as `iso(...)()`.
- The function of a field on `Root` still receives `{ data, parameters, self }`, and `self` has the type `null`.

### Records of other types

A field on `Root` leads to each record that a page starts from. Its function supplies the record.

```ts
// from src/fields.ts, a file of the user's project
export const user = iso(`
  field Root.user(id: UserId) to User @disposable
`)(({ parameters: [id] }) => fetchUser(id));
```

An application that already holds the record passes it as an argument. One generic field does this for every type.

```ts
// from src/fields.ts, a file of the user's project
import { applyDirectly } from '@isograph/runtime';

export const at = iso(`field Root.at<T>(record: T) to T`)(
  ({ parameters: [record] }) => applyDirectly(record, record),
);
```

```tsx
// from src/UserPage.tsx, a file of the user's project
export const UserPage = iso(`
  field Root.UserPage(user: User) {
    at<User>(user) { Avatar }
  }
`)(({ data }) => data.at.Avatar);

const [Page, cleanup] = iso(`loadable Root.UserPage`)(user);
```

`at` needs nothing new. The project declares it, and i2 does not provide it.

## Where `Root` can be used

`Root` is an ordinary type wherever a type is written: as the parent of a field, after `to`, as the type of a parameter, as a type argument, as the type of a struct key and as the payload of a variant. There is no rule for `Root` in any of these places.

- `field User.root to Root` leads from a user back to `Root`. Its function returns `applyDirectly(null, null)`.
- `field<T> T.describe` matches `Root`, so `loadable Root.describe` is legal, and `T` is `Root`.
- A field's own type arguments stay in the literal: `loadable Root.printId<User>`.
- iso has no literal for the value of `Root`, as it has none for the value of any entity declared with `entity`. An argument of type `Root` is a variable.

The only rule that mentions `Root` is the one below about the type after `loadable`.

## Errors

A declaration named `Root` is a later definition of a name that is already defined. The rule for `String` covers it, and the message is the one that `entity String` has today.

- `entity Root`, `struct Root` and `enum Root` report "Entity `Root` is defined more than once." at the name.
- `field<Root> Array<Root>.a`, `field Root.b<Root>(x: Root)` and `struct Pair<Root>(Root)` report "The type parameter `Root` has the name of a type, so the name would refer to two types." at the type parameter.
- `loadable Root<Number>.b` reports "Wrong number of type arguments: `Root` takes 0, and this type passes 1."

The message does not say that `Root` is built in. The core does not know where a definition comes from ([mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#where-entities-and-selectables-come-from)), and hover on any other use of `Root` shows the description of the built-in entity.

A loadable on another type has a new error, at the type.

```text
// from src/App.tsx
iso(`loadable User.Avatar`)
              ^^^^
A loadable starts at `Root`, and this one starts at `User`. Select `Avatar` in a field of `Root`, and load that field.
```

The type is resolved first. `loadable Usr.Avatar` reports only "Entity `Usr` is not defined.", and `loadable Array<Usr>.first` does the same. When the type resolves and is not `Root`, the error above is the only error about the type and the field name. The compiler does not also report that the field does not exist on that type, because the author has to change the type first. The written type arguments of the field are still checked.

A loadable on another type has no generated file. Like every other error in a loadable, it stops the generation of all files until it is fixed.

## Editor

- Hover on `Root` shows `entity **Root**` and "The built-in entity where every loadable starts. It has one value, which holds no data."
- Go to definition on `Root` has no location. If the project declares `Root`, the declaration is a location, as for the other built-in names.
- Rename on `Root` is not offered.
- Find references on `Root` lists every use in the project.
- Completion offers fields after `loadable Root.` as it does today. i2 has no completion for the name of a type.
- In `loadable User.Avatar`, hover and go to definition on `User` and `Avatar` still answer. They read the type as written and do not depend on the check that the type is `Root`.

Nothing in `crates/isograph_lsp` changes. All of this follows from the entry in the list of built-in entities.

## Change 1: `Root` is built in

```rust
// from crates/iso_types/src/built_in.rs, before
pub static BUILT_INS: LazyLock<[BuiltIn; 7]> = LazyLock::new(|| {
```

```rust
// from crates/iso_types/src/built_in.rs, after
const ROOT: &str = "Root";

pub static BUILT_INS: LazyLock<[BuiltIn; 8]> = LazyLock::new(|| {
```

The array gets this entry after `Never`.

```rust
// from crates/iso_types/src/built_in.rs, inside BUILT_INS
        define(
            ROOT,
            "The built-in entity where every loadable starts. It has one value, which holds no data.",
            IndexSet::new(),
            Shape::Opaque,
        ),
```

The shape is `Opaque`, as for `String`. A unit enum would also have one value, but its value would be `{ kind, value }` in TypeScript, and a reader could `match` on it.

The TypeScript backend has one file that knows how `Root` looks in TypeScript. It holds the form of the type.

```rust
// from crates/typescript_artifacts/src/built_in.rs, before
pub(crate) enum TypeScriptForm {
    Primitive(Primitive),
    ReadonlyArray,
    Alias,
}
```

```rust
// from crates/typescript_artifacts/src/built_in.rs, after
pub(crate) enum TypeScriptForm {
    Primitive(Primitive),
    ReadonlyArray,
    /// `null`, which is the type and the only value of `Root`.
    Null,
    Alias,
}
```

```rust
// from crates/typescript_artifacts/src/built_in.rs, after
pub(crate) fn typescript_form(entry: &BuiltIn) -> TypeScriptForm {
    match entry.name.lookup() {
        "String" => TypeScriptForm::Primitive(Primitive::String),
        "Number" => TypeScriptForm::Primitive(Primitive::Number),
        "Boolean" => TypeScriptForm::Primitive(Primitive::Boolean),
        "Array" => TypeScriptForm::ReadonlyArray,
        "Root" => TypeScriptForm::Null,
        "Option" | "Result" | "Never" => TypeScriptForm::Alias,
        name => panic!("the TypeScript backend must define a form for built-in {name}"),
    }
}
```

`Null` is not a variant of `Primitive`, because a wrapper of a primitive is the primitive with a brand. `null` with a brand is `null & { ... }`, which TypeScript reduces to `never`. A wrapper of `Root` is therefore an object, like a wrapper of an array: `struct Boxed(Root)` has the type `{ readonly value: null }` with its brand.

```rust
// from crates/typescript_artifacts/src/iso_type.rs, inside typescript_entity_type
    let name = match form(entity.name()) {
        TypeScriptForm::Primitive(primitive) => {
            return TypeScriptType::Keyword(primitive.keyword()).wrap_ok();
        }
        TypeScriptForm::Null => {
            return TypeScriptType::Keyword(TypeScriptKeyword::Null).wrap_ok();
        }
        TypeScriptForm::ReadonlyArray => {
            imports.identifier(LocalName::Generated("ReadonlyArray"))?
        }
        TypeScriptForm::Alias => match owner {
            TypeOwner::Entity(_) => imports.identifier(LocalName::Alias(entity.name()))?,
            TypeOwner::Field(_) => imports.iso_type_alias(entity.name())?,
        },
    };
```

```rust
// from crates/typescript_artifacts/src/iso_type.rs, after
pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload {
        IsoType::Entity(entity) => match form(entity.name()) {
            TypeScriptForm::Primitive(_) => WrapperForm::BrandedPrimitive,
            TypeScriptForm::Alias | TypeScriptForm::ReadonlyArray | TypeScriptForm::Null => {
                WrapperForm::Object
            }
        },
        IsoType::Parameter(_) => WrapperForm::Object,
    }
}
```

`wrapper_form` also decides how an execution plan writes the argument `Boxed(root)`, so the plan passes `{ value: <the variable> }` and agrees with the type.

`types.ts` exports only the entities whose form is `Alias`, so it has no `Root`, as it has no `String`. Application code that needs the type writes `null`.

### The generated files

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, Root/fields/term/param_type.ts, before
import type { Root } from '../../../types';
import type { Root__term__parameters } from './parameters_type';

export type Root__term__param = {
  readonly data: null;
  readonly parameters: Root__term__parameters;
  readonly self: Root;
};
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, Root/fields/term/param_type.ts, after
import type { Root__term__parameters } from './parameters_type';

export type Root__term__param = {
  readonly data: null;
  readonly parameters: Root__term__parameters;
  readonly self: null;
};
```

`iso.ts` has no overload for `entity Root`, because it has one for each entity that the project declares.

### The demo

`demos/presidents/src/data-layer/entities.ts` contains only the declaration of `Root`, and it is deleted. Its description, "Favorites uses president IDs. The other pages use term numbers.", goes with it. `App.tsx` still passes `null` after this change.

[presidents-demo.md](../../../docs-website/docs/presidents-demo.md) loses the sentence "`entities.ts` declares `Root` with the TypeScript type `null`."

### Fixtures that declare `Root`

Two fixtures of the language server declare `entity Root` for a reason other than loading: `standalone-host` shows the error of an `entity` literal in an `.iso` file, and `line-endings` formats one. Both declare `entity Site` after this change.

## Change 2: tests that use `Query` as the start use `Root`

This change is mechanical. In the tests of `isograph_compiler`, `typescript_artifacts`, `isograph_lsp` and `isograph_cli`, and in the tests and the README of the two plugins, `Query` becomes `Root`, and the declaration ``iso(`entity Query`)`` is deleted.

Some tests need an entity that is not built in, because they test its declaration or that the declaration is missing. In them the entity becomes `User`:

- `a_field_whose_parent_has_no_entity_literal_is_an_error` and `an_entity_literal_that_is_not_exported_is_an_error` in `generate_artifacts.rs`.
- `a_literal_written_in_two_files_is_one_name_or_key` and the two tests named `the_definitions_of_an_entity_in_…` in `schema.rs`.
- `a_literal_with_only_a_host_language_problem_publishes_that_problem`, `hover_on_an_undeclared_schema_name_is_null` and `an_unresolved_loadable_has_no_hover` in `state.rs`.

The tests of `isograph_parser` and `isograph_extract_typescript` and the token tests of `isograph_lsp` do not resolve names. They keep `Query`.

## Change 3: tests that load a record of another type load a field of `Root`

These tests load a field of another type, such as `String`, `User`, `Mode`, `Option<String>` or `Box<String>`. Each of them tests something other than the type of the record, and that behavior is kept.

The first group uses the other type only as a place for its fields. The fields move to `Root`:

- `generate_artifacts.rs`: `option_plans_keep_distinct_payload_imports_for_the_same_empty_reader`, `plans_importing_distinct_nested_targets_have_different_paths`, `specifiers_keep_byte_order_by_local_name`, `a_nested_match_wraps_the_selected_tagged_union_once`, `wildcard_arms_use_concrete_tags_and_generic_fields`, `arm_order_does_not_change_record_plan_files`, `the_step_of_a_selection_set_returns_its_data` and `an_alias_of_a_field_and_of_a_selection_set_have_different_record_plan_files`.
- `an_incomplete_directive_does_not_hide_a_self_selection` in `plan_error.rs`.
- `a_mistake_in_a_declaration_is_reported_only_where_it_is_written` in `declarations.rs`.
- The language server fixtures `disposable`, `selection-cycle`, `inline-loadable`, `unclosed-selection`, `host-errors` and the loadable of `partial-header`.
- The tests in `definition.rs` that load `Pet.name` and `Pet.fullName`, and the one that loads `String<Number>.name` to show that a type with a wrong number of type arguments leads nowhere.

The second group tests something about the type itself. A field on `Root` leads to it:

- `a_unit_variant_dispatches_by_qualified_tag_and_has_a_nullable_empty_reader`: `field Root.mode to Mode`, and `field Root.page { mode { hidden: as Off {} } }`. The step that selects the variant is then in the record plan file of `Mode`.
- `a_selection_set_without_an_alias_is_one_error_with_the_first_field_as_the_example`: `field Root.option to Option<String>`, and two loadables whose fields select `option { x }`.
- `a_box_value_uses_its_resolved_type_even_with_only_a_universal_child` and `recursive_type_arguments_do_not_grow_the_plan`: `field Root.box to Box<String>`. The plan has one more key, the one of the box.
- `a_rejected_overlap_does_not_hide_a_later_disjoint_field`: `field Root.page { strings { first } }` with `field Root.strings to Array<String>`, and the test reads the field that the selection `first` resolves to.
- The fixture `repeated-type-parameter`: two fields lead to `Result<Number, Number>` and `Result<Number, String>`, and one field of `Root` selects `swap` on both.
- The fixture `cross-file`: `field Root.catalog to Catalog`, and `field Root.CardPage(id: Number) { catalog { Card(id) } }`.
- The tests in `definition.rs` that load a field of `Option<Number>` or `Option<String>` select it instead, as in `field Option<Number>.page { item }`.

The third group tests a loadable of a generic field. The field stays generic, on `Root` or on every type:

- `loadable_type_arguments_put_the_inferred_types_first`: ``field<T> T.get<U>(key: U)`` with `loadable Root.get<String>`, whose type arguments are `Root` and `String`.
- `a_generic_loadable_uses_the_record_arguments_before_the_field_arguments` and the plugin tests with the same name become `the_folder_of_a_generic_loadable_has_its_type_arguments`: `field Root.pair<T, U>(first: T, second: U)` with `loadable Root.pair<Option<Number>, String>`. The folder is `Root/loadables/pair$Option$Number$String`.
- The fixture `generic-loadable`: `field<T> T.pair<U>(other: U) to Result<T, U>` with `loadable Root.pair<String>`. Its hover shows that `T` is `Root`.

`a_struct_is_a_valid_target_and_parent` in `file_diagnostics.rs` drops its loadable, because the test is about the declaration `field Cursor.x to Cursor`.

## Change 4: a loadable on another type is an error

```rust
// from crates/isograph_compiler/src/validation.rs, a new variant of ValidationError
    #[error("{0}")]
    LoadableNotOnRoot(LoadableNotOnRoot),
```

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "A loadable starts at `Root`, and this one starts at `{record}`. Select `{field}` in a field of `Root`, and load that field."
)]
pub struct LoadableNotOnRoot {
    pub record: EntityType,
    pub field: SelectableName,
}
```

`iso_types` gets the name that the check compares with, and exports it beside `built_in`.

```rust
// from crates/iso_types/src/built_in.rs
pub fn root_name() -> EntityName {
    ROOT.intern().to()
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, inside loadable_resolution, before
    let record = crate::declaration::resolve_type(db, client, parent, report).ok()?;
    let name = declaration.name.map(|name| name.0);
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, inside loadable_resolution, after
    let record = crate::declaration::resolve_type(db, client, parent, report).ok()?;
    let name = declaration.name.map(|name| name.0);
    if record.name() != root_name() {
        report(
            ValidationError::LoadableNotOnRoot(LoadableNotOnRoot {
                record,
                field: name.item,
            })
            .with_span(parent.location),
        );
        return None;
    }
```

Validation and `loadable_keys` both call `loadable_resolution`, so the error is reported once at its place and generation reads the same answer. Hover and go to definition use `SelectionParent::of_loadable`, which this change leaves alone.

Upstream has a rule of the same kind. An entrypoint on a type that is not one of the root types of the schema ends with "Type `…` is not fetchable." (`external isograph/crates/graphql_network_protocol/src/graphql_network_protocol.rs:326`).

## Change 5: the generated function supplies the value of `Root`

`executeLoadable(plan, variables, record)` in `@isograph/runtime` does not change. The runtime does not know `Root`. The file that the compiler generates for a loadable passes the value, and `crates/typescript_artifacts/src/built_in.rs` holds it next to the form of the type.

```rust
// from crates/typescript_artifacts/src/built_in.rs
/// The value of `Root`, whose type has the form `TypeScriptForm::Null`.
pub(crate) const ROOT_VALUE: Expression = Expression::Null;
```

A `loadable` inside a field will call the same `executeLoadable` with the record that it is selected on ([loadable.md](loadable.md)). The two uses differ in who supplies the record, and that is the third argument.

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, Root/loadables/GalleryPage/loadable.ts, before
export default (record: Root, ...parameters: Root__GalleryPage__parameters) =>
  executeLoadable(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, Root/loadables/GalleryPage/loadable.ts, after
export default (...parameters: Root__GalleryPage__parameters) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, Root/loadables/MountRushmorePage/loadable.ts, after
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../../Root/fields/MountRushmorePage/output_type';
import executionPlan from './execution_plan';

export default () =>
  executeLoadable(executionPlan(), [], null) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
```

In the generator, `RECORD`, the local `record`, `record_type` and the import of `typescript_entity_type` are deleted. The rest of the function is unchanged.

```rust
// from crates/typescript_artifacts/src/loadable.rs, inside loadable_module, before
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ExecuteLoadable)?,
            args: vec![plan, arguments, Expression::Identifier(record)],
        }
        .boxed(),
    );
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, inside loadable_module, after
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ExecuteLoadable)?,
            args: vec![plan, arguments, ROOT_VALUE],
        }
        .boxed(),
    );
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, inside loadable_module, after
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            params: Vec::new(),
            rest,
            return_type: None,
            body: Expression::As(
                AsExpression {
                    expression: executed,
                    type_: result_type,
                }
                .boxed(),
            ),
        }
        .boxed(),
    ))
    .wrap_vec();
```

The doc comment of `loadable_module` becomes:

```rust
// from crates/typescript_artifacts/src/loadable.rs
/// The module `Root/loadables/<f>/loadable.ts` default-exports a function
/// that runs the loadable's plan on the value of `Root`, with the arguments
/// of the loadable's field that it receives. That function returns the value
/// of the loadable's field, typed as a selection of that field without a
/// selection set.
```

### The demo

```tsx
// from demos/presidents/src/application/App.tsx, before
function load(route: Route) {
  switch (route.kind) {
    case 'Gallery':
      return iso(`loadable Root.GalleryPage`)(null, route.number);
    case 'Lineage':
      return iso(`loadable Root.LineagePage`)(null, route.number);
    case 'MountRushmore':
      return iso(`loadable Root.MountRushmorePage`)(null);
    case 'Favorites':
      return iso(`loadable Root.FavoritesPage`)(null, favoriteIds());
  }
}
```

```tsx
// from demos/presidents/src/application/App.tsx, after
function load(route: Route) {
  switch (route.kind) {
    case 'Gallery':
      return iso(`loadable Root.GalleryPage`)(route.number);
    case 'Lineage':
      return iso(`loadable Root.LineagePage`)(route.number);
    case 'MountRushmore':
      return iso(`loadable Root.MountRushmorePage`)();
    case 'Favorites':
      return iso(`loadable Root.FavoritesPage`)(favoriteIds());
  }
}
```

[presidents-demo.md](../../../docs-website/docs/presidents-demo.md) says "The demo defines the root record as `null` and passes it as the first argument to every loadable. Gallery and Lineage take a `TermNumber`, Favorites takes an array of president IDs, and Mount Rushmore takes no further arguments." It becomes "Gallery and Lineage take a `TermNumber`, Favorites takes an array of president IDs, and Mount Rushmore takes no arguments."

## Change 6: a loadable key and its folder have no record type

The record type of every key is `Root`, so the key does not store it.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, before
pub struct LoadableKey {
    pub record: iso_types::EntityType,
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub struct LoadableKey {
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
}
```

`type_arguments` still starts with the types of the parent's type parameters. For `loadable Root.describe` with `field<T> T.describe`, it is `[Root]`, and the generated file reads it for `$any__describe__output_type<null>`.

`loadable_resolution` no longer clones the record.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, the end of loadable_resolution, after
    let (field, bindings) = resolve_on_record(
        db,
        client,
        IsoType::Entity(record).reference(),
        name,
        report,
    )?;
    let applied = instantiate(db, client, field, bindings, own?, &mut |error| {
        report(ValidationError::SelectionTypeArgumentCount(error).with_span(name.location));
    })?;
    LoadableKey {
        field: applied.field,
        type_arguments: applied.type_arguments,
    }
    .wrap_some()
```

The folder of a loadable is always in `Root`, and its name has only the field's own type arguments.

```rust
// from crates/typescript_artifacts/src/names.rs, after
pub(crate) struct LoadableFile {
    selectable: SelectableName,
    arguments: CanonicalTypeArguments,
}

pub(crate) fn loadable_file<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &'a LoadableKey,
) -> DiagnosticResult<(LoadableFile, &'a [IsoType])> {
    let parameters = field_type_parameters(db, client, loadable.field).clone_err()?;
    let own = loadable
        .type_arguments
        .get(parameters.parent.len()..)
        .ok_or_else(|| field_declaration_diagnostic(loadable.field))?;
    let mut arguments = String::new();
    own.iter().for_each(|argument| {
        push_type_argument(&mut arguments, argument);
    });
    let file = LoadableFile {
        selectable: loadable.field.selectable,
        arguments: arguments.intern().to(),
    };
    (file, own).wrap_ok()
}

pub(crate) fn loadable_import_name(key: LoadableFile) -> String {
    format!(
        "loadable_{}__{}{}",
        root_name(),
        key.selectable,
        key.arguments
    )
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn loadable_artifact_module(key: LoadableFile, artifact: LoadableArtifact) -> String {
    format!(
        "{}/loadables/{}{}/{}",
        root_name(),
        key.selectable,
        key.arguments,
        artifact.stem()
    )
}
```

```rust
// from crates/typescript_artifacts/src/iso.rs, inside loadable_overload, after
        literal: format!(
            "loadable {}.{}{}",
            root_name(),
            loadable.field.selectable,
            type_arguments_text(own)
        ),
```

Two loadables never share a folder. A name on `Root` resolves to one field, and the own type arguments are in the folder's name.

The plugins put the type arguments of the record into the folder's name today. They stop doing so. The parentheses around those arguments in the regular expression no longer capture, so the groups after them move down by one.

```js
// from libs/isograph-babel-plugin/compileTag.js, after
const operationRegex =
  /^\s*(?:(loadable)\s+|field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+))([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?/;
```

```js
// from libs/isograph-babel-plugin/compileTag.js, inside parseIsoLiteral, after
  const operation = operationRegex.exec(content);
  if (operation == null || operation[2] == null || operation[3] == null) {
    throw new Error(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  }
  if (operation[1] == null) {
    return { kind: 'field' };
  }
  const names = operation[4]?.match(/[A-Za-z_][A-Za-z0-9_]*/g) ?? [];
  return {
    kind: 'loadable',
    parentObjectEntityName: operation[2],
    selectableName: [operation[3], ...names].join('$'),
  };
```

```rust
// from crates/swc_isograph_plugin/src/lib.rs, after
static OPERATION_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(?:(?<loadable>loadable)\s+|field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+))",
        r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*",
        r"([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?",
    ))
    .expect("OPERATION_REGEX is a valid regex")
});
```

```rust
// from crates/swc_isograph_plugin/src/lib.rs, inside IsoLiteral::parse, after
            Some(_) => IsoLiteral::Loadable(LoadableLiteral {
                field_type: capture_group[2].to_string(),
                field_name: capture_group
                    .get(4)
                    .into_iter()
                    .flat_map(|group| group.as_str().split(['<', '>', ',']))
                    .flat_map(str::split_whitespace)
                    .fold(capture_group[3].to_owned(), |mut field, argument| {
                        field.push('$');
                        field.push_str(argument);
                        field
                    }),
            })
            .wrap_some(),
```

The plugins still read the name of the type from the literal. A literal with another type has a compiler error. The import that a plugin writes for it names a file that does not exist, and the bundler reports that. [anonymous-fields.md](anonymous-fields.md) removes this code, because the literal then has no type and the file is found by the text.

## GraphQL and other documents

A GraphQL plugin provides `field Root.query to Query`, as [graphql-plugin.md](../graphql-plugin.md) proposes, and the application reaches `Query` through it. `Mutation` is reached in the same way, through a field that the plugin provides. The plugin provides the function of these fields. Neither `Query` nor `Mutation` has a special meaning in the core.

A schema can name its query type `Root`. The name is then taken by the built-in entity, so the plugin has to provide that type under another name. How a plugin maps names is not designed.

[mutations.md](../runtime/mutations.md) uses only fields on `Root` and does not change. [react-api.md](../react-api.md) passes the record as the first argument of every hook and loads a field of `President`. Its hooks lose the record argument, and `President.Lineage` is selected in a field of `Root`.

## The mental model

In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md), `Root` joins the built-in entities in "Where entities and selectables come from" and in "Entity":

```text
// from docs-website/docs/design-docs/mental-model.md, "Entity"
The built-in named entities are the opaque entities `String`, `Number`, `Boolean`, `Array<T>` and `Root`, and the enums `Option<T>`, `Result<T, E>` and `Never`. […] `Root` has one value, which holds no data. The host determines how to represent the values of the built-in entities. In TypeScript the value of `Root` is `null`.
```

The section "Loadable" becomes:

````text
// from docs-website/docs/design-docs/mental-model.md
## Loadable

A loadable is a selectable on `Root` that the application asks the runtime to construct. Its value is the value of a selection of that selectable with no selection set.

```rust
struct Loadable {
    selectable: Selectable,
    type_arguments: Vec<IsoType>,
}
```

`selectable` is the selectable that a selection of its name resolves to on `Root`. `type_arguments` are the selectable's own type arguments, as in a selection.

```text
loadable Root.HomePage
loadable Root.printId<User>
```

Every loadable starts at `Root`. The application does not pass a record, because `Root` has one value and the generated code supplies it. The application passes only the arguments of the selectable.

A record of another type is reached through a selectable on `Root`, such as `field Root.user(id: UserId) to User`. The function of that selectable supplies the record. An application that already holds a record passes it as an argument, as in `field Root.at<T>(record: T) to T`.

A loadable does not create a selectable. It marks one that already exists.
````

The first example loses `entity Root` and ends with "Named entities: `User`, and the built-in `Root`." and "Loadable: selectable `Root.HomePage`."

The example with a GraphQL plugin declares its page on `Root`:

```text
// from docs-website/docs/design-docs/mental-model.md, "Example with a GraphQL plugin"
field Root.HomePage(id: ID) {
  query {
    user(id) {
      Avatar
      friends {
        name
      }
    }
  }
}

loadable Root.HomePage
```

The plugin also provides the selectable `Root.query`, whose target is `Query`. The text after the example names `Root.HomePage` where it names `Query.HomePage`, and `query { user(id) { Avatar, friends { name } } }` where it names the selections of the page.

## Tests

- `root_is_opaque_and_takes_no_type_arguments` in `iso_types/src/built_in.rs`: the entry `Root` has no type parameters and the shape `Opaque`. It joins the existing test `primitive_types_and_arrays_are_opaque`.
- In `typescript_artifacts`: `field Root.a` has `readonly self: null`, `types.ts` has no `Root`, and `Option<Root>` in a parameter is `Option<null>`.
- In `typescript_artifacts/src/iso_type/tests.rs`: `struct Boxed(Root)` is an object with the key `value` and the brand, and a plan writes the argument `Boxed(root)` as an object.
- `entity Root` is an error at the name, and so is a type parameter named `Root`. Both are new rows of the existing tests that use `String` or `Option`.
- `a_loadable_checks_its_entity_then_its_field` in `file_diagnostics.rs`: `loadable Ownr.missing` reports the unknown entity, `loadable Owner.displayName` and `loadable Owner.missing` report only `LoadableNotOnRoot` at `Owner`, `loadable Root.missing` reports the unknown field, and `loadable Root.page` reports nothing.
- `a_loadable_on_another_type_keeps_hover_and_definition` in `definition.rs`: both answer on `name` in `loadable Pet.name`.
- `a_loadable_passes_an_empty_list_of_variables` expects `()=>executeLoadable(executionPlan(),[],null)`. `a_loadable_of_a_field_with_arguments_takes_them_after_the_record` becomes `a_loadable_takes_the_arguments_of_its_field` and expects `(...parameters:Root__a__parameters)=>executeLoadable(executionPlan(),parameters,null)`.
- A loadable of `field<T> T.describe` on `Root` generates the type argument `null`.

The runtime has no new test, because it does not change.

## What stays special

- The type after `loadable` must be `Root`. The rule disappears with the type itself in [anonymous-fields.md](anonymous-fields.md).
- `null` is not a branded primitive, so a wrapper of `Root` is an object. The reason is TypeScript, and the TypeScript backend holds the rule.

## Open questions

There are none.

## Steps

Each step is one PR. Each builds and passes its tests without the next one.

1. `Root` is built in (change 1). The demo and two fixtures stop declaring it.
2. The tests that use `Query` as the start use `Root` (change 2). It changes no production code.
3. The tests that load a record of another type load a field of `Root` (change 3). It changes no production code.
4. A loadable on another type is an error (change 4), with the new "Loadable" section of the mental model.
5. The function of a loadable takes no record (change 5), with the four calls in the demo.
6. `LoadableKey` and the folder of a loadable have no record type (change 6). The compiler and both plugins change together, because they compute the same path.
