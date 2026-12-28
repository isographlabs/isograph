# REST without a cache, and global variables

This doc has two parts. Part A lists what i2 changes so that the REST case of `refactors/pending/runtime/runtime-model.md` runs without a cache. Part B designs global variables. A global variable is a parameter of a field with `@global`, as in `cache: ResponseCache @global`, and the app provides its value where it starts a page.

## Part A: REST without a cache

### What runs today

The Presidents demo runs the REST case of the model without a cache today.

- A response holds a record or only its ID, as `enum PresidentRef { Id(PresidentId) Record(President) }` and `enum TermRef` declare (`demos/presidents/src/data-layer/entities.iso:29-41`).
- `PresidentId.fetch` and `TermId.fetch` send a request and supply the record later (`demos/presidents/src/data-layer/fields.ts:131-146` and `:166-188`). `PresidentRef.fetch` and `TermRef.fetch` select `when Id { fetch }` and supply the record that is there or the one from the request (`fields.ts:148-164` and `:190-206`).
- The cache of the demo is off unless the user turns it on. `fetchCacheEnabled` starts as `createCell(false)`, and `fetchWithCache` then calls `fetchDisposable(url)` for each call (`demos/presidents/src/data-layer/fetchCache.ts:15` and `:30-32`).

No request, plan step or generated file has to change for this case. Two things in i2 differ from the model, and both are below.

### `self` is the value

The model says that a function receives `self`, which is the value. Today the function of a field on a struct with an `@id` key receives the value of that key (`docs-website/docs/design-docs/mental-model.md:452`). A function that needs another member has to select it in the definition and read it from `data`. The second choice of the model's REST section, a function on `Term` that reads `self.president`, cannot be written that way today.

After the change, `self` is the record for every field. `@id` has no reader left, so the directive goes, with `selfKey` in the plan.

```rust
// from crates/isograph_compiler/src/field_declaration.rs:323-362, before
pub enum FieldSelf<'db> {
    /// The record itself, which has this type.
    Record(&'db EntityType),
    /// The record itself. Its type is unknown, because the parent is a type
    /// parameter, as in `field<T> T.foo`.
    UnknownRecord,
    Id(RecordId<'db>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordId<'db> {
    /// The key with `@id`.
    pub member: SelectableKey,
    /// The type of the record that has the key.
    pub record: &'db EntityType,
}

pub fn field_self<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<FieldSelf<'_>> {
    let IsoType::Entity(record) = field_parent(db, client, field).clone_err()? else {
        return FieldSelf::UnknownRecord.wrap_ok();
    };
    match field_function(db, client, field).clone_err()? {
        SelectableFunction::SelectMember | SelectableFunction::SelectListMember => {
            return FieldSelf::Record(record).wrap_ok();
        }
        SelectableFunction::Attached => {}
    }
    match id_member(db, client, record.name())
        .clone_err()?
        .dereference()
    {
        None => FieldSelf::Record(record),
        Some(member) => FieldSelf::Id(RecordId { member, record }),
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub enum FieldSelf<'db> {
    /// The record itself, which has this type.
    Record(&'db EntityType),
    /// The record itself. Its type is unknown, because the parent is a type
    /// parameter, as in `field<T> T.foo`.
    UnknownRecord,
}

pub fn field_self<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<FieldSelf<'_>> {
    let IsoType::Entity(record) = field_parent(db, client, field).clone_err()? else {
        return FieldSelf::UnknownRecord.wrap_ok();
    };
    FieldSelf::Record(record).wrap_ok()
}
```

`field_self` has two callers. `self_type` in `crates/typescript_artifacts/src/param_type.rs:96-112` loses its arm for `FieldSelf::Id`. `insert_selection` in `crates/isograph_compiler/src/execution_plan.rs:432-435` loses `self_key`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs:47-58, before
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// The key of the record that the function of `field` receives as `self`.
    /// `None` when it receives the record.
    pub self_key: Option<SelectableName>,
    /// One value for each parameter of `field`, in order.
    pub arguments: Vec<ArgumentValue<PlanVariable>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// One value for each parameter of `field`, in order.
    pub arguments: Vec<ArgumentValue<PlanVariable>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts:407-417, before
    const input: FieldInput = {
      data:
        step.data == null
          ? null
          : createConstantCell(selectionData(step.data, values)),
      parameters: substitute(step.args, variables),
      self:
        step.selfKey == null
          ? record
          : (record as { readonly [key: string]: unknown })[step.selfKey],
    };
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
    const input: FieldInput = {
      data:
        step.data == null
          ? null
          : createConstantCell(selectionData(step.data, values)),
      parameters: substitute(step.args, variables),
      self: record,
    };
```

The four step types lose `readonly selfKey: string | null` (`executionPlan.ts:39`, `:52`, `:65`, `:77`). `step_object` in `crates/typescript_artifacts/src/execution_plan.rs:234-264` loses its parameter `self_key` and the property `selfKey`.

What the author of the demo sees:

```ts
// from demos/presidents/src/data-layer/fields.ts:16-23, before
export const isFavorite = iso(`
  field President.isFavorite @description(
    "Both terms of the same president share one favorite."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).isFavorite`);
  return favorite(self);
});
```

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const isFavorite = iso(`
  field President.isFavorite @description(
    "Both terms of the same president share one favorite."
  )
`)(({ self }) => {
  log('constructing', `President(${self.id}).isFavorite`);
  return favorite(self.id);
});
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, before
export type President__isFavorite__param = {
  readonly data: null;
  readonly parameters: {};
  readonly self: PresidentId;
};
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, after
export type President__isFavorite__param = {
  readonly data: null;
  readonly parameters: {};
  readonly self: President;
};
```

The same edit, `self` to `self.id`, applies to `zoom`, `funFact`, `birthplace`, `facts` and `predecessor` in `fields.ts` (`:27`, `:50`, `:67`, `:86`, `:297`) and to the log line of eight components (`TimelineRow.tsx:22`, `NameplateControls.tsx:12`, `Card.tsx:25`, `Nameplate.tsx:45`, `ZoomablePortrait.tsx:15` and `:38`, `RevealFunFact.tsx:23`, `Lineage.tsx:24`).

`@id` goes from the demo and from the compiler:

```iso
// from demos/presidents/src/data-layer/entities.iso:46 and :130, before
  id: TermId @id @description(
    "Washington is 1. The two Cleveland presidencies are 22 and 24."
  )
  id: PresidentId @id
```

```iso
// from demos/presidents/src/data-layer/entities.iso, after
  id: TermId @description(
    "Washington is 1. The two Cleveland presidencies are 22 and 24."
  )
  id: PresidentId
```

The removal of `@id` deletes these items. Each of them has no other reader.

- `ID_DIRECTIVE`, `id_directive`, `IdDirectiveParameters`, `RecordKeyDirectiveSet` and `record_key_directive_set` in `crates/isograph_compiler/src/directive_set.rs:25`, `:43-48`, `:89-90`, `:100-105`, `:127-138`.
- `id_member` and `id_key` in `crates/isograph_compiler/src/schema.rs:254-295`.
- `RecordId` and `record_id_type` in `crates/isograph_compiler/src/field_declaration.rs:332-372`.
- The check that a struct has one key with `@id` in `crates/isograph_compiler/src/declaration.rs:234-243`, and `id_directive()` in the accepted directives of a record key (`crates/isograph_compiler/src/validation/directives.rs:23`).
- The hover text of `@id` in `crates/isograph_lsp/src/hover.rs:174`.
- The statements about `@id` and `selfKey` in `docs-website/docs/design-docs/mental-model.md:288` and `:452-456`. After the change they say that `self` is the record.

### The other differences from the model

- The model has no store. A top-level `fn` takes `environment: Environment` and runs its plan through `environment.store.execute` (`libs/isograph-runtime/src/executionPlan.ts:331-355`, `crates/typescript_artifacts/src/loadable.rs:80-89`, `demos/presidents/src/environment.ts`). This changes in part B, where the first argument of a top-level `fn` becomes the object of globals.
- The cache of the demo is a `Map` in a module (`demos/presidents/src/data-layer/fetchCache.ts:13`). This changes in part B, where the app passes the cache.
- `data` is a `ReadonlyCell` of the object of the selection set (`libs/isograph-runtime/src/executionPlan.ts:178`, `:411`). The first goal leaves it as it is.
- The compiler gives each member of a struct a field with the function `selectMember`, which returns `self[name]` (`executionPlan.ts:258-261`). The model describes the same function. The first goal leaves it as it is.

### Steps

1. A1, not behavior-preserving. `field_self` returns `Record` for every field on an entity, and `FieldSelf::Id`, `RecordId` and `record_id_type` go. `insert_selection` writes `self_key: None`. The demo reads `self.id`. The generated files of the demo and of the fixtures change. The PR updates `mental-model.md:452-456`.
2. A2, behavior-preserving refactor. `self_key` goes from `ExecutionPlanStep` and `StepField`, `selfKey` goes from the four step types of the runtime and from `step_object`, and `runPlan` passes `record` as `self`.
3. A3, not behavior-preserving. `@id` goes from the compiler, the editor, the demo and `mental-model.md:288`. A source that still has `@id` gets the error "Record keys do not accept the directive `@id`." from `check_directives`.

## Part B: global variables

### What the author writes and gets

A field requires a value from the app by declaring a parameter with `@global`. The name of the parameter is the key. The type of the parameter is the type of the key.

```iso
// from demos/presidents/src/data-layer/fields.ts
field TermId.fetch(cache: ResponseCache @global) to Term @disposable

field Root.term(
  termId: TermId
  cache: ResponseCache @global
) to Option<Term> @disposable
```

The function receives the value in `parameters`, under the name of the parameter, as for every other parameter.

```ts
// from demos/presidents/src/data-layer/fields.ts
export const term = iso(`
  field Root.term(
    termId: TermId
    cache: ResponseCache @global
  ) to Option<Term> @disposable @description(
    "The demo ends with Nixon (37). Looking up 38 returns None."
  )
`)(({ parameters: { termId, cache } }) => {
  const subject = `Root.term(${termId})`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
```

A selection of the field passes no argument for a parameter with `@global`.

```iso
// from demos/presidents/src/application/pages/GalleryPage.tsx
term(termId) {
  president {
    fetch {
      name
    }
  }
}
```

The app passes one object where it starts a page. The object has a property for each global of the page. A global of the page is a parameter with `@global` of a field that the page selects at any depth.

```ts
// from demos/presidents/src/application/App.tsx
iso(`fn(termId: TermId) => GalleryPage(termId)`)({ cache }, route.termId);
```

Two fields can declare a global with one name and two types, as long as no page selects both. Within one page, a name has one type.

The errors that the author can get:

- A page without the property: TypeScript reports `Property 'cache' is missing in type '{}' but required in type '{ readonly cache: ResponseCache; }'` at the call.
- A selection that passes an argument for the global: "Too many arguments for `Root.term`. Expected 1, got 2."
- A page that selects two fields which declare `cache @global` with two types: "This `fn` selects `Root.term`, which declares the global `cache` as `ResponseCache`, and `Root.count`, which declares it as `Number`. A global has one type in a page." The error is at the `fn` of the page, because each of the two declarations is correct alone. The two parameters are its related information.
- A global whose type contains a type parameter of the field: "The type of the global `cache` contains the type parameter `T`."
- `@global` on a parameter of a `fn`: "Parameters of `fn` declarations do not accept the directive `@global`."

TypeScript accepts an object with more properties when it is not an object literal, so an app can pass one object with every global to every page.

The app provides every global of a page at the root. A way to give a global its value without passing it at the root is later work.

Relay declares a provided variable as an argument definition of a fragment with a `provider`, and the parent of the fragment cannot pass it (`~/code/relay/website/docs/api-reference/graphql/graphql-directives.mdx:66-109`). Its compiler turns each one into a variable of every operation that includes the fragment and reports a name with two modules or two types (`~/code/relay/compiler/crates/relay-transforms/src/provided_variable_fragment_transform.rs:40-125`). This design copies the declaration on the parameter and the rule for the parent, checks the type for each page, and replaces the provider module by the object that the app passes.

### Grammar

The parser does not change. A parameter already has a list of directives:

```rust
// from crates/isograph_parser/src/variables.rs:22-34
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

The demo has a parameter with a directive today: `termId: TermId @description("The term whose neighbor is returned.")` in `demos/presidents/src/data-layer/fields.ts:275`. The compiler checks the directives of a parameter in `check_parameter_directives` (`crates/isograph_compiler/src/validation.rs:799-817`), and `DirectiveTarget::Parameter` accepts only `@description` (`crates/isograph_compiler/src/validation/directives.rs:32`).

### Types

The value that a parameter with `@global` receives is a new case of `ArgumentValue`. It is the same in the selection set of a declaration and in a plan, because it is a variable of neither.

```rust
// from crates/iso_value_check/src/argument_value.rs:8-19, before
/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Number(FiniteNumber),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}
```

```rust
// from crates/iso_value_check/src/argument_value.rs, after
/// A value that a parameter of a field receives.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    /// The value that the app passes under this name where it starts the
    /// page. The parameter has `@global`, and the name is its name.
    Global(VariableName),
    String(StringLiteralValue),
    Number(FiniteNumber),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}
```

The runtime has the same case. This is an addition to the execution plan, and decision 1 at the end gives the alternative.

```ts
// from libs/isograph-runtime/src/executionPlan.ts:158-168, before
type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: VariableIndex }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: VariableIndex }
  | { readonly kind: 'Global'; readonly name: GlobalName }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

declare const globalNameBrand: unique symbol;
/** The name of a parameter with `@global`. */
export type GlobalName = string & { readonly [globalNameBrand]: true };

/**
 * The values that the app passes where it starts a page. Only a `GlobalName`
 * can read from it.
 */
type Globals = { readonly [name: GlobalName]: unknown };
```

The directive set of a parameter follows `RecordKeyDirectiveSet` (`crates/isograph_compiler/src/directive_set.rs:100-105`).

```rust
// from crates/isograph_compiler/src/directive_set.rs, new
const GLOBAL_DIRECTIVE: &str = "global";

pub(crate) fn global_directive() -> DirectiveDefinition {
    DirectiveDefinition {
        name: GLOBAL_DIRECTIVE.intern().to(),
        parameters: vec![],
    }
}

#[derive(Deserialize)]
struct GlobalDirectiveParameters {}

/// The directives of `cache: ResponseCache @global`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParameterDirectiveSet {
    Global,
    None,
}
```

A parameter of a `fn` does not accept `@global`, so the target of a parameter's directives says which declaration has the parameter.

```rust
// from crates/isograph_compiler/src/validation.rs:72-89, before
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "Record keys")]
    RecordKey,
    #[strum(to_string = "Enum variants")]
    Variant,
    #[strum(to_string = "Parameters")]
    Parameter,
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`fn` declarations")]
    Loadable,
    #[strum(to_string = "Selections")]
    Selection,
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "Record keys")]
    RecordKey,
    #[strum(to_string = "Enum variants")]
    Variant,
    #[strum(to_string = "Parameters of {0}")]
    Parameter(ParameterOwner),
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`fn` declarations")]
    Loadable,
    #[strum(to_string = "Selections")]
    Selection,
}

/// The declaration that has a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum ParameterOwner {
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`fn` declarations")]
    Loadable,
}
```

`accepted_directives` returns `vec![description_directive(), global_directive()]` for `Parameter(ParameterOwner::Field)` and `description_directive().wrap_vec()` for `Parameter(ParameterOwner::Loadable)`. `check_parameter_directives` gets the parameter `owner: ParameterOwner`. Its caller for a field passes `Field` (`validation.rs:208`), and its caller for a `fn` passes `Loadable` (`validation.rs:374`). `directives_to_add` reads the owner from the parent of the parameter list (`VariableDeclarationListParent`, `crates/isograph_parser/src/variables.rs:36-40`).

### Functions of the compiler

```rust
// from crates/isograph_compiler/src/directive_set.rs, new
// The body is `record_key_directive_set` (directive_set.rs:127-138) with
// `VariableDeclaration`, `global_directive()` and `ParameterDirectiveSet`.
pub(crate) fn parameter_directive_set(
    parameter: &VariableDeclaration,
) -> DiagnosticResult<ParameterDirectiveSet> {
    let Some(list) = parameter.directive_set.as_ref() else {
        return ParameterDirectiveSet::None.wrap_ok();
    };
    match directive_parameters(list.item.reference(), global_directive().name)? {
        Some(GlobalDirectiveParameters {}) => ParameterDirectiveSet::Global,
        None => ParameterDirectiveSet::None,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, new
// The body is `field_argument_names` (field_declaration.rs:549-563) with
// `parameter_directive_set` in place of the name.
/// The directive set of each parameter of `field`, in the order of the
/// declaration.
#[memo]
pub fn field_parameter_directive_sets<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ParameterDirectiveSet>> {
    let definition = field_definition(db, client, field)?;
    let lists = definition.variable_definitions().into_iter();
    every_item(lists.flat_map(|list| list.item.0.iter()))
        .ok_or_else(|| unparsed_argument_definition(SelectionOwner::Field(definition)))?
        .into_iter()
        .map(|definition| parameter_directive_set(definition.item.reference()))
        .collect()
}
```

The memo is keyed by one field and reads only the names of its parameters' directives. It resolves no type, so a parameter with an unknown type leaves the answer available. Its callers are `resolved_selection`, `reader_selection` and `loadable_globals`, which are all below.

`field_argument_definitions` and `field_argument_names` do not change. They return every parameter, with and without `@global`. Their readers are the type of `parameters` that the function receives (`crates/typescript_artifacts/src/parameters_type.rs:26`), the variables in scope of the selection set of the definition (`field_declaration.rs:596`), `composed_selection_set` (`execution_plan.rs:182`), and the names of `args` in `step_expression` (`crates/typescript_artifacts/src/execution_plan.rs:212-222`).

### The selection

A selection passes every parameter of its field today. `resolved_selection` returns the parameters, and both `validate_selection` (`validation.rs:1083-1095`) and `reader_selection` (`field_declaration.rs:962-974`) pass them to `check_arguments` as `declared`. After the change, `resolved_selection` returns only the parameters without `@global`, so both callers check the written arguments against those.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs:503-509, before
pub(crate) struct ResolvedSelection {
    pub type_arguments: Vec<IsoType>,
    /// `None` when an argument definition of the field did not parse.
    pub parameters: Option<Vec<ArgumentDefinition>>,
    pub record: DiagnosticResult<Option<IsoType>>,
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub(crate) struct ResolvedSelection {
    pub type_arguments: Vec<IsoType>,
    /// The parameters for which a selection passes an argument, in the order
    /// of the declaration. `None` when an argument definition of the field
    /// or a directive of a parameter did not parse.
    pub parameters: Option<Vec<ArgumentDefinition>>,
    pub record: DiagnosticResult<Option<IsoType>>,
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs:542-553, before
    let parameters = field_argument_definitions(db, client, field)
        .as_ref()
        .ok()
        .map(|definitions| {
            definitions
                .iter()
                .map(|definition| ArgumentDefinition {
                    name: definition.name,
                    type_: applied.selected.substitute(definition.type_.reference()),
                })
                .collect()
        });
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
    let parameters = field_argument_definitions(db, client, field)
        .as_ref()
        .ok()
        .zip(field_parameter_directive_sets(db, client, field).as_ref().ok())
        .map(|(definitions, directive_sets)| {
            definitions
                .iter()
                .zip(directive_sets)
                .filter(|(_, directive_set)| **directive_set == ParameterDirectiveSet::None)
                .map(|(definition, _)| ArgumentDefinition {
                    name: definition.name,
                    type_: applied.selected.substitute(definition.type_.reference()),
                })
                .collect()
        });
```

`reader_selection` then gives the step one value for each parameter. It calls a new function with the values that `check_arguments` returned.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, new
/// One value for each parameter, in the order of the declaration. A parameter
/// with `@global` gets `ArgumentValue::Global` with its name, and each other
/// parameter gets the next value of `passed`. `None` when `passed` has fewer
/// values than there are parameters without `@global`.
fn arguments_of_selection(
    names: &[VariableName],
    directive_sets: &[ParameterDirectiveSet],
    passed: Vec<ArgumentValue<VariableName>>,
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let mut passed = passed.into_iter();
    names
        .iter()
        .zip(directive_sets)
        .map(|(name, directive_set)| match directive_set {
            ParameterDirectiveSet::Global => ArgumentValue::Global(name.dereference()).wrap_some(),
            ParameterDirectiveSet::None => passed.next(),
        })
        .collect()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs:962-974, after
    let passed = check_arguments(
        db,
        client,
        Callee::Field(FieldCallee {
            scope,
            field,
            editable: None,
        }),
        resolved.parameters.as_deref(),
        selection.name.location,
        selection.arguments.as_ref(),
        &mut |_| {},
    )
    .ok_or_else(unchecked)?;
    let arguments = arguments_of_selection(
        field_argument_names(db, client, field).clone_err()?.as_slice(),
        field_parameter_directive_sets(db, client, field).clone_err()?.as_slice(),
        passed,
    )
    .ok_or_else(unchecked)?;
```

Before, the result of `check_arguments` was bound to `arguments` directly. The rest of `reader_selection` does not change.

### The plan

`composed_selection_set` (`execution_plan.rs:176-208`) maps each parameter name of a field to the value that the step received. For a parameter with `@global` that value is `ArgumentValue::Global`. A definition that writes its own global in a selection, as in `helper(cache)`, therefore passes the app's value to `helper` as an ordinary argument. The memo and its key do not change.

Three functions that match on `ArgumentValue` get an arm.

- `replace_variables` (`execution_plan.rs:299-345`): `ArgumentValue::Global(name) => ArgumentValue::Global(name.dereference())`.
- `for_each_variable` (`field_declaration.rs:864-880`): `Global` joins the arm of `String`, `Number` and `Boolean`, which visits nothing.
- `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:266-325`): `ArgumentValue::Global(name) => tagged_argument("Global", "name", ...)`, with the name as a string that is cast to `GlobalName`.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: {
        cache: {
          kind: 'Global',
          name: 'cache' as GlobalName,
        },
        termId: {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      },
      data: null,
      nested: record_plan__b490f304aaa827f7,
    },
```

A record plan that names a global is the same for every page, so pages keep sharing record plans.

### The globals of a page

One memo collects the globals of a page and their types. It walks declarations and not plans, so it ends in a project with errors too, and the check of a page can read it.

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, new
/// The globals of the page of the top-level `fn` `text`. A field counts when
/// the `fn` selects it at any depth: in its selection, in a selection set
/// under a selection, in a `fn` in a selection set, or in the selection set
/// of the definition of a field that counts. For each name of a parameter
/// with `@global` of these fields, the result has each type that the name has
/// there, with the fields that declare it with this type.
#[memo]
pub fn loadable_globals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<BTreeMap<VariableName, BTreeMap<IsoType, BTreeSet<SelectableKey>>>> {
    let loadable = anonymous_field(db, client, text).clone_err()?;
    let mut fields = IndexSet::new();
    for_each_selection_in_item(
        loadable.selection.reference(),
        &mut Vec::new(),
        &mut |selection, _| {
            fields.insert(selection.name);
        },
    );
    let mut globals = BTreeMap::<_, BTreeMap<_, BTreeSet<_>>>::new();
    let mut visited = 0;
    while let Some(field) = fields.get_index(visited).copied() {
        visited += 1;
        let definitions = field_argument_definitions(db, client, field).clone_err()?;
        let directive_sets = field_parameter_directive_sets(db, client, field).clone_err()?;
        definitions
            .iter()
            .zip(directive_sets)
            .filter(|(_, directive_set)| **directive_set == ParameterDirectiveSet::Global)
            .try_for_each(|(definition, _)| {
                let type_ = definition.type_.clone_err()?.clone();
                globals
                    .entry(definition.name)
                    .or_default()
                    .entry(type_)
                    .or_default()
                    .insert(field);
                ().wrap_ok::<Diagnostic>()
            })?;
        let definition_set = selectable_reader_selection_set(db, client, field).clone_err()?;
        if let Some(selection_set) = definition_set {
            for_each_selection(selection_set, &mut Vec::new(), &mut |selection, _| {
                fields.insert(selection.name);
            });
        }
    }
    globals.wrap_ok()
}
```

`for_each_selection` and `for_each_selection_in_item` (`field_declaration.rs:885-921`) become `pub(crate)`. They already enter a `fn` in a selection set and each arm of a `when`. The loop adds a field once, so it ends for a field that selects itself.

The memo has the key of `anonymous_field`, the text of one `fn`. It reads the declarations of the fields that this page reaches and of no other field, so an edit of a field that the page does not reach does not run it again. Two pages that reach fields with the name `cache` and two types have two results, and neither is an error.

The memo has three readers.

- The check of a page, below.
- The generator of the module of a top-level `fn`, which takes the one type of each name. The compiler writes files only in a project without errors, so each name has one type there.
- `loadable_function_type_text`, for the hover of a top-level `fn`.

```rust
// from crates/isograph_compiler/src/validation.rs, new
/// Reports each global that the page of `declaration` has with more than one
/// type. Reports nothing when `loadable_globals` has an error, because the
/// declaration that causes it reports that error.
fn global_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    text: &str,
    declaration: &LoadableDeclaration,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
)
```

`loadable_errors` (`validation.rs:269-320`) calls it after `validate_loadable`. It reads `loadable_globals(db, literal.client, loadable_text(text))`. For a name with more than one type it reports one error at the span of `declaration.selection`. The message names one field of each of the first two types, and the `related_information` of the diagnostic has the parameter of each of these fields (`RelatedInformation`, `crates/common_lang_types/src/diagnostic.rs:36-40`). `loadable_errors` is part of `iso_literal_validation_errors`, which `project_errors` reads for every file, so the compiler writes no file while a page has a name with two types. The editor shows the error in the file of the page.

One rule is checked at the declaration, because the object of a page has no type parameter.

```rust
// from crates/isograph_compiler/src/validation.rs, new
/// Reports each parameter with `@global` of `declaration` whose type contains
/// a type parameter of the field.
fn global_parameter_errors(
    declaration: &SelectableDeclaration,
    type_parameters: &IndexSet<TypeParameterName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
)
```

`selectable_declaration_errors` (`validation.rs:684-759`) calls it after `duplicate_argument_definition_errors`, with the type parameters that `field_header_check` returned (`field_declaration.rs:461-466`). The error is at the type of the parameter.

### Generated files

The module of a top-level `fn` takes the object of globals as its first parameter, in place of `environment`.

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, before
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__1db94dea6d192caf from '../../record_plans/1db94dea6d192caf';
import type { TermId } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termId: TermId]
) =>
  environment.store.execute(
    record_plan__1db94dea6d192caf().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
```

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, after
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executePlan } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__1db94dea6d192caf from '../../record_plans/1db94dea6d192caf';
import type { ResponseCache, TermId } from '../../types';

export default (
  globals: { readonly cache: ResponseCache },
  ...parameters: readonly [termId: TermId]
) =>
  executePlan(
    record_plan__1db94dea6d192caf().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
```

The object type has one `readonly` property for each name of `loadable_globals`, in the order of the names. The type of a property is the one type of the name, printed by `imports.iso_type` as the type of a parameter is (`loadable.rs:194`). For a page without a global, the type is `{}`, as for the `parameters` of a field without parameters (`crates/typescript_artifacts/src/param_type.rs:66-70`). `{}` accepts the object that another page needs, and `Record<PropertyKey, never>` does not.

```rust
// from crates/typescript_artifacts/src/loadable.rs:149-156, before
/// `environment: Environment`
fn environment_parameter(imports: &mut ModuleImports) -> DiagnosticResult<TypedName> {
    TypedName {
        name: imports.identifier(LocalName::Generated(ENVIRONMENT))?,
        type_: imports.runtime_type(RuntimeTypeName::Environment)?,
    }
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// `globals: { readonly <name>: <type> }`, with a property for each global of
/// the page of the top-level `fn` `text`.
fn globals_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypedName>
```

`loadable_module` (`loadable.rs:39-114`) calls `globals_parameter` and prints a call of `executePlan` with the arguments `steps`, `parameters`, `globals` and `ROOT_VALUE`. `loadable_function_type_text` (`loadable.rs:132-147`) gets the parameter `text: LoadableText` and calls `globals_parameter` too. `RuntimeTypeName::Environment` goes.

The type of `parameters` of a field comes from `field_argument_definitions` and therefore has the global without a change of the generator.

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs, after
import type { ResponseCache, TermId } from '../../../../types';

export type Root__term__parameters = {
  readonly cache: ResponseCache;
  readonly termId: TermId;
};
```

### Runtime

`Environment`, `Store` and `createNoopStore` go (`libs/isograph-runtime/src/executionPlan.ts:331-355`). Their one reader was the module of a top-level `fn`.

```ts
// from libs/isograph-runtime/src/executionPlan.ts:331-355, before
/** The first argument of a top-level `fn`. */
export type Environment = { readonly store: Store };

/**
 * Runs `plan` on `record` and can keep what the plan constructs. The caller
 * must run the returned cleanup exactly once.
 */
export type Store = {
  readonly execute: (
    plan: ExecutionPlan,
    variables: Variables,
    record: unknown,
  ) => ItemCleanupPair<unknown>;
};

/**
 * The returned store keeps nothing, so each call constructs everything. A field
 * or reader that throws during construction prevents the caller from receiving
 * the cleanup for earlier steps. A cleanup that throws stops the reverse walk.
 */
export function createNoopStore(): Store {
  return {
    execute: (plan, variables, record) => execute(plan, variables, record, []),
  };
}
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * Runs `plan` on `record` with the globals of the page. The caller must run
 * the returned cleanup exactly once. A field or reader that throws during
 * construction prevents the caller from receiving the cleanup for earlier
 * steps. A cleanup that throws stops the reverse walk.
 */
export function executePlan(
  plan: ExecutionPlan,
  variables: Variables,
  globals: Globals,
  record: unknown,
): ItemCleanupPair<unknown> {
  return execute(plan, variables, globals, record, []);
}
```

Each function that receives `variables` also receives `globals` and passes it on without a change.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after (signatures)
function execute(
  plan: ExecutionPlan,
  variables: Variables,
  globals: Globals,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<unknown>;

function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  globals: Globals,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<
  ConstructedRecord & { readonly values: ReadonlyArray<unknown> }
>;

function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
  globals: Globals,
): CleanupFn;

function constructLoadable(
  step: LoadableStep,
  variables: Variables,
  globals: Globals,
  values: Values,
  record: unknown,
  mutableCleanups: Set<CleanupFn>,
  isCleanedUp: () => boolean,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown>;
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts:568-578, before
function substitute(
  args: Args,
  variables: Variables,
): FieldInput['parameters'] {
  return Object.fromEntries(
    Object.entries(args).map(([name, value]) => [
      name,
      argumentValue(value, variables),
    ]),
  );
}
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
function substitute(
  args: Args,
  variables: Variables,
  globals: Globals,
): FieldInput['parameters'] {
  return Object.fromEntries(
    Object.entries(args).map(([name, value]) => [
      name,
      argumentValue(value, variables, globals),
    ]),
  );
}

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
  globals: Globals,
): unknown {
  switch (value.kind) {
    case 'Variable':
      return variables[value.index];
    case 'Global':
      return globals[value.name];
    case 'Literal':
      return value.value;
    case 'Object':
      return Object.fromEntries(
        value.value.map(([name, entry]) => [
          name,
          argumentValue(entry, variables, globals),
        ]),
      );
    case 'List':
      return value.value.map((item) => argumentValue(item, variables, globals));
  }
}
```

`FieldInput` does not change. The runtime reads no property of a global and passes the value through as it is.

### A `fn`

- A top-level `fn` is where a plan starts at the root. The app calls it with the object of globals and then its own arguments, as in `iso(...)({ cache }, route.termId)`. The arguments of a `fn` stay positional in this doc. Decision 2 has the open question.
- A `fn` in a selection set has no parameter for globals (`loadable_function_type`, `crates/typescript_artifacts/src/loadable.rs:170-205`). `constructLoadable` passes the globals of its page to the plan of each call. The caller of such a `fn` passes only the arguments of the `fn`.
- A parameter of a `fn` and a global can have one name. `fn(cache: Number) => count(cache)` passes the parameter of the `fn`, because a selection never writes a global. The property `cache` of the object and the positional argument `cache` are in two places at the call.

### Presidents demo

The cache of responses becomes a value that the app creates and passes. The functions of ten fields declare `cache: ResponseCache @global`: `President.funFact`, `President.birthplace`, `President.facts`, `PresidentId.fetch`, `TermId.fetch`, `Root.presidents`, `Root.presidentsConnection`, `Root.term`, `Root.neighbor` and `Term.predecessor`. Each of them calls `cache.fetch(url)` where it calls `fetchWithCache(url)` or `sendRequest(url)` today. The key of an entry stays the URL of the request, inside the functions of the author. Isograph calls no method of the cache.

```ts
// from demos/presidents/src/data-layer/responseCache.ts, new
// `createResponseCache` is `fetchWithCache`, `startRequest` and `forget` of
// demos/presidents/src/data-layer/fetchCache.ts:27-63. The delta: `requests`
// is a local of `createResponseCache` and not of the module, and the check of
// `fetchCacheEnabled` (fetchCache.ts:30-32) is gone.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';

export type Responses = {
  /**
   * The request for `url`, in a pair with a cleanup that the caller runs
   * once.
   */
  readonly fetch: <T>(url: string) => ItemCleanupPair<PromiseWrapper<T>>;
};

export const ResponseCache = iso(`entity ResponseCache`)<Responses>();

/** Each call sends its own request. */
export const withoutCache: Responses = { fetch: fetchDisposable };

type CachedRequest = {
  readonly wrapper: PromiseWrapper<unknown>;
  readonly cancel: () => void;
  callers: number;
};

/**
 * All calls with one URL share one request, and its response stays in memory.
 * A request is cancelled when every caller has run its cleanup before the
 * response arrives. A failed response is not kept.
 */
export function createResponseCache(): Responses {
  const requests = new Map<string, CachedRequest>();

  function startRequest(url: string): CachedRequest {
    const [wrapper, cancel] = fetchDisposable<unknown>(url);
    const request = { wrapper, cancel, callers: 0 };
    requests.set(url, request);
    wrapper.promise.catch(() => forget(url, request));
    return request;
  }

  function forget(url: string, request: CachedRequest): void {
    if (requests.get(url) === request) {
      requests.delete(url);
    }
  }

  return {
    fetch<T>(url: string): ItemCleanupPair<PromiseWrapper<T>> {
      const cached = requests.get(url);
      if (cached != null) {
        log('request-cached', url);
      }
      const request = cached ?? startRequest(url);
      request.callers++;
      return [
        request.wrapper as PromiseWrapper<T>,
        function cleanup() {
          request.callers--;
          if (request.callers === 0 && request.wrapper.result == null) {
            request.cancel();
            forget(url, request);
          }
        },
      ];
    },
  };
}
```

```ts
// from demos/presidents/src/application/globals.ts, new
import { createCell } from '../data-layer/cell';
import {
  createResponseCache,
  type Responses,
  withoutCache,
} from '../data-layer/responseCache';

export const fetchCacheEnabled = createCell(false);

let responseCache = createResponseCache();

export function setFetchCacheEnabled(enabled: boolean): void {
  responseCache = createResponseCache();
  fetchCacheEnabled.set(enabled);
}

/** The globals of a page that starts now. */
export function globals(): { readonly cache: Responses } {
  return {
    cache: fetchCacheEnabled.getUnsafe() ? responseCache : withoutCache,
  };
}
```

```ts
// from demos/presidents/src/data-layer/fields.ts:166-173, before
export const fetchTermWithId = iso(`
  field TermId.fetch to Term @disposable @description(
    "The promise rejects if no term has the ID, such as 38."
  )
`)(({ self }) => {
  const subject = `TermId(${self}).fetch`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchWithCache<Option<Term>>(`/terms/${self}`);
```

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const fetchTermWithId = iso(`
  field TermId.fetch(
    cache: ResponseCache @global
  ) to Term @disposable @description(
    "The promise rejects if no term has the ID, such as 38."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `TermId(${self}).fetch`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${self}`);
```

```ts
// from demos/presidents/src/application/App.tsx:32-54, before
function load(route: Route) {
  switch (route.kind) {
    case 'Gallery':
      return iso(`fn(termId: TermId) => GalleryPage(termId)`)(
        environment,
        route.termId,
      );
```

```ts
// from demos/presidents/src/application/App.tsx, after
function load(route: Route) {
  switch (route.kind) {
    case 'Gallery':
      return iso(`fn(termId: TermId) => GalleryPage(termId)`)(
        globals(),
        route.termId,
      );
```

The other three `fn`s of `App.tsx` and `loadFavorites` in `demos/presidents/src/application/pages/FavoritesPage.tsx:28` pass `globals()` in the same place. `sendRequest` in `demos/presidents/src/data-layer/request.ts:12` gets the first parameter `cache: Responses` and calls `cache.fetch` twice. `Log.tsx:4-5` imports the cell and its setter from `globals.ts`. `fetchCache.ts` and `demos/presidents/src/environment.ts` are deleted.

One behavior of the demo changes. A page keeps the cache that it started with, so the switch in the log applies to the pages that start after it. Today it also applies to the later requests of an open page.

The demo shows two pages that share responses, because both get the same object, and a function that uses no cache, because its field declares no global.

### Steps

1. B1, not behavior-preserving. The runtime gets `Globals`, `GlobalName`, the kind `'Global'` and `executePlan`, and loses `Environment`, `Store` and `createNoopStore`. The module of a top-level `fn` takes `globals: {}` and calls `executePlan`. The demo passes `{}` and deletes `environment.ts`.
2. B2, behavior-preserving addition. `ArgumentValue::Global` and its three arms. Nothing constructs it yet.
3. B3, behavior-preserving addition. `global_directive`, `GlobalDirectiveParameters`, `ParameterDirectiveSet`, `parameter_directive_set` and `field_parameter_directive_sets`. No target accepts the directive yet.
4. B4, behavior-preserving addition. `loadable_globals`, `global_type_errors`, `global_parameter_errors` and `globals_parameter`. The module of a top-level `fn` gets its object type from `loadable_globals`, which is empty for every `fn`.
5. B5, not behavior-preserving. `DirectiveTarget::Parameter(ParameterOwner)` accepts `@global` on a parameter of a field. `resolved_selection` leaves out the parameters with `@global`, and `reader_selection` calls `arguments_of_selection`. The hover and the completion of directives get `@global`. The PR updates `docs-website/docs/design-docs/mental-model.md`.
6. B6, demo. `responseCache.ts`, `globals.ts`, the ten fields and the five pages. It lands with B5.

## Decisions for the owner

### 1. The plan's argument values get the kind `Global`

This adds a kind to the argument values of the execution plan and one parameter to the functions of the runtime that run a plan.

- `Global`, held. A record plan names the global, so it is the same for every page. The compiler's memos keep their keys.
- Positions, with what exists. The variables of a page are its arguments and then its globals in the order of their names, and a step has `{ kind: 'Variable', index }`. The index of a global then depends on the page. Record plans are shared between pages and their keys do not contain the page (`crates/isograph_compiler/src/record_plan_key.rs:9-12`), so every record plan below a field with a global is generated once for each page with another number of arguments or another set of globals. `composed_selection_set` needs the positions of the page's globals in its key, and those are known only after the whole plan of the page is composed.

### 2. What the app passes where a plan starts

Whether a `fn` is called with positional arguments or with one object of arguments is an open question with the owner. This doc keeps the positional form of today (`crates/typescript_artifacts/src/loadable.rs:59-79`). The options for the globals:

- One object of globals as the first argument of every top-level `fn`, held. It replaces `environment`. A page without a global takes `{}`. A new global below a page changes the type of the object, and the error names the missing property. This holds for both forms of the arguments of a `fn`.
- The object only for a `fn` that has a global. An app without globals writes no `{}`. A new global below a page then changes the number of arguments, and the error is `Expected 2 arguments, but got 1`, which does not name the global.
- The globals as further positional arguments, in the order of their names. The order is not visible at the call, and two globals of one type can be passed in the wrong order without an error.
- One object for the arguments of the page and its globals, if a `fn` takes an object. A parameter of the `fn` with the name of a global is then a collision, and the error depends on every field that the page reaches.

### 3. `self` is the value now

- Now, held. Part A removes `FieldSelf::Id`, `selfKey` and `@id`. Six functions and eight log lines of the demo read `self.id`.
- Later. REST without a cache runs either way. `self` stays the ID on a struct with `@id`, the model's statement 1 stays false for those fields, and a function that reads `self.president` cannot be written.

### 4. `@global` on a parameter of a `fn`

- An error, held. A caller passes each argument of a `fn`, so the directive has no meaning there. The cost is `ParameterOwner`.
- Accepted on a `fn` in a selection set, where the page's global would take the place of an argument of the caller. No field of the demo needs it.

### 5. A global whose type has a type parameter

The owner did not ask for this rule.

- An error at the declaration, held. `field<T> T.cached(cache: Cache<T> @global)` has no type that the object of a page can state.
- The type with the type arguments of each selection. A field on `T` that a page selects on two records then gives one name two types, which is the collision of a page, for a single declaration.
