# Anonymous fields

An anonymous field is a record type, declared parameters and a selection. It can have type parameters. It has no name and no function, and its value is the value of its selection. A top-level `loadable` literal declares one and gives the application the function that runs it.

```ts
// from demos/presidents/src/application/App.tsx
iso(`loadable(termNumber: TermNumber) Root.GalleryPage(termNumber)`)(
  null,
  route.number,
);
```

```ts
// from demos/presidents/src/application/pages/FavoritesPage.tsx
const loadFavorites = iso(`
  loadable(ids: Array<PresidentId>) Root {
    terms(ids) {
      number
      Card
    }
  }
`);
```

The first call returns the value of `GalleryPage` and its cleanup. `loadFavorites(null, ids)` returns the object `{ terms }` and its cleanup.

[mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) defines record, selectable, selection and selection set. Upstream paths are in `isograph` at `262ee53df`.

## Two positions, one construct

`loadable` stands in two positions. At the top level of a literal it names a record type. In a selection it reads the current record. Both positions declare an anonymous field and give a function. A call of the function runs the plan of the anonymous field and returns the value in a pair with its cleanup.

```text
// top level
loadable(ids: Array<PresidentId>) Root { terms(ids) { number } }

// in a selection
field Root.Sidebar {
  favorites: loadable(ids: Array<PresidentId>) { terms(ids) { number } }
}
```

```ts
// the value of the top-level literal
(record: Root, ids: ReadonlyArray<PresidentId>) => ItemCleanupPair<{ terms }>

// the type of data.favorites
(ids: ReadonlyArray<PresidentId>) => ItemCleanupPair<{ terms }>
```

There are three differences:

- The top level names the record type.
- Its function takes the record as the first argument. In a selection the record is the one that the selection reads.
- It has no alias, because no object holds its value.

Everything else follows one rule in both positions. Parameters are declared with their types, every argument is written, and an omitted argument is an error.

This doc covers the top level. [loadable.md](loadable.md) covers `loadable` in a selection and uses the type, the plan key, the planner function, the plan file and the runtime function of this doc. On i2 today, the top level accepts only `Type.field` without arguments, and the function takes the parameters of the field although the literal does not mention them. Change 3 replaces that form.

## The grammar and the value rule

```text
item      := [alias ':'] selection
selection := field [type arguments] [arguments] [set]
           | 'as' Variant selection
           | set
           | 'match' [selection] '{' arms '}'
           | 'loadable' [type parameters] [parameters] selection
set       := '{' items '}'
arm       := pattern '=>' selection

top level := 'loadable' [type parameters] [parameters] Type
             ( '.' field [type arguments] [arguments] [set] | selection )
```

One rule gives the value of each selection:

- The value of a field is what the field gives its reader. With a set, the field applies its own structure to the object of the set.
- The value of a set is an object with one property for each item.
- The value of `as V S` is the value of `S` on the payload, or null.
- The value of `match S { arms }` is a tagged union with the value of the arm.
- The value of `loadable<T>(p) S` is `<T>(p) => ItemCleanupPair<the value of S>`.

A selection has a default name if it starts with a field or a variant: a field gives its own name, `as Some` gives `Some`, and `match foo` and `loadable foo` give `foo`. A set and `match { ... }` have none, so they need an alias inside a selection set.

This doc implements the grammar at the top level for every selection that i2 parses in a selection set. [aliased-selection-set.md](aliased-selection-set.md) adds the set as an item. [loadable.md](loadable.md) adds `loadable` in a selection, `match` on any operand, and any selection after `=>` and after `as Variant`. Until then, `as Variant` takes a set and `match` without an operand parses only after `=>`, as today.

The record type stands in one place for every form, directly after the parameters. A `.` joins it to a field, and any other selection follows it:

```text
loadable(n: TermNumber) Root.term(n) { name }
loadable Root { currentTerm { name } }
loadable(n: TermNumber) Root match term(n) { Some => { name } None => {} }
loadable Option<Term> as Some { name }
```

`loadable match Root.term(n) { ... }` is a syntax error. The type would stand inside the operand there, and in `as Some { ... }` and `{ ... }` no field exists that could hold it.

### Type parameters

A `loadable` declares type parameters directly after the keyword:

```text
loadable<T, U>(key: U) Array<T>.get<U>(key)
loadable<T> T.describe
loadable<T> Root.empty<T>
```

```ts
// the types of the three functions
<T, U>(record: ReadonlyArray<T>, key: U) => ItemCleanupPair<...>
<T>(record: T) => ItemCleanupPair<...>
<T>(record: Root) => ItemCleanupPair<...>
```

A declared field has two lists. The list after `field` belongs to the parent type, and its types come from the record that a selection reads. The list after the name belongs to the field, and its types come from the selection. A `loadable` has one list, because one caller supplies everything: the arguments in both positions, and at the top level also the record. The list after `loadable` is therefore not the list after `field`. Its parameters can stand in the record type, in the parameter types and in type arguments inside the selection.

TypeScript infers `T` and `U` from the arguments of the call. The `T` of `Root.empty<T>` stands in no argument, so the caller writes it: `iso(...)<User>(null)`. Without it, TypeScript uses `unknown`. The declared field `empty` has the same property. I checked these calls with TypeScript 5.6.3.

These are errors:

- `loadable<T, T>` and `loadable<User>`, where `User` is a type, have the messages that a field has today.
- `loadable<T> Root.foo`: "The type parameter `T` of `loadable` is not used."

A plan holds no type arguments, so one plan file and one function file serve every `T`. A record type that is a bare parameter has no entity, so the plan of `loadable<T> T.describe` is in `$any/anonymous_fields`, next to the record plans that `$any` has today. I ran the planner of i2 on `describe<V>(b)` under a bare `T`. The plan has one step and holds no type.

## What an anonymous field is

An anonymous field shares these properties with a field that a literal declares:

- It has a record type, type parameters and declared parameters, with the same type rules and the same errors.
- Its selection reads that record, and its parameters are in scope at any depth.
- A plan constructs it, and running the plan gives a value and a cleanup.

It differs in these ways:

- It has no function. The value is the value of the selection itself, so `loadable(n: TermNumber) Root.foo(n)` gives the value of `foo`.
- It is not a selectable. A selectable is a named pointer that a selection can use, and nothing can select an anonymous field by name.
- It has no `to` clause, no directives and no description. The type of its value is the type of its selection.
- It creates no entity. A `field` without `to` creates an anonymous entity, which is the target of that one named selectable. An anonymous field points to nothing new.

## What the user writes and gets

- `loadable Root.MountRushmorePage` gives `(record: Root) => ItemCleanupPair<the value of the field>`.
- `loadable Root { a b }` gives `(record: Root) => ItemCleanupPair<{ a, b }>`. Equal selections share one construction, as in any set. `loadable Root {}` gives `{}`.
- Each call constructs again. The caller runs the cleanup exactly once, and it disposes everything that the call constructed, in reverse order.
- The braces of a set stand on the line of the type, as they stand on the line of a field.

The compiler reports these errors:

- `loadable Root.GalleryPage` without the argument: "Missing argument `termNumber` for `Root.GalleryPage`." This is the message for any selection.
- `loadable Root.GalleryPage(n)`: "Undeclared variable `n` in `loadable`."
- `loadable(n: Number, n: Number) Root.foo(n)`: "`loadable` declares `n` more than once."
- `loadable(n: Number) Root.MountRushmorePage`: "The parameter `n` of `loadable` is not used." No function receives the parameters, so an unused one has no effect. A `field` passes its parameters to its function and keeps accepting unused ones.
- `loadable Root`: "Expected '.' or a selection set, like '{ name }' or '{}', found nothing more."
- `pages: loadable Root.foo`: the literal starts with `pages`, so this is today's error for a literal that does not start with a keyword. The top level needs no error of its own for an alias.
- An error inside the selection is reported at its place in the literal, as inside a `field`.

## The generated files

An anonymous field has two files.

- `<Entity>/anonymous_fields/<hash>.ts` holds the plan. The hash is of the resolved selection, so two literals that mean the same share it. [loadable.md](loadable.md) uses the same file for `loadable` in a selection.
- `loadables/<hash>.ts` holds the function of one top-level literal. The hash is of the text of the literal, because the Babel and SWC plugins compute the import path from that text and know nothing else.

```ts
// generated by crates/typescript_artifacts/src/loadable.rs
// __isograph/loadables/41fb2e1d69cba5d5.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../Root/fields/GalleryPage/output_type';
import Root__anonymous_field__7481b72a84e762a2 from '../Root/anonymous_fields/7481b72a84e762a2';
import type { Root, TermNumber } from '../types';

export default (
  record: Root,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  executeLoadable(
    Root__anonymous_field__7481b72a84e762a2(),
    parameters,
    record,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
```

The plan of `loadable(ids: Array<PresidentId>) Root { terms(ids) { ... } }` ends in the step that builds the object:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
// __isograph/Root/anonymous_fields/<hash>.ts
let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__terms__resolver,
    args: [{ kind: 'Variable', index: 0 }],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Term__record_plan__…,
  },
  {
    kind: 'ConstructOpaqueField',
    field: returnData,
    args: [],
    data: [{ alias: 'terms' as SelectionName, valueIndex: 0 }],
  },
]);
```

This is the one place where this design depends on `returnData` of [aliased-selection-set.md](aliased-selection-set.md). The last value of a plan is always the value of the anonymous field, so `executeLoadable` and the executor do not change:

- A field is the last step of its own plan, because the fields that it reads come first. One reader selects it, so its step appends one value.
- `as V { ... }` is a plan with one step.
- `match foo { ... }` is a step of `foo` whose reader picks the arm.
- A set ends in the `returnData` step.

I ran the plan of a set through the executor on i2. It returns the object, returns `{}` for an empty set, and disposes the fields in reverse order.

### The file name

The text is everything between the backticks as the source file has it, with each CRLF and each CR replaced by LF. The hash is the first 8 bytes of its SHA-256 as 16 hexadecimal digits, which is how `record_plan_file` in `names.rs` names a record plan. The compiler, the Babel plugin and the SWC plugin hash the same text:

- The compiler reads the slice of the source file.
- Babel's `quasi.value.raw` has LF already and keeps escapes as written. I checked this with `@babel/parser`.
- SWC's `TplElement.raw` is the slice of the source file, according to `parse_tpl_element` in `swc_ecma_parser`. I read that function and did not run it.

The folder `loadables` stands next to the folders of the entities. An entity name starts with an uppercase letter, so no entity can have that folder.

This has consequences while a literal is being edited:

- Each edit of the text renames the file, also an edit of whitespace. Until the daemon has written the new file, the import does not resolve and `iso(...)` has the TypeScript error "No overload matches this call". The daemon compiles 100 ms after the last change. Vite 5.4.21 shows its error overlay in between and reloads the page by itself when the file appears. I tested that reload.
- The compiler writes files only when the project has no error. While any error remains, an edited literal has no file and its module does not load. Today the path stays the same, so the application keeps running the plan of the last good text.
- The daemon deletes the file of a text that no literal has any more.
- Two literals with equal text, in one file or in two, share one file and one overload.
- Two literals that differ only in whitespace have two function files and one plan file.

These alternatives break something:

- The name of the field, as today, does not exist for `loadable Root { a b }`, and two literals can select one field with different parameters.
- A hash of the text without its insignificant whitespace needs a tokenizer in JavaScript, in the SWC plugin and in the compiler, because whitespace inside strings and descriptions is significant. If two of them disagree on one input, the import points to a file that does not exist.
- A name that the user writes would be a second name to keep unique, for something that nothing refers to by name.

### The overloads in `iso.ts`

`iso.ts` has one overload for each text, and its parameter type is that text:

```ts
// generated by crates/typescript_artifacts/src/iso.rs
export function iso(
  literal: `loadable(termNumber: TermNumber) Root.GalleryPage(termNumber)`,
): typeof loadable__41fb2e1d69cba5d5;

export function iso(
  literal: `
  loadable(ids: Array<PresidentId>) Root {
    terms(ids) {
      number
      Card
    }
  }
`,
): typeof loadable__d73517df328b8c89;
```

The type is a template literal type with the raw text, so TypeScript decodes its escapes exactly as it decodes those of the call. With TypeScript 5.6.3 I checked these cases:

- Two literals of about 13,000 characters each get their own overload.
- `loadable Root.foo` and `loadable Root.foo { b }` are told apart, in any order of the overloads.
- A literal with `\u0041`, `` \` `` and `\${` matches, and a call in a CRLF file matches an overload in an LF file.
- 300 overloads for fields next to them leave the check at 0.47 s.
- The printer and the formatter of `typescript_artifacts` keep the raw text unchanged.

These alternatives break something:

- `MatchesWhitespaceAndString`, which the overloads of `field` use, matches a prefix of the literal. `loadable Root.foo` is a prefix of `loadable Root.foo { b }`, and two selection sets can share any prefix, so the order of the overloads would decide the type.
- A type that removes all whitespace before it compares gives TS2589, "Type instantiation is excessively deep", for a literal of about 2,000 characters.
- TypeScript cannot compute a hash in a type.

## Change 1: `match` is a selection

A top-level loadable holds one selection without an alias, and so do an arm and the operand of `match` in [loadable.md](loadable.md). Today `match foo { ... }` is a field whose body is a list of arms. Then `match` cannot hold any other operand, and a second type, `SelectionBody`, exists beside `SelectionItem`. This change makes `match` a kind of `SelectionItem` and removes `SelectionBody`. The same literals parse, the same errors are reported, and the same files are generated.

The prefactor of [aliased-selection-set.md](aliased-selection-set.md) moves the alias into `AliasedSelection { reader_alias, item: WithSpan<SelectionItem> }`. The snippets start from there.

```rust
// from crates/isograph_parser/src/selections.rs, before
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    SelectionSet(SelectionSet),
}

pub struct Selection {
    pub name: WithSpan<SelectionNameWrapper>,
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    pub arguments: Option<WithSpan<ArgumentList>>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    pub selection_set: Option<Result<WithSpan<SelectionBody>, ()>>,
}

pub enum SelectionBody {
    Fields(SelectionSet),
    Match(MatchArms),
}

pub struct MatchArm {
    pub pattern: WithSpan<ArmPattern>,
    pub body: Result<WithSpan<SelectionBody>, ()>,
}

pub enum SelectionBodyParent<'a> {
    Field(PathLink<'a, SelectionPath<'a>>),
    MatchArm(PathLink<'a, MatchArmPath<'a>>),
}
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// A selection reads one value from one record.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    SelectionSet(#[parent_variant(Item)] SelectionSet),
    Match(MatchSelection),
}

/// `match foo { Some => { name } None => {} }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchSelection {
    /// `None` matches the record that the selection reads.
    #[resolve_field]
    #[parent_variant(MatchOperand, recursive)]
    pub operand: Option<WithSpan<Box<SelectionItem>>>,
    #[resolve_field(ok)]
    pub arms: Result<WithSpan<MatchArms>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Selection {
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<SelectionNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(Selection)]
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(Selection, recursive)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = MatchArmSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchArm {
    #[resolve_field]
    pub pattern: WithSpan<ArmPattern>,
    #[resolve_field(ok)]
    #[parent_variant(MatchArm, recursive)]
    pub body: Result<WithSpan<SelectionItem>, ()>,
}

/// The place where a selection stands, which decides the record it reads.
#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    MatchOperand(PathLink<'a, MatchSelectionPath<'a>>),
    MatchArm(PathLink<'a, MatchArmPath<'a>>),
}

pub type MatchSelectionPath<'a> =
    PositionResolutionPath<&'a MatchSelection, SelectionItemParent<'a>>;
pub type MatchArmsPath<'a> = PositionResolutionPath<&'a MatchArms, MatchSelectionPath<'a>>;
```

`match foo { ... }` parses to a `Match` whose operand is the field `foo` without a set. An arm `Some => match { ... }` holds a `Match` without an operand, and any other arm holds a `SelectionSet`. In this doc the parser produces no other operand and no other arm. As today, `match` is a keyword only before a name on the same line in a set, and `match` without an operand parses only after `=>`.

`AliasedSelection::response_name` uses the default name of its item:

```rust
// from crates/isograph_parser/src/selections.rs, after
impl SelectionItem {
    /// The name of the value when the selection has no alias.
    pub fn default_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        match self {
            Self::Field(field) => field.name.wrap_some(),
            Self::Variant(variant) => variant
                .name
                .map(|name| SelectionNameWrapper(name.0.unchecked_conversion()))
                .wrap_some(),
            Self::Match(matched) => matched.operand.as_ref()?.item.default_name(),
            Self::SelectionSet(_) => None,
        }
    }
}
```

### The resolved selection

The compiler has the same two types, `ReaderSelectionItem` and `ReaderBody`. `ReaderSelectionItem` stays, for three reasons. It is the resolved form of `SelectionItem`, and the parser's counterpart of `ReaderBody` disappears. The map of a selection set already holds it. `ReaderBody` is generic over what its two variants hold, because the parser's result, a borrowed form, a key and a generated reader all use it, and one enum of selections needs none of that.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(ReaderSelection<TVariable, TTypeArguments>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
}

pub enum ReaderBody<F, M> {
    Fields(F),
    Match(M),
}

pub type NestedSelectionSet<V, A = Vec<IsoType>> =
    ReaderBody<NestedFields<V, A>, ReaderMatch<V, A>>;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// A selection with its names resolved.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(Box<ReaderSelection<TVariable, TTypeArguments>>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
    Match(ReaderMatch<TVariable, TTypeArguments>),
}

/// The selection on the target of a field or on the payload of an arm.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NestedSelectionSet<TVariable, TTypeArguments = Vec<IsoType>> {
    pub selection: ReaderSelectionItem<TVariable, TTypeArguments>,
    /// Unit variants and unresolved type parameters have no outer entity.
    pub entity: Option<EntityName>,
}
```

`Field` is boxed because a field holds a `NestedSelectionSet`, which now holds a `ReaderSelectionItem`. `ReaderVariant` keeps its `NestedFields`, because `as V` takes only a set. `ReaderMatch` keeps its fields. `match foo { ... }` resolves to the field `foo` whose nested selection is a `Match`, so the planner receives what it receives today.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
pub type RecordPlanReader = ReaderBody<
    MemoRef<ReaderSelectionSet<PlanVariable, ()>>,
    MemoRef<ReaderMatch<PlanVariable, ()>>,
>;

pub type PlanReader = ReaderBody<PlanSelectionSet, MatchProjection>;
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub type RecordPlanReader = MemoRef<ReaderSelectionItem<PlanVariable, ()>>;

/// How a record plan makes the data of one selection from its values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanReader {
    Fields(PlanSelectionSet),
    Match(MatchProjection),
}
```

### One function for a selection

Each pass over a selection set is a loop with a `match` over the item. The body of each loop becomes a function over one item, and the function over a set calls it. Change 3 calls these functions for the selection of a loadable.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
pub(crate) fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    item: &SelectionItem,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
)
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn reader_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    item: WithSpan<&SelectionItem>,
) -> DiagnosticResult<ReaderSelectionItem<VariableName>>
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub(crate) fn compose_item(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    item: &ReaderSelectionItem<VariableName>,
) -> ReaderSelectionItem<PlanVariable, ()>

/// Adds the steps whose values `item` reads. `parents` holds the steps from
/// the declaration to `item`, outermost first.
fn insert_item<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    entered: &mut Vec<SelectableKey>,
    parents: &mut Vec<SelectionStep>,
    item: &'db ReaderSelectionItem<PlanVariable, ()>,
) -> Result<(), PlanError>
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
/// The type of the value that a selection reads.
pub(crate) fn item_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: SelectableKey,
    item: &ReaderSelectionItem<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType>
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// Appends the text that the hash of a plan is made of.
fn push_item_text(text: &mut String, item: &ReaderSelectionItem<PlanVariable, ()>)
```

The functions that take a `SelectionBody` or a `ReaderBody` today, such as `validate_body`, `compose_nested`, `push_nested_selections`, `nested_type` and `push_nested_text`, become part of the functions over one item. The parent has a span because the error for `match` on a type that is not an enum points at the name that has the type.

I built this change together with the alias prefactor in a copy of i2 at `0b5354b73`, with other type names. The presidents demo regenerated with no change in its 111 files, and no language server fixture changed.

## Change 2: files and overloads by the text of the literal

The literal is still `loadable Type.field`. Its function file moves to `loadables/<hash>.ts`, both plugins import that path, and `iso.ts` compares the exact text. The plan file stays where it is until change 3.

### The text of a literal

```rust
// from crates/common_lang_types/src/string_key_types.rs, after
/// The text of a top-level `loadable` literal, with LF line ends.
string_key_newtype!(LoadableText);
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub fn loadable_text(iso_literal_text: &str) -> LoadableText {
    iso_literal_text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .intern()
        .to()
}

/// Each text of a top-level `loadable`, with the first literal that has it.
#[memo]
pub(crate) fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<LoadableText, LiteralSite> {
    let mut literals = BTreeMap::new();
    source_iso_literal_items(db, client)
        .filter(|source| matches!(source.item, IsoLiteralItem::Loadable(_)))
        .for_each(|source| {
            literals
                .entry(loadable_text(source.extraction.iso_literal_text.as_str()))
                .or_insert(LiteralSite {
                    path: source.path,
                    span: source.extraction.span(),
                });
        });
    literals
}
```

A literal that does not parse is not in the map. No file is written then, because the project has an error.

In this change `loadable_keys` returns `DeclarationKeys<(LoadableText, LoadableKey)>`, and `loadable_file` receives the text. Change 3 deletes `loadable_keys` and `LoadableKey`.

### The names

```rust
// from crates/typescript_artifacts/src/names.rs, before
pub(crate) struct LoadableFile {
    entity: EntityName,
    selectable: SelectableName,
    arguments: CanonicalTypeArguments,
}

pub(crate) fn loadable_file<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &'a LoadableKey,
) -> DiagnosticResult<(LoadableFile, &'a [IsoType])>
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// The file of one text, by the hash of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LoadableFile(u64);

pub(crate) fn loadable_file(text: LoadableText) -> LoadableFile {
    LoadableFile(hash_of_text(text.lookup()))
}

/// The first 8 bytes of the SHA-256 of `text`, most significant byte first.
fn hash_of_text(text: &str) -> u64 {
    Sha256::digest(text)
        .iter()
        .take(8)
        .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>())
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn loadable_module_path(file: LoadableFile) -> String {
    format!("loadables/{:016x}", file.0)
}

pub(crate) fn loadable_import_name(file: LoadableFile) -> String {
    format!("loadable__{:016x}", file.0)
}
```

`record_plan_file` calls `hash_of_text` too.

### The overload

```rust
// from crates/typescript_artifacts/src/module.rs, after, in enum TypeScriptType
    /// `` `<raw text>` ``
    TemplateLiteral(String),
```

```rust
// from crates/typescript_artifacts/src/iso.rs, before
struct Overload {
    literal: String,
    returns: TypeScriptType,
}
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after
enum Overload {
    Declaration(DeclarationOverload),
    Loadable(LoadableOverload),
}

/// `iso<T>(literal: T & MatchesWhitespaceAndString<'<header>', T>)`
struct DeclarationOverload {
    header: String,
    returns: TypeScriptType,
}

/// ``iso(literal: `<text>`)``
struct LoadableOverload {
    text: LoadableText,
    returns: TypeScriptType,
}
```

The signature of a `LoadableOverload` has no type parameter, and its parameter has the type `TypeScriptType::TemplateLiteral(text)`. The overloads of declarations come first, in the order of `overload_order`. The loadables follow, in the order of their texts. A declaration starts with another keyword, so no literal matches both. `loadable_overload` builds its value from the text and no longer writes `loadable Type.field`.

### The plugins

Both plugins recognize `loadable` by its keyword and hash the raw text. They no longer read the type, the field or the type arguments, so `loadable<T>(` and `loadable(` need nothing in the plugins.

```js
// from libs/isograph-babel-plugin/compileTag.js, before
const operationRegex =
  /^\s*(?:(loadable)\s+|field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+))([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?/;
```

```js
// from libs/isograph-babel-plugin/compileTag.js, after
const loadableRegex = /^\s*loadable\b/;

const fieldRegex =
  /^\s*field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+)[A-Za-z_][A-Za-z0-9_]*\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*[A-Za-z_]/;

/** @param {string} raw the text between the backticks */
function loadableHash(raw) {
  return createHash('sha256')
    .update(raw.replace(/\r\n?/g, '\n'))
    .digest('hex')
    .slice(0, 16);
}
```

`createHash` comes from `node:crypto`. `parseIsoLiteral` returns `{ kind: 'loadable', hash: loadableHash(content) }`, and `compileImportStatement(t, path, hash, file)` builds the path `/__isograph/loadables/${hash}.ts` with the name hint `loadable`. The rest of that function stays.

```rust
// from crates/swc_isograph_plugin/src/lib.rs, before
struct LoadableLiteral {
    pub field_type: String,
    pub field_name: String,
}
```

```rust
// from crates/swc_isograph_plugin/src/lib.rs, after
/// The hash in the name of the literal's file, as 16 hexadecimal digits.
#[derive(Debug, Clone)]
struct LoadableLiteral(String);

impl LoadableLiteral {
    fn new(raw: &str) -> Self {
        let text = raw.replace("\r\n", "\n").replace('\r', "\n");
        let hash = Sha256::digest(text)
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        Self(hash)
    }
}
```

`parse_iso_template_literal` passes `first.raw` to `LoadableLiteral::new` when `LOADABLE_REGEX`, which is `^loadable\b`, matches the trimmed text. It hashes the raw text before it trims the text or replaces a byte order mark. `path_for_artifact` ends in `loadables/<hash>.ts`, and the identifier of the import is `_loadable__<hash>`. The crate gains the dependency `sha2`, which the compiler uses already.

The path is a contract between the compiler and both plugins, so all three change in one PR. The syntax is specific to i2, so the plugins on `main` do not change.

## Change 3: the anonymous field

### Parser

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
pub struct LoadableDeclaration {
    pub parent_type: WithSpan<TypeAnnotation>,
    pub name: WithSpan<SelectableNameWrapper>,
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
/// `loadable(id: FooId) Root.foo(id)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableDeclaration {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(LoadableDeclaration)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(LoadableDeclaration)]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field]
    #[parent_variant(LoadableDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(LoadableDeclaration)]
    pub selection: WithSpan<SelectionItem>,
}

/// The keyword is a node because the editor shows the function's type and
/// file on it.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableKeyword;

pub type LoadableKeywordPath<'a> =
    PositionResolutionPath<&'a LoadableKeyword, LoadableDeclarationPath<'a>>;
```

The directives of a field in the selection are in its own `Selection`, so the declaration holds none. `TypeParameterListParent` gains `LoadableDeclaration(LoadableDeclarationPath<'a>)`. `SelectionItemParent` gains `LoadableDeclaration(PathLink<'a, LoadableDeclarationPath<'a>>)`.

`VariableDeclarationListPath` gets a parent with two variants:

```rust
// from crates/isograph_parser/src/variables.rs, after
#[derive(Debug)]
pub enum VariableDeclarationListParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    LoadableDeclaration(LoadableDeclarationPath<'a>),
}

pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, VariableDeclarationListParent<'a>>;
```

`SelectableNameWrapperParent`, `TypeArgumentListParent` and `IsographFieldDirectiveListParent` lose their variant `LoadableDeclaration`. The field name of a loadable is now a `SelectionNameWrapper`, like any selected name.

The function that parses a `SelectionItem` is split, so that the top level can require a `.` before a field:

```rust
// from crates/isograph_parser/src/selections.rs, after
pub(crate) fn parse_selection_item(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<SelectionItem, WithSpan<AstError>> {
    match consume_keyword_or_set(cursor)? {
        Some(selection) => selection.wrap_ok(),
        None => parse_field(cursor, expected_name),
    }
}

/// `foo<Number>(1) { ... }`
pub(crate) fn parse_field(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<SelectionItem, WithSpan<AstError>>

/// `as V { ... }`, `match foo { ... }` or `{ ... }`. Consumes nothing when
/// the selection starts with the name of a field.
pub(crate) fn consume_keyword_or_set(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<SelectionItem>, WithSpan<AstError>>
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
fn parse_loadable(cursor: &mut ItemCursor<'_>) -> Result<LoadableDeclaration, WithSpan<AstError>> {
    let (parent_type, name) = parse_type_dot_name(cursor, DeclarationOrReference::Reference)?;
    let type_arguments = consume_type_argument_list(cursor);
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    LoadableDeclaration {
        parent_type,
        name: name.map(SelectableNameWrapper),
        type_arguments,
        directive_set,
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
const LOADABLE_SELECTION: Expectation = Expectation::OneOf(&[
    Expectation::Token(NonBracketTokenKind::Period),
    Expectation::SelectionSet,
]);

fn parse_loadable(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> Result<LoadableDeclaration, WithSpan<AstError>> {
    let type_parameters = consume_field_type_parameter_list(cursor);
    let variable_definitions = consume_variable_declaration_list(cursor);
    let parent_type = parse_type_annotation(cursor)?;
    let period = cursor.require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period);
    let selection = cursor.spanning(|cursor| match period {
        Ok(_) => parse_field(cursor, Expectation::Token(NonBracketTokenKind::Identifier)),
        Err(()) => consume_keyword_or_set(cursor)?
            .ok_or_else(|| cursor.expected(LOADABLE_SELECTION)),
    })?;
    cursor.consume_line_breaks();
    LoadableDeclaration {
        keyword,
        type_parameters,
        variable_definitions,
        parent_type,
        selection,
    }
    .wrap_ok()
}
```

`parse_iso_literal_item` passes `LoadableKeyword.with_span(keyword.location)`. `parse_type_dot_name` has one caller left, `parse_selectable_declaration`, and loses the parameter `name_role`.

The formatter keeps a loadable without braces on the line of the backticks and gives a loadable with braces its own lines, like a field:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in ParsedIsoLiteral
    pub(crate) fn outer_group(&self) -> Group {
        match self
            .item
            .as_ref()
            .map(|parsed| parsed.item.item.item.reference())
        {
            Ok(IsoLiteralItem::Loadable(LoadableDeclaration {
                selection:
                    WithSpan {
                        item:
                            SelectionItem::Field(Selection {
                                selection_set: None,
                                ..
                            }),
                        ..
                    },
                ..
            })) => Group::Compact,
            _ => Group::Block,
        }
    }
```

Today a keyword puts a space before a parenthesis, so the formatter would print `loadable (id: FooId)`:

```rust
// from crates/isograph_parser/src/layout.rs, before
        (Open(_), _) | (_, Close | Open(Group::Inline)) => Gap::Inline(""),
```

```rust
// from crates/isograph_parser/src/layout.rs, after
        (Open(_), _) | (_, Close | Open(Group::Inline)) | (Spaced, Open(Group::Compact)) => {
            Gap::Inline("")
        }
```

### Whose variables are in scope

`Scope` names the field whose declaration holds a selection, for error messages. An anonymous field has no name.

```rust
// from crates/isograph_compiler/src/check_value.rs, before
pub(crate) struct Scope<'a> {
    pub(crate) site: LiteralSite,
    pub(crate) field: SelectableKey,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}
```

```rust
// from crates/isograph_compiler/src/check_value.rs, after
pub(crate) struct Scope<'a> {
    pub(crate) site: LiteralSite,
    pub(crate) owner: SelectionOwner,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

/// The declaration that a selection is part of, as an error names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, strum::Display)]
pub enum SelectionOwner {
    #[strum(to_string = "{0}")]
    Field(SelectableKey),
    #[strum(to_string = "loadable")]
    Loadable,
}
```

These errors hold a `SelectionOwner` in place of the `SelectableKey`, and their texts stay: `UndeclaredVariableError`, `VariableTypeMismatch`, `DuplicateArgumentDefinition`, `UnparsedSelectionError`, `UnresolvedSelectionError` and `UncheckedArgumentsError`.

The body of `field_argument_definitions` becomes a function that both declarations use:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: SelectionOwner,
    type_parameters: &Slice<TypeParameterName>,
    definitions: Option<&VariableDeclarationList>,
    errors: &[WithSpan<ParseError>],
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    first_arguments(owner, definitions)
        .map(|definition| {
            let definition = definition?;
            ArgumentDefinition {
                name: definition.item.item.name.item.0,
                type_: parameter_type(db, client, type_parameters, definition, errors),
            }
            .wrap_ok()
        })
        .collect()
}
```

`argument_list`, which finds a list whose brackets did not match, takes the parsed literal and the list instead of a `SourceIsoLiteralItem` of a field.

### The type and its key

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// A selection on one record type, with declared parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnonymousField {
    pub type_parameters: Vec<TypeParameterName>,
    pub record: IsoType,
    /// The position of a parameter is the index of its plan variable.
    pub parameters: Vec<ArgumentDefinition>,
    pub selection: ReaderSelectionItem<VariableName>,
}

/// Two anonymous fields with one key have one plan. The parameters' names,
/// their types and every type argument are absent, because no plan holds them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AnonymousFieldKey {
    pub entity: Option<EntityName>,
    pub selection: MemoRef<ReaderSelectionItem<PlanVariable, ()>>,
}

impl AnonymousField {
    pub fn key<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
    ) -> AnonymousFieldKey {
        let variables = self
            .parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| {
                (
                    parameter.name,
                    ArgumentValue::Variable(PlanVariable(index)),
                )
            })
            .collect::<Vec<_>>();
        let received = variables
            .iter()
            .map(|(name, value)| (name.dereference(), value))
            .collect::<BTreeMap<_, _>>();
        let selection = compose_item(received.reference(), self.selection.reference());
        AnonymousFieldKey {
            entity: self.record.entity_name(),
            selection: pico::intern_ref(db, selection.reference()),
        }
    }
}

/// The anonymous field that a top-level literal declares. `Err` when its
/// record type, its parameters or its selection has an error.
#[memo]
pub fn anonymous_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<AnonymousField> {
    let owner = SelectionOwner::Loadable;
    let unparsed = || Diagnostic::new(UnparsedSelectionError(owner).to_string(), None);
    let site = loadable_literals(db, client)
        .get(text.reference())
        .ok_or_else(unparsed)?
        .dereference();
    let parsed = parse_iso_literal(text.lookup());
    let declaration = parsed.loadable().ok_or_else(unparsed)?;
    let errors = parsed.errors.as_slice();
    let names = parameters(declaration.type_parameters.as_ref())
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>();
    let type_parameters = names.as_slice();
    let annotation = declaration.parent_type.reference();
    let record = record_type(db, client, type_parameters, annotation).map_err(|error| Diagnostic::new(error.to_string(), None))?;
    let list = argument_list(parsed.reference(), declaration.variable_definitions.as_ref())?;
    let definitions =
        argument_definitions(db, client, owner, type_parameters, list, errors)?;
    let scope = Scope {
        site,
        owner,
        type_parameters,
        variables: definitions.as_slice().wrap_some(),
        parse_errors: errors,
    };
    let parent = ParentType {
        type_: record.reference(),
        type_source: None,
    }
    .with_span(annotation.location);
    let selection = reader_item(db, client, scope, parent, declaration.selection.as_ref())?;
    AnonymousField {
        type_parameters: names.into_iter().collect(),
        record,
        parameters: definitions,
        selection,
    }
    .wrap_ok()
}
```

The text is the key of `anonymous_field`, because the meaning of a literal depends only on its text and on the declarations that it names. The memo parses the text itself, and an edit elsewhere in the file does not change its result. `ParsedIsoLiteral::loadable` returns the `LoadableDeclaration` of a literal that has one.

`LoadableKey`, `loadable_resolution` and `loadable_keys` are deleted.

### The plan

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
#[memo]
pub fn loadable_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Result<ExecutionPlan, PlanError>

#[memo]
pub fn loadable_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentValue<PlanVariable>>>
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The last value of the plan is the value of the anonymous field.
#[memo]
pub fn anonymous_field_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: AnonymousFieldKey,
) -> Result<ExecutionPlan, PlanError> {
    let selection = key.selection.lookup(db);
    let mut step_order = StepOrder::default();
    insert_item(
        db,
        client,
        &mut step_order,
        &mut Vec::new(),
        &mut Vec::new(),
        selection,
    )?;
    let (mut plan, mut positions) = steps(db, step_order);
    if let ReaderSelectionItem::SelectionSet(set) = selection {
        let data = positions.plan_selection_set(set, &mut plan.0);
        plan.0.push(PlanStep::SelectionSet(data));
    }
    plan.wrap_ok()
}
```

`PlanStep::SelectionSet` and the second parameter of `plan_selection_set` come from [aliased-selection-set.md](aliased-selection-set.md). `loadable_arguments` is gone because the literal writes the arguments.

`walk_plans` starts from the anonymous fields:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
struct WalkedPlans {
    keys: IndexSet<RecordPlanKey>,
    errors: IndexSet<PlanError>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
struct WalkedPlans {
    anonymous_fields: IndexSet<AnonymousFieldKey>,
    record_plans: IndexSet<RecordPlanKey>,
    errors: IndexSet<PlanError>,
}

/// The key of each anonymous field, each once.
#[memo]
pub fn anonymous_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<Vec<AnonymousFieldKey>, PlanError>
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before, in walk_plans
    loadable_keys(db, client)
        .keys
        .iter()
        .map(|loadable| loadable_execution_plan(db, client, loadable.field))
        .for_each(|plan| match plan {
            Ok(plan) => walked.keys.extend(plan.nested_keys().cloned()),
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        });
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in walk_plans
    walked.anonymous_fields.extend(
        loadable_literals(db, client)
            .keys()
            .filter_map(|text| anonymous_field(db, client, text.dereference()).as_ref().ok())
            .map(|field| field.key(db)),
    );
    walked.anonymous_fields.iter().for_each(|key| {
        match anonymous_field_plan(db, client, key.clone()) {
            Ok(plan) => walked.record_plans.extend(plan.nested_keys().cloned()),
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        }
    });
```

`anonymous_field_keys` returns the first error of the walk or the keys, as `record_plan_keys` does. The errors of a literal that has no `AnonymousField` come from the checks.

A plan error always points into the declaration of a field, so the addresses in `plan_error.rs` do not change. A field that needs its own value is found while the planner is inside that field's selection set, and the check of growing arguments walks the declarations of fields. No field can select an anonymous field, so it is part of no cycle.

### Checks

```rust
// from crates/isograph_compiler/src/validation.rs, before
        IsoLiteralItem::Loadable(declaration) => {
            let mut errors = Vec::new();
            loadable_resolution(db, client, declaration, parse_errors, &mut |error| {
                errors.push(error);
            });
            errors
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
                .map(move |error| site.diagnostic(error))
                .boxed()
        }
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
        IsoLiteralItem::Loadable(declaration) => {
            loadable_declaration_errors(db, client, site, declaration, parsed)
                .into_iter()
                .boxed()
        }
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
fn loadable_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &LoadableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> Vec<FileDiagnostic<ValidationError>> {
    let owner = SelectionOwner::Loadable;
    let parse_errors = parsed.errors.as_slice();
    let variables = declaration.variable_definitions.as_ref();
    let mut problems = Vec::new();
    let mut names = IndexSet::new();
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut names, parameter, &mut |error| {
            problems.push(site.diagnostic(error));
        });
    });
    let type_parameters = names.as_slice();
    let annotation = declaration.parent_type.reference();
    let record = resolve_field_type(
        db,
        client,
        type_parameters,
        annotation,
        parse_errors,
        &mut |error| problems.push(site.diagnostic(error)),
    );
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let type_ = variable.item.type_.reference();
            let _ = resolve_field_type(
                db,
                client,
                type_parameters,
                type_,
                parse_errors,
                &mut |error| problems.push(site.diagnostic(error)),
            );
        });
    problems.extend(
        duplicate_argument_definition_errors(owner, variables)
            .map(|(error, _)| error)
            .chain(literal_argument_name_errors(variables))
            .chain(unused_parameter_errors(parsed, declaration))
            .map(|error| site.diagnostic(error)),
    );
    selection_syntax_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
    let Ok(record) = record else {
        return problems;
    };
    let definitions = argument_list(parsed, variables).and_then(|list| {
        argument_definitions(db, client, owner, type_parameters, list, parse_errors)
    });
    let scope = Scope {
        site,
        owner,
        type_parameters,
        variables: definitions.as_deref().ok(),
        parse_errors,
    };
    let parent = ParentType {
        type_: record.reference(),
        type_source: None,
    }
    .with_span(annotation.location);
    validate_item(
        db,
        client,
        scope,
        parent,
        declaration.selection.item.reference(),
        parsed.extra(),
        &mut |error| problems.push(error),
    );
    problems
}

/// No error when a part of the literal did not parse, because that part can
/// hold the use.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    declaration: &LoadableDeclaration,
) -> Vec<WithSpan<ValidationError>> {
    if !parsed.errors.is_empty() {
        return Vec::new();
    }
    let mut variables = BTreeSet::new();
    let mut type_parameters = BTreeSet::new();
    parsed.for_each_path(|path| match path.item {
        Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_)) =>
        {
            variables.insert(name.inner.0);
        }
        Node::EntityNameWrapper(name) => {
            type_parameters
                .extend(type_parameter_for_path(name.reference()).map(|found| found.item.0));
        }
        _ => {}
    });
    let unused_types = parameters(declaration.type_parameters.as_ref())
        .filter(|parameter| !type_parameters.contains(parameter.item.0.reference()))
        .map(|parameter| {
            ValidationError::UnusedLoadableTypeParameter(parameter.item.0)
                .with_span(parameter.location)
        });
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .map(|variable| variable.item.name)
        .filter(|name| !variables.contains(name.item.0.reference()))
        .map(|name| ValidationError::UnusedParameter(name.item.0).with_span(name.location))
        .chain(unused_types)
        .collect()
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("The parameter `{0}` of `loadable` is not used.")]
    UnusedParameter(VariableName),
    #[error("The type parameter `{0}` of `loadable` is not used.")]
    UnusedLoadableTypeParameter(TypeParameterName),
```

`ParsedIsoLiteral::extra` returns the items that did not parse after the declaration, which the slot of the literal holds. `selection_syntax_errors` visits the whole literal, so the errors for a name that appears twice, a missing alias and a directive on a selection cover a loadable without new code.

### Generated files

`LoadableArtifact`, `loadable_artifact_path`, `execution_plan_artifact` and `execution_plan_module` are deleted. The plan of an anonymous field gets a file like the one of a record plan:

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// The file of the plan of one anonymous field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AnonymousFieldFile {
    pub entity: Option<EntityName>,
    pub hash: u64,
}

pub(crate) fn anonymous_field_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &AnonymousFieldKey,
) -> AnonymousFieldFile {
    let mut text = record_directory(key.entity).to_owned();
    text.push('\n');
    push_item_text(&mut text, key.selection.lookup(db));
    AnonymousFieldFile {
        entity: key.entity,
        hash: hash_of_text(text.as_str()),
    }
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn anonymous_field_module_path(file: AnonymousFieldFile) -> String {
    format!(
        "{}/anonymous_fields/{:016x}",
        record_directory(file.entity),
        file.hash
    )
}

pub(crate) fn anonymous_field_alias(file: AnonymousFieldFile) -> String {
    format!(
        "{}__anonymous_field__{:016x}",
        record_directory(file.entity),
        file.hash
    )
}
```

A record plan and an anonymous field on the same set have the same text, and their files have different exports. The two folders keep them apart.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
#[memo]
pub(crate) fn anonymous_field_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: AnonymousFieldKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let plan = anonymous_field_plan(db, client, key.clone()).clone_err()?;
    let file = anonymous_field_file(db, key.reference());
    let path = ArtifactPath::try_from(format!("{}.ts", anonymous_field_module_path(file)))?;
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::Generated(EXECUTION_PLAN))?;
    let type_ = imports.runtime_type(RuntimeTypeName::ExecutionPlan)?;
    let value = plan_expression(db, plan, &mut imports)?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items: lazy_default_export(name, type_, value),
    })
}
```

The function file takes its types from the anonymous field. `item_type`, `iso_type`, `type_arguments` and `typescript_parameters` receive a `TypeOwner` in place of a `SelectableKey`, and `TypeOwner` gains the variant `Loadable`. The owner names the type parameters that are in scope in the file.

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// The parts of the type of a loadable's function.
pub(crate) struct LoadableSignature {
    pub type_params: Vec<TypeParam>,
    pub record: TypeScriptType,
    /// One member for each parameter, in order.
    pub parameters: Vec<TupleMember>,
    /// `ItemCleanupPair<the value of the selection>`
    pub returns: TypeScriptType,
}

pub(crate) fn loadable_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: &AnonymousField,
    imports: &mut ModuleImports,
) -> DiagnosticResult<LoadableSignature> {
    let owner = TypeOwner::Loadable;
    let type_params = field
        .type_parameters
        .iter()
        .map(|name| {
            imports
                .identifier(LocalName::TypeParameter((owner, name.dereference())))
                .map(TypeParam::unconstrained)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let record = imports.iso_type(owner, field.record.reference())?;
    let parameters = field
        .parameters
        .iter()
        .map(|parameter| {
            TupleMember {
                label: Identifier::escape_reserved(parameter.name.lookup())?,
                type_: imports.iso_type(owner, parameter.type_.clone_err()?)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let value = item_type(db, client, owner, field.selection.reference(), imports)?;
    LoadableSignature {
        type_params,
        record,
        parameters,
        returns: imports.item_cleanup_pair(value)?,
    }
    .wrap_ok()
}
```

`loadable_module(db, client, text)` reads `anonymous_field(db, client, text)`, calls `loadable_signature`, and prints the arrow function of "The generated files". `ArrowFunction` gains `type_params: Vec<TypeParam>`, as `FunctionType` has. The overload needs nothing for a generic function, because `typeof loadable__<hash>` is the generic type. The rest parameter has the type `TypeScriptType::Tuple(parameters)`. When the literal declares no parameter, the function has no rest parameter and passes `[]`, as today. `typescript_parameters` builds its members with the same code as `loadable_signature`.

`generate_artifacts` makes one `loadable_artifact` for each key of `loadable_literals`, one `anonymous_field_artifact` for each of `anonymous_field_keys`, and one `record_plan_artifact` for each of `record_plan_keys`. `ImportedName::ExecutionPlan(LoadableFile)` becomes `ImportedName::AnonymousField(AnonymousFieldFile)`.

### Editor

The functions that walk from a node up to its declaration return a `&SelectableDeclaration` today. They return this instead:

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
/// The declaration that a node of a selection is part of.
#[derive(Clone, Copy)]
pub enum SelectingDeclaration<'a> {
    Selectable(&'a SelectableDeclaration),
    Loadable(&'a LoadableDeclaration),
}

impl<'a> SelectingDeclaration<'a> {
    fn variable_definitions(self) -> Option<&'a WithSpan<VariableDeclarationList>> {
        match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable.variable_definitions.as_ref(),
        }
    }

    /// The list after the name of a field, or the list after `loadable`.
    fn type_parameters(self) -> Option<&'a Result<WithSpan<Box<TypeParameterList>>, ()>> {
        match self {
            Self::Selectable(field) => field.type_parameters.as_ref(),
            Self::Loadable(loadable) => loadable.type_parameters.as_ref(),
        }
    }
}
```

- `enclosing_field`, `field_of_body`, `field_of_value`, `field_of_arguments` and `field_variable` in `type_parameter_for_path.rs`, `selection_context` and `selection_body_context` in `selectable_for_path.rs`, and `checked_selection_parent` and `checked_body_parent` in `rename.rs` use it. A field also has the list after `field`, which `parent_type_parameter` reads.
- The arm `SelectionItemParent::LoadableDeclaration` in these functions uses `SelectionParent::of_loadable`, which exists today. It passes the type parameters of the literal in place of an empty list. `type_parameter_for_path` looks up a type in the header of a loadable in the same list.
- `resolve_path` in `selection_walk.rs` stores the record type of a loadable's selection at `Node::LoadableDeclaration`, as it does at `Node::SelectableDeclaration`.
- Completion offers the fields of the record after `Root.` and inside the braces. After the closing `}` of the outer set it offers nothing, as in a field.
- `loadable_hover` in `selectable_for_path.rs` and the special case for loadables in `rename.rs` are deleted. The field name of a loadable is a selection, so hover, go-to-definition, references and rename reach it through the code for selections.
- Rename of a parameter or of a type parameter changes its uses in the literal. Rename of a field changes the text of each loadable that selects it.

### mental-model.md

In the list of building blocks, `Loadable` becomes `AnonymousField`. The section "Loadable" is replaced by this one:

~~~text
## Anonymous field

An anonymous field is a record type, declared parameters and a selection on that type. It can declare type parameters. It has no name and no function. Its value is the value of its selection.

```rust
struct AnonymousField {
    type_parameters: Vec<TypeParameterName>,
    record: IsoType,
    parameters: Vec<ArgumentDefinition>,
    selection: Selection,
}
```

A `loadable` literal declares an anonymous field and gives the application a function. The function takes a record and one argument for each parameter, constructs the selection on that record, and returns the value and a cleanup.

```text
loadable Root.HomePage
loadable(size: Size) User.Avatar(size)
loadable Page<Number>.sum
loadable<T, U>(key: U) Array<T>.get<U>(key)
loadable(id: UserId) Root { user(id) { name } settings }
```

The value of `loadable(size: Size) User.Avatar(size)` is the value of `Avatar`. The value of the last one is an object with `user` and `settings`. The parameters follow the rules for the parameters of a selectable declaration, and every argument is written. An anonymous field has one list of type parameters. The caller of the function supplies them, whether they stand in the record type, in a parameter type or in a type argument of the selection.

The record type does not have to be `Root`. `Root` is an ordinary named entity. Any type can be the record type.

An anonymous field is not a selectable, because no selection can name it. It has no `to` clause and creates no entity. An anonymous entity is something else: it is the target of a named selectable whose declaration has no `to` clause.
~~~

In the two examples, "Loadable: record type `Root`, selectable `HomePage`." becomes "Anonymous field: record type `Root`, no parameters, selection `HomePage`." and the line for `Query` changes in the same way. The sentences about steps and requests under a loadable stay.

In `AGENTS.md`, the coding standard about interned-key wrappers says that a loadable name is a `SelectableNameWrapper`. That sentence keeps only the selectable name.

### The demo

The four literals in the presidents demo declare their parameters. The form without them is an error, so they change in the same PR.

```ts
// from demos/presidents/src/application/App.tsx, before
    case 'Gallery':
      return iso(`loadable Root.GalleryPage`)(null, route.number);
    case 'Lineage':
      return iso(`loadable Root.LineagePage`)(null, route.number);
    case 'MountRushmore':
      return iso(`loadable Root.MountRushmorePage`)(null);
    case 'Favorites':
      return iso(`loadable Root.FavoritesPage`)(null, favoriteIds());
```

```ts
// from demos/presidents/src/application/App.tsx, after
    case 'Gallery':
      return iso(
        `loadable(termNumber: TermNumber) Root.GalleryPage(termNumber)`,
      )(null, route.number);
    case 'Lineage':
      return iso(
        `loadable(termNumber: TermNumber) Root.LineagePage(termNumber)`,
      )(null, route.number);
    case 'MountRushmore':
      return iso(`loadable Root.MountRushmorePage`)(null);
    case 'Favorites':
      return iso(`loadable(ids: Array<PresidentId>) Root.FavoritesPage(ids)`)(
        null,
        favoriteIds(),
      );
```

The page fields still log their construction and return their components, so the page works as before.

## Change 4: hover on the keyword

Hover on `loadable` shows the header of the literal, the type of the function and the generated file:

~~~text
```iso
loadable(termNumber: TermNumber) Root
```

```ts
(record: Root, termNumber: TermNumber) => ItemCleanupPair<Root__GalleryPage__output_type>
```

Each call constructs the selection. The caller runs the cleanup.

Generated file: [__isograph/loadables/41fb2e1d69cba5d5.ts](file:///Users/me/presidents/src/__isograph/loadables/41fb2e1d69cba5d5.ts)
The compiler writes it when the project has no errors.
~~~

The last sentence also covers the time before the file exists. The server answers from its database and does not read the disk.

If `anonymous_field` returns an error, hover shows the header and "This literal has an error, so it has no generated file." If `variable_definitions` did not parse, the header has no parameters. In a Markdown document hover shows only the header, because no file is generated for a document.

The link is a `file:` URI in Markdown. Whether an editor opens it from a hover is up to the editor. I have not tested this in VS Code or Zed. The path is readable text in either case.

The type and the path belong to the host language, so `HostLanguage` gains a method. `HostLanguage` has one production implementation, in `isograph_extract_typescript`, which calls `typescript_artifacts`.

```rust
// from crates/isograph_compiler/src/host_language.rs, after
pub struct LoadableDescription {
    /// The type of the function in the syntax of the host language.
    pub function_type: String,
    pub path: ArtifactPath,
}
```

```rust
// from crates/isograph_compiler/src/host_language.rs, after, in trait HostLanguage
    /// The name of the host language in a Markdown code block.
    const MARKDOWN_LANGUAGE: &'static str;

    fn describe_loadable<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        text: LoadableText,
    ) -> DiagnosticResult<LoadableDescription>;
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
pub fn describe_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<LoadableDescription> {
    let field = anonymous_field(db, client, text).clone_err()?;
    let mut imports = ModuleImports::default();
    let LoadableSignature {
        type_params,
        record,
        parameters,
        returns,
    } = loadable_signature(db, client, field, &mut imports)?;
    let record = TypedName {
        name: imports.identifier(LocalName::Generated(RECORD))?,
        type_: record,
    };
    let parameters = parameters.into_iter().map(|parameter| TypedName {
        name: parameter.label,
        type_: parameter.type_,
    });
    let function = TypeScriptType::Function(
        FunctionType {
            type_params,
            params: std::iter::once(record).chain(parameters).collect(),
            return_type: returns,
        }
        .boxed(),
    );
    LoadableDescription {
        function_type: swc::type_text(function.reference())?,
        path: ArtifactPath::try_from(format!("{}.ts", loadable_module_path(loadable_file(text))))?,
    }
    .wrap_ok()
}
```

`swc::type_text(type_: &TypeScriptType) -> DiagnosticResult<String>` prints one type with the emitter that `swc::print` uses for a module.

The adapter in `isograph_cli` knows the folder of the project, so it builds the link. `hover_for_position` gains a parameter for it, which `hover_markdown` calls at `IsographResolutionNode::LoadableKeyword`:

```rust
// from crates/isograph_lsp/src/hover.rs, after
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<lsp_types::Hover>
```

```rust
// from crates/isograph_cli/src/adapter.rs, after
/// `None` when the config has no artifact folder.
fn artifact_uri<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: ArtifactPath,
) -> Option<lsp_types::Uri> {
    let folder = db.get_singleton::<CompilerConfig>()?.artifact_folder?;
    let directory = db.get_singleton::<CurrentWorkingDirectory>()?;
    let absolute = Path::new(directory.lookup())
        .join(folder.lookup())
        .join(path.lookup());
    url::Url::from_file_path(absolute)
        .ok()?
        .as_str()
        .parse::<lsp_types::Uri>()
        .ok()
}
```

`IsographState::artifact_folder` in `state.rs` joins the same two paths. Both call one function. Without an artifact folder, hover shows the path as text.

## Change 5: the favorites page is a selection set

`Root.FavoritesPage` exists only so that `loadable` can name it. No other selection uses it. The page becomes a function over an anonymous field.

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, before
export const FavoritesPage = iso(`
  field Root.FavoritesPage(ids: Array<PresidentId>)
  "Each favorite appears once, under the number of their first term."
  {
    terms(ids) {
      number
      Card
    }
  }
`)(({ data, parameters: [ids] }) => {
  log('constructing', `Root.FavoritesPage([${ids.join(', ')}])`);
  return function FavoritesPageComponent({ onSelect }: SelectProps) {
```

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, after
const loadFavorites = iso(`
  loadable(ids: Array<PresidentId>) Root {
    terms(ids) {
      number
      Card
    }
  }
`);

/** Each favorite appears once, under the number of their first term. */
export function loadFavoritesPage(
  ids: ReadonlyArray<PresidentId>,
): ItemCleanupPair<Component<SelectProps>> {
  log('constructing', `the favorites page with [${ids.join(', ')}]`);
  const [data, cleanup] = loadFavorites(null, ids);
  function FavoritesPageComponent({ onSelect }: SelectProps) {
```

The JSX stays. The function ends with `return [FavoritesPageComponent, cleanup];` in place of the callback's end, and `App.tsx` calls `loadFavoritesPage(favoriteIds())`. `ItemCleanupPair` comes from `@isograph/disposable-types`, `Component` from `../component` and `PresidentId` from `../../__isograph/types`.

The user sees the same page. In the Log tab the line for the page names the page instead of the field.

## Tests

Parser, in `parse_iso_literal.rs`:

- Each form of "The record type stands in one place" parses, with the expected tokens and spans. The type and the parameters resolve to their nodes.
- `loadable Root`, `loadable Root foo` and `loadable Root.` report what they expect.
- `loadable Root {}` parses, and a line break before the `{` is an error.
- A loadable with braces formats to its own lines, and one without stays inline.

Compiler, in `anonymous_field.rs`, `validation.rs` and `execution_plan.rs`:

- Each error of "What the user writes and gets" has the given text and place.
- The plan of an anonymous field on one field is the plan that `loadable Type.field` had before. I ran this comparison in a copy of i2, with a record plan in place of the anonymous field, and the steps are equal.
- The plan of a set ends in a `PlanStep::SelectionSet`. The plan of an empty set is that step alone.
- Two texts that differ in whitespace and in the names of the parameters and type parameters have one key.
- A change of a field's description runs no `anonymous_field` again whose literal does not select the field.

Generated files, in `generate_artifacts.rs`:

- The function file and the overload of a field with arguments, of a field on `Array<Option<Number>>` with a type argument, of `loadable<T, U>(key: U) Array<T>.get<U>(key)`, of `loadable<T> T.describe`, of `match`, of `as` and of a set.
- Two literals with equal text give one function file and one overload.
- A text with CRLF has the hash of the text with LF.

Plugins:

- Three texts have the same hash in the Babel plugin, the SWC plugin and the compiler: a text on one line, a text with CRLF and `loadable<T>(`, and a text with `` \` `` and `\u0041`. Each suite asserts the same three literal digests.
- The SWC test runs on source text, so it also shows whether `raw` keeps CRLF.
- A module with one text twice gets one import, and a script gets a `require` call.

Runtime, in `executionPlan.test.ts`:

- `executeLoadable` returns the object of a plan that ends in `returnData`, and its cleanup disposes the fields in reverse order.

Language server, in a new fixture `crates/isograph_cli/tests/fixtures/lsp/anonymous-field`:

- Hover on the keyword of a valid literal, of a literal with an error and in a Markdown document.
- Hover, go-to-definition, references and rename on a parameter and on a field in the braces, and completion after `Root.` and in the braces.

## What stays special

- A field at the top level needs a `.` after the type. Without the `.`, `loadable Root foo` would read as two names, and `Root.foo` is how every other literal and message writes the pair.
- The top level names the record type and passes the record. In a selection the current record gives both.
- A set at the top level has no alias, and inside a selection set it needs one. An alias names a property of the enclosing object, and the top level has no such object.
- A loadable reports an unused parameter and a `field` does not, because only a `field` has a function that receives it.
- A loadable has one list of type parameters and a `field` has two, because the record and the arguments of a loadable come from one caller.
- A set ends its plan in a `returnData` step. Every other selection already is the last step of its plan.
- `loadables/<hash>.ts` exists only for the top level, because only a literal needs a path that a plugin can compute.

## Open questions

1. Does the path of the function file contain the entity?
   - (a) `loadables/<hash>.ts`. The plugins find the keyword and hash the text.
   - (b) `<Entity>/loadables/<hash>.ts`. The file is next to the other files of the entity, and both plugins must skip the parameters, with nested brackets, to find the type.
   - Recommendation: (a). The hash already identifies the text, and hover gives the path.
2. Is the hash of the exact text?
   - (a) Yes. An edit of whitespace gives a new file.
   - (b) Of the text without insignificant whitespace. This needs three tokenizers that agree on every input.
   - Recommendation: (a). A disagreement in (b) breaks an import, and the plan file is shared in both cases.
3. Is a parameter that the selection does not use an error?
   - (a) Yes.
   - (b) No.
   - Recommendation: (a). The caller would pass a value that nothing can read.
4. Does hover come through a new method of `HostLanguage`?
   - (a) Yes, `describe_loadable`, with the type and the path.
   - (b) Hover shows the iso header and no type or path, and no trait changes.
   - Recommendation: (a). The name of the file is a hash, so hover is the only place that connects the literal to it.

[aliased-selection-set.md](aliased-selection-set.md) says that a set without an alias parses and that a check reports it. This doc relies on that: `consume_keyword_or_set` is one function for both positions. If a set without an alias failed to parse, `parse_selection` would need its own test for `{` before it calls that function, and nothing at the top level would change.

## Steps

Each step is one PR. [aliased-selection-set.md](aliased-selection-set.md) lands first. Its first PR brings `AliasedSelection`, and a later one brings `returnData`.

1. Change 1: `match` is a kind of `SelectionItem`, and `ReaderSelectionItem` replaces `ReaderBody`. It is a behavior-preserving refactor and depends on `AliasedSelection`. The parser half and the compiler half can be two PRs in that order.
2. Change 2: the function file of a top-level `loadable` is named by a hash of the literal's text, both plugins import that path, and `iso.ts` compares the exact text. It changes the paths of generated files. The application behaves as before. It depends on nothing.
3. Change 3: a top-level `loadable` is an anonymous field, with type parameters, declared parameters and any selection. It changes behavior and depends on steps 1 and 2 and on `returnData`. The user can write `loadable(id: UserId) Root { ... }`, and the four literals of the demo declare their parameters.
4. Change 4: hover on `loadable` shows the parameters, the type of the function and the generated file. It adds behavior and depends on step 3.
5. Change 5: the favorites page of the demo loads a selection set. It depends on step 3. The user sees the same page.

[loadable.md](loadable.md) follows, with `loadable` in a selection.
