# Anonymous fields

An anonymous field is a selection with declared parameters. It can have type parameters. It has no name and no function, and its value is the value of its selection. A top-level `loadable` literal declares one on `Root` and gives the application the function that runs it.

```tsx
// from demos/presidents/src/application/App.tsx
iso(`loadable(termNumber: TermNumber) GalleryPage(termNumber)`)(route.number);
```

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx
const loadFavorites = iso(`
  loadable(ids: Array<PresidentId>) {
    terms(ids) {
      number
      Card
    }
  }
`);
```

The first call returns the value of `GalleryPage` and its cleanup. `loadFavorites(ids)` returns the object `{ terms }` and its cleanup.

[mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) defines record, selectable, selection and selection set. [implicit-root.md](implicit-root.md) makes `Root` a built-in entity with one value, and this doc builds on it. Upstream paths are in `isograph` at `262ee53df`.

## Two positions, one construct

`loadable` stands in two positions, at the top level of a literal and in a selection. The text is the same in both, one parser function reads it, and one node of the syntax tree holds it.

```text
// a top-level literal
loadable(ids: Array<PresidentId>) { terms(ids) { number } }

// in a selection
field Root.Sidebar {
  favorites: loadable(ids: Array<PresidentId>) { terms(ids) { number } }
}
```

```ts
// the type of the function that the literal gives, and the type of data.favorites
(ids: ReadonlyArray<PresidentId>) => ItemCleanupPair<{ terms }>
```

Both declare an anonymous field and give a function. A call of the function runs the plan of the anonymous field and returns the value in a pair with its cleanup. Both use the same type, the same plan key, the same plan file, the same checks and the same runtime function, `executeLoadable`.

Two differences remain, and both follow from the position:

- The alias. In a selection set the value is a property of an object, so it needs a name. At the top level no object holds the value.
- Who supplies the record. In a selection it is the record that the selection reads. At the top level it is the value of `Root`, which the generated function passes.

This doc covers the top level. [loadable.md](loadable.md) covers `loadable` in a selection.

## The grammar and the value rule

```text
item      := [alias ':'] selection
selection := field [type arguments] [arguments] [set]
           | 'as' Variant selection
           | set
           | 'match' [selection] '{' arms '}'
           | loadable
loadable  := 'loadable' [type parameters] [parameters] selection
set       := '{' items '}'
arm       := pattern '=>' selection

literal   := loadable | a declaration
```

One rule gives the value of each selection:

- The value of a field is what the field gives its reader. With a set, the field applies its own structure to the object of the set.
- The value of a set is an object with one property for each item.
- The value of `as V S` is the value of `S` on the payload, or null.
- The value of `match S { arms }` is a tagged union with the value of the arm.
- The value of `loadable<T>(p) S` is `<T>(p) => ItemCleanupPair<the value of S>`.

A selection has a default name if it starts with a field or a variant: a field gives its own name, `as Some` gives `Some`, and `match foo` and `loadable foo` give `foo`. A set and `match { ... }` have none, so they need an alias inside a selection set.

This doc implements the grammar at the top level for every selection that i2 parses in a selection set. [loadable.md](loadable.md) adds `loadable` in a selection, `match` on any operand, and any selection after `=>` and after `as Variant`. Until then, `as Variant` takes a set and `match` without an operand parses only after `=>`, as today.

### Type parameters

A `loadable` declares type parameters directly after the keyword. These examples use `field Root.at<T>(record: T) to T`, which [implicit-root.md](implicit-root.md#records-of-other-types) shows, and a field `Root.find<T, U>(items: Array<T>, key: U)`:

```text
loadable<T, U>(items: Array<T>, key: U) find<T, U>(items, key)
loadable<T>(record: T) at<T>(record) { describe }
loadable<T> empty<T>
```

```ts
// the types of the three functions
<T, U>(items: ReadonlyArray<T>, key: U) => ItemCleanupPair<...>
<T>(record: T) => ItemCleanupPair<...>
<T>() => ItemCleanupPair<...>
```

A declared field has two lists. The list after `field` belongs to the parent type, and its types come from the record that a selection reads. The list after the name belongs to the field, and its types come from the selection. A `loadable` has one list, because it writes no parent type, and the caller of the function supplies every type.

TypeScript infers `T` and `U` from the arguments of the call. The `T` of `empty<T>` stands in no parameter, so the caller writes it: `iso(...)<User>()`. Without it, TypeScript uses `unknown`. The declared field `empty` has the same property.

A plan holds no type arguments, so one plan file and one function file serve every `T`.

## What an anonymous field is

An anonymous field shares these properties with a field that a literal declares:

- It has type parameters and declared parameters, with the same type rules and the same errors.
- Its selection reads one record, and its parameters are in scope at any depth.
- A plan constructs it, and running the plan gives a value and a cleanup.

It differs in these ways:

- It has no function. The value is the value of the selection itself, so `loadable(n: TermNumber) foo(n)` gives the value of `foo`.
- It is not a selectable. A selectable is a named pointer that a selection can use, and nothing can select an anonymous field by name.
- It writes no parent type. The position gives the record.
- It has no `to` clause, no directives and no description. The type of its value is the type of its selection.
- It creates no entity. A `field` without `to` creates an anonymous entity, which is the target of that one named selectable. An anonymous field points to nothing new.

## What the user writes and gets

- `loadable MountRushmorePage` gives `() => ItemCleanupPair<the value of the field>`.
- `loadable { a b }` gives `() => ItemCleanupPair<{ a, b }>`. Equal selections share one construction, as in any set. `loadable {}` gives `{}`.
- Every argument is written. `loadable GalleryPage` does not take the parameters of `GalleryPage`.
- Each call constructs again. The caller runs the cleanup exactly once, and it disposes everything that the call constructed, in reverse order.
- The selection starts on the line of the text before it, as the braces of a field do.

The compiler reports these errors:

- `loadable GalleryPage` without the argument: "Missing argument `termNumber` for `Root.GalleryPage`." This is the message for any selection.
- `loadable missing`: "Field `Root.missing` is not defined."
- `loadable GalleryPage(n)`: "Undeclared variable `n` in `loadable`."
- `loadable(n: Number, n: Number) foo(n)`: "`loadable` declares `n` more than once."
- `loadable(n: Number) MountRushmorePage`: "The parameter `n` of `loadable` is not used." It is an error because the caller would pass a value that nothing can read. A `field` passes its parameters to its function and keeps accepting unused ones.
- `loadable<T> foo`: "The type parameter `T` of `loadable` is not used."
- `loadable<T, T>` and `loadable<User>`, where `User` is a type, have the messages that a field has today.
- `loadable`: "Expected a selection, found nothing more."
- `loadable Root.foo`: "Expected the end of the declaration, found '.'." at the period, and "Field `Root.Root` is not defined." at `Root`.
- `pages: loadable foo`: the literal starts with `pages`, so this is today's error for a literal that does not start with a keyword. The top level needs no error of its own for an alias.
- An error inside the selection is reported at its place in the literal, as inside a `field`.

`Root` has no variants, so `loadable as Some { name }` has the error that `as` has on every type that is not an enum. The literal selects a field first: `loadable term { as Some { name } }`.

## The generated files

An anonymous field has two files.

- `Root/anonymous_fields/<hash>.ts` holds the plan. The hash is of the resolved selection, so two literals that mean the same share it. [loadable.md](loadable.md) uses the same kind of file for `loadable` in a selection.
- `loadables/<hash>.ts` holds the function of one top-level literal. The hash is of the text of the literal, because the Babel and SWC plugins compute the import path from that text and know nothing else. A `loadable` in a selection has no such file, because the step of the enclosing plan makes its function.

```ts
// generated by crates/typescript_artifacts/src/loadable.rs
// __isograph/loadables/eba049909dfb55be.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../Root/fields/GalleryPage/output_type';
import Root__anonymous_field__7481b72a84e762a2 from '../Root/anonymous_fields/7481b72a84e762a2';
import type { TermNumber } from '../types';

export default (...parameters: readonly [termNumber: TermNumber]) =>
  executeLoadable(
    Root__anonymous_field__7481b72a84e762a2(),
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
```

The hashes of plans in this doc are examples. The hashes of literals are computed from the texts.

The plan of `loadable(ids: Array<PresidentId>) { terms(ids) { ... } }` ends in the step that builds the object:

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

The last value of a plan is always the value of the anonymous field, so `executeLoadable` and the executor do not change:

- A field is the last step of its own plan, because the fields that it reads come first. One reader selects it, so its step appends one value.
- `match foo { ... }` is a step of `foo` whose reader picks the arm.
- A set ends in the `returnData` step of [aliased-selection-set.md](../../past/language/aliased-selection-set.md).

I ran the plan of a set through the executor on i2. It returns the object, returns `{}` for an empty set, and disposes the fields in reverse order.

### The file name

The path of the function file is `loadables/<hash>.ts`, and it contains no entity. The folder `loadables` stands next to the folders of the entities. An entity name starts with an uppercase letter, so no entity can have that folder. Hover on the keyword gives the path.

The text is everything between the backticks as the source file has it, with each CRLF and each CR replaced by LF. The hash is the first 8 bytes of its SHA-256 as 16 hexadecimal digits, which is how `record_plan_file` in `names.rs` names a record plan. The compiler, the Babel plugin and the SWC plugin hash the same text:

- The compiler reads the slice of the source file.
- Babel's `quasi.value.raw` has LF already and keeps escapes as written. I checked this with `@babel/parser`.
- SWC's `TplElement.raw` is the slice of the source file, according to `parse_tpl_element` in `swc_ecma_parser`. I read that function and did not run it.

The hash is of the exact text. A hash that ignores insignificant whitespace needs a tokenizer in JavaScript, in the SWC plugin and in the compiler, because whitespace inside strings and descriptions is significant. If two of them disagree on one input, the import points to a file that does not exist. The exact text needs no agreement about the grammar.

This has consequences while a literal is being edited:

- Each edit of the text renames the file, also an edit of whitespace. Until the daemon has written the new file, the import does not resolve and `iso(...)` has the TypeScript error "No overload matches this call". The daemon compiles 100 ms after the last change. Vite 5.4.21 shows its error overlay in between and reloads the page by itself when the file appears. I tested that reload.
- The compiler writes files only when the project has no error. While any error remains, an edited literal has no file and its module does not load. Today the path stays the same, so the application keeps running the plan of the last good text.
- The daemon deletes the file of a text that no literal has any more.
- Two literals with equal text, in one file or in two, share one file and one overload.
- Two literals that differ only in whitespace have two function files and one plan file.

### The overloads in `iso.ts`

`iso.ts` has one overload for each text, and its parameter type is that text:

```ts
// generated by crates/typescript_artifacts/src/iso.rs
export function iso(
  literal: `
  loadable(ids: Array<PresidentId>) {
    terms(ids) {
      number
      Card
    }
  }
`,
): typeof loadable__89b3dcf85b682974;

export function iso(
  literal: `loadable(termNumber: TermNumber) GalleryPage(termNumber)`,
): typeof loadable__eba049909dfb55be;
```

The type is a template literal type with the raw text, so TypeScript decodes its escapes exactly as it decodes those of the call. With TypeScript 5.6.3 I checked these cases:

- Two literals of about 13,000 characters each get their own overload.
- A literal and another literal that starts with the same text are told apart, in any order of the overloads.
- A literal with `\u0041`, `` \` `` and `\${` matches, and a call in a CRLF file matches an overload in an LF file.
- 300 overloads for fields next to them leave the check at 0.47 s.
- The printer and the formatter of `typescript_artifacts` keep the raw text unchanged.

`MatchesWhitespaceAndString`, which the overloads of `field` use, does not fit here. It matches a prefix of the literal, `loadable foo` is a prefix of `loadable foo { b }`, and two selection sets can share any prefix, so the order of the overloads would decide the type.

## Change 1: `match` is a selection

A top-level loadable holds one selection without an alias, and so do an arm and the operand of `match` in [loadable.md](loadable.md). Today `match foo { ... }` is a field whose body is a list of arms. Then `match` cannot hold any other operand, and a second type, `SelectionBody`, exists beside `SelectionItem`. This change makes `match` a kind of `SelectionItem` and removes `SelectionBody`. The same literals parse, the same errors are reported, and the same files are generated.

A slot of a selection set holds an `AliasedSelection { reader_alias, item: WithSpan<SelectionItem> }`.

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

Each pass over a selection set is a loop with a `match` over the item. The body of each loop becomes a function over one item, and the function over a set calls it. Change 6 calls these functions for the selection of a loadable.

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

`selection_syntax_errors` checks the directives of an item at `Node::AliasedSelection` today. The operand of a `match` has no `AliasedSelection`, so the check moves to `Node::Selection` and `Node::VariantSelection`, which every field and every variant has in every position. `SelectionItem::directive_set` has no production reader then and is deleted. The tests in `directive_set.rs` read the directives of the field.

I built this change together with the alias prefactor in a copy of i2 at `0b5354b73`, with other type names. The presidents demo regenerated with no change in its 111 files, and no language server fixture changed.

## Change 2: the plan of a loadable is the plan of an anonymous field

The literal is still `loadable Root.field`, and its function still takes the parameters of the field. The compiler describes that as a selection of the field, with one variable for each parameter, and plans the selection. The plan file moves from `Root/loadables/<f>/execution_plan.ts` to `Root/anonymous_fields/<hash>.ts`. Its steps do not change.

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// Two anonymous fields with one key have one plan. The parameters' names,
/// their types and every type argument are absent, because no plan holds them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AnonymousFieldKey {
    pub selection: MemoRef<ReaderSelectionItem<PlanVariable, ()>>,
}

/// The selection of `field` with one variable for each of its parameters.
pub(crate) fn declared_field_as_anonymous<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<AnonymousFieldKey> {
    let arguments = field_argument_names(db, client, field)
        .clone_err()?
        .iter()
        .enumerate()
        .map(|(index, _)| ArgumentValue::Variable(PlanVariable(index)))
        .collect::<Vec<_>>();
    let selection = ReaderSelectionItem::Field(
        ReaderSelection {
            name: field,
            type_arguments: (),
            arguments,
            selection_set: None,
        }
        .boxed(),
    );
    AnonymousFieldKey {
        selection: pico::intern_ref(db, selection.reference()),
    }
    .wrap_ok()
}
```

The record of every key is `Root`, so the key does not store it. The struct has a named field because [loadable.md](loadable.md) adds the entity of the record, for a `loadable` that is selected on another type.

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
    let mut step_order = StepOrder::default();
    insert_item(
        db,
        client,
        &mut step_order,
        &mut Vec::new(),
        &mut Vec::new(),
        key.selection.lookup(db),
    )?;
    let (plan, _) = steps(db, step_order);
    plan.wrap_ok()
}
```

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
    loadable_keys(db, client).keys.iter().for_each(|loadable| {
        match declared_field_as_anonymous(db, client, loadable.field) {
            Ok(key) => {
                walked.anonymous_fields.insert(key);
            }
            Err(error) => {
                walked
                    .errors
                    .insert(InvalidDeclarationError::Lookup(error).to::<PlanError>());
            }
        }
    });
    walked.anonymous_fields.iter().for_each(|key| {
        match anonymous_field_plan(db, client, key.clone()) {
            Ok(plan) => walked.record_plans.extend(plan.nested_keys().cloned()),
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        }
    });
```

`anonymous_field_keys` returns the first error of the walk or the keys, as `record_plan_keys` does.

A plan error always points into the declaration of a field, so the addresses in `plan_error.rs` do not change. A field that needs its own value is found while the planner is inside that field's selection set, and the check of growing arguments walks the declarations of fields. No field can select an anonymous field, so it is part of no cycle.

The plan gets a file like the one of a record plan:

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// The file of the plan of one anonymous field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AnonymousFieldFile {
    pub hash: u64,
}

pub(crate) fn anonymous_field_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &AnonymousFieldKey,
) -> AnonymousFieldFile {
    let mut text = root_name().lookup().to_owned();
    text.push('\n');
    push_item_text(&mut text, key.selection.lookup(db));
    AnonymousFieldFile {
        hash: hash_of_text(text.as_str()),
    }
}

/// The first 8 bytes of the SHA-256 of `text`, most significant byte first.
fn hash_of_text(text: &str) -> u64 {
    Sha256::digest(text)
        .iter()
        .take(8)
        .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>())
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn anonymous_field_module_path(file: AnonymousFieldFile) -> String {
    format!("{}/anonymous_fields/{:016x}", root_name(), file.hash)
}

pub(crate) fn anonymous_field_alias(file: AnonymousFieldFile) -> String {
    format!("{}__anonymous_field__{:016x}", root_name(), file.hash)
}
```

`record_plan_file` calls `hash_of_text` too. A record plan and an anonymous field on the same set have the same text, and their files have different exports. The two folders keep them apart.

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

`generate_artifacts` makes one `anonymous_field_artifact` for each of `anonymous_field_keys`. `execution_plan_artifact` and `execution_plan_module` are deleted. `ImportedName::ExecutionPlan(LoadableFile)` becomes `ImportedName::AnonymousField(AnonymousFieldFile)`, and the function file imports the plan through it. `LoadableArtifact` has one variant left, so it is deleted, and `loadable_artifact_module(key, artifact)` becomes `loadable_module_path(file)`, which returns `Root/loadables/<f>/loadable`.

## Change 3: files and overloads by the text of the literal

The literal is still `loadable Root.field`. Its function file moves to `loadables/<hash>.ts`, both plugins import that path, and `iso.ts` compares the exact text.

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
```

`loadable_keys` returns `DeclarationKeys<(LoadableText, LoadableKey)>`, and `loadable_file` receives the text. Change 6 deletes `loadable_keys` and `LoadableKey`.

### The names

```rust
// from crates/typescript_artifacts/src/names.rs, before
pub(crate) struct LoadableFile {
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

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn loadable_module_path(file: LoadableFile) -> String {
    format!("loadables/{:016x}", file.0)
}

pub(crate) fn loadable_import_name(file: LoadableFile) -> String {
    format!("loadable__{:016x}", file.0)
}
```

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

The signature of a `LoadableOverload` has no type parameter, and its parameter has the type `TypeScriptType::TemplateLiteral(text)`. The overloads of declarations come first, in the order of `overload_order`. The loadables follow, in the order of their texts. A declaration starts with another keyword, so no literal matches both. `loadable_overload` builds its value from the text and no longer writes `loadable Root.field`.

### The plugins

Both plugins recognize `loadable` by its keyword and hash the raw text. They no longer read the type, the field or the type arguments, so no later change of the grammar changes a plugin.

```js
// from libs/isograph-babel-plugin/compileTag.js, before
const operationRegex =
  /^\s*(?:(loadable)\s+|field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+))([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?/;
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

`createHash` comes from `node:crypto`. `parseIsoLiteral` returns `{ kind: 'Loadable', hash: loadableHash(content) }`, and `compileImportStatement(t, path, hash, file)` builds the path `/__isograph/loadables/${hash}.ts` with the name hint `loadable`. The rest of that function stays.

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

## Change 4: `loadable` writes no type

Every loadable starts at `Root`, so the literal does not write it.

```tsx
// from demos/presidents/src/application/App.tsx, before
return iso(`loadable Root.GalleryPage`)(route.number);
// from demos/presidents/src/application/App.tsx, after
return iso(`loadable GalleryPage`)(route.number);
```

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
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableDeclaration {
    #[resolve_field]
    #[parent_variant(LoadableDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(LoadableDeclaration)]
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    #[resolve_field]
    #[parent_variant(LoadableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

fn parse_loadable(cursor: &mut ItemCursor<'_>) -> Result<LoadableDeclaration, WithSpan<AstError>> {
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
        Expectation::Selection,
    )?;
    let type_arguments = consume_type_argument_list(cursor);
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    LoadableDeclaration {
        name: name.map(SelectableNameWrapper),
        type_arguments,
        directive_set,
    }
    .wrap_ok()
}
```

`parse_type_dot_name` has one caller left, `parse_selectable_declaration`, and loses the parameter `name_role`. `TypeAnnotationParent` loses its variant `LoadableDeclaration`.

The compiler takes the record from the position instead of an annotation:

```rust
// from crates/iso_types/src/iso_type.rs, after
/// The built-in entity `Root` as a type.
pub fn root_type() -> IsoType {
    IsoType::Entity(EntityType {
        name: root_name(),
        arguments: Vec::new(),
    })
}
```

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after, in impl SelectionParent
    /// The record that a top-level `loadable` reads.
    pub fn root() -> Self {
        Self::Typed(root_type())
    }
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub(crate) fn loadable_resolution<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &LoadableDeclaration,
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<LoadableKey> {
    let own = written_arguments(
        db,
        client,
        Slice::new(),
        declaration.type_arguments.as_ref(),
        errors,
        report,
    );
    let name = declaration.name.map(|name| name.0);
    let (field, bindings) =
        resolve_on_record(db, client, root_type().reference(), name, report)?;
    let applied = instantiate(db, client, field, bindings, own?, &mut |error| {
        report(ValidationError::SelectionTypeArgumentCount(error).with_span(name.location));
    })?;
    LoadableKey {
        field: applied.field,
        type_arguments: applied.type_arguments,
    }
    .wrap_some()
}
```

- `ValidationError::LoadableNotOnRoot` is deleted. A loadable on another type cannot be written.
- `SelectionParent::of_loadable` is deleted. `loadable_hover`, `selectable_for_selectable_name_path` and `reference_parent` in `rename.rs` call `SelectionParent::root`.
- Completion offers the fields of `Root` after `loadable `, where it offers them after `loadable Root.` today.

The change also rewrites each `loadable Root.x` in the tests, the fixtures, the demo and [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) to `loadable x`.

## Change 5: errors name the owner of a selection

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

These errors hold a `SelectionOwner` in place of the `SelectableKey`, and their texts stay: `UndeclaredVariableError`, `VariableTypeMismatch`, `DuplicateArgumentDefinition`, `UnparsedSelectionError`, `UnresolvedSelectionError` and `UncheckedArgumentsError`. Change 6 is the first to construct `SelectionOwner::Loadable`.

The functions that read a parameter list take the list instead of the literal of a field:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// `Err` when a bracket of the list outside of its types did not match.
fn argument_list<'a>(
    errors: &[WithSpan<ParseError>],
    list: Option<&'a WithSpan<VariableDeclarationList>>,
) -> DiagnosticResult<Option<&'a VariableDeclarationList>>

/// Each parameter once, in order.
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

`field_argument_definitions` calls both. `argument_definitions` is the rest of its body, and `first_arguments` takes a `SelectionOwner`.

## Change 6: parameters and a selection after `loadable`

The snippets show the code after steps 10 to 13. Each step leaves out the parts that belong to a later one, as "Steps" says.

### Parser

```rust
// from crates/isograph_parser/src/selections.rs, after
/// `loadable<T>(id: FooId) foo(id)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableSelection {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Loadable)]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableSelectionPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableKeyword;

pub type LoadableSelectionPath<'a> =
    PositionResolutionPath<&'a LoadableSelection, IsoLiteralParsePath<'a>>;

pub type LoadableKeywordPath<'a> =
    PositionResolutionPath<&'a LoadableKeyword, LoadableSelectionPath<'a>>;
```

`IsoLiteralItem::Loadable` holds a `LoadableSelection`, and `LoadableDeclaration` is deleted. [loadable.md](loadable.md) puts the same node into `SelectionItem`.

`TypeParameterListParent` gains `Loadable(LoadableSelectionPath<'a>)`, and `SelectionItemParent` gains `Loadable(PathLink<'a, LoadableSelectionPath<'a>>)`. `VariableDeclarationListPath` gets a parent with two variants:

```rust
// from crates/isograph_parser/src/variables.rs, after
#[derive(Debug)]
pub enum VariableDeclarationListParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Loadable(LoadableSelectionPath<'a>),
}

pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, VariableDeclarationListParent<'a>>;
```

`SelectableNameWrapperParent`, `TypeArgumentListParent` and `IsographFieldDirectiveListParent` lose their variant `LoadableDeclaration`. The field after `loadable` is a `Selection`, like any selected field, and holds its own type arguments, arguments and directives.

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The rest of `loadable<T>(id: FooId) foo(id)` after `keyword`.
pub(crate) fn parse_loadable(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> LoadableSelection {
    LoadableSelection {
        keyword,
        type_parameters: consume_field_type_parameter_list(cursor),
        variable_definitions: consume_variable_declaration_list(cursor),
        selection: consume_inner_selection(cursor),
    }
}

fn consume_inner_selection(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<Box<SelectionItem>>, ()> {
    cursor
        .spanning(|cursor| parse_selection_item(cursor, Expectation::Selection).map(Box::new))
        .map_err(|error| cursor.report_error(error))
}
```

`parse_selection_item` is the function that a selection set calls after the alias. It has two parts:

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

/// `as V { ... }`, `match foo { ... }` or `{ ... }`. Consumes nothing when
/// the selection starts with the name of a field.
fn consume_keyword_or_set(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<SelectionItem>, WithSpan<AstError>>

/// `foo<Number>(1) { ... }`
fn parse_field(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<SelectionItem, WithSpan<AstError>>
```

The parse of a loadable cannot fail. A missing selection is an error at its place, and the keyword and the parameters keep their hover.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in parse_iso_literal_item
        Ok(DeclarationKeyword::Loadable) => {
            let loadable = parse_loadable(cursor, LoadableKeyword.with_span(keyword.location));
            cursor.consume_line_breaks();
            IsoLiteralItem::Loadable(loadable).wrap_ok()
        }
```

The formatter keeps a loadable without braces on the line of the backticks and gives a loadable with braces its own lines, like a field:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in impl ParsedIsoLiteral
    pub(crate) fn outer_group(&self) -> Group {
        match self
            .item
            .as_ref()
            .map(|parsed| parsed.item.item.item.reference())
        {
            Ok(IsoLiteralItem::Loadable(loadable)) => loadable.outer_group(),
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_)) | Err(_) => Group::Block,
        }
    }
```

```rust
// from crates/isograph_parser/src/selections.rs, after
impl LoadableSelection {
    pub(crate) fn outer_group(&self) -> Group {
        match self.selection.as_ref().map(|selection| selection.item.as_ref()) {
            Ok(SelectionItem::Field(Selection {
                selection_set: None,
                ..
            })) => Group::Compact,
            Ok(_) | Err(()) => Group::Block,
        }
    }
}
```

The formatter prints `loadable(id: FooId) foo(id)`. Today a keyword puts a space before a parenthesis, and a closing parenthesis has no space before a name. A period after a closing bracket, as in `Option<Number>.Some(5)`, must stay without a space.

```rust
// from crates/isograph_parser/src/layout.rs, before, in gap
        (Open(_), _) | (_, Close | Open(Group::Inline)) => Gap::Inline(""),
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded)) => Gap::Inline(" "),
```

```rust
// from crates/isograph_parser/src/layout.rs, after, in gap
        (Open(_), _) | (_, Close | Open(Group::Inline)) | (Spaced, Open(Group::Compact)) => {
            Gap::Inline("")
        }
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded))
        | (Close, Plain) => Gap::Inline(" "),
```

`Layout` gains the variant `Tight`, which has no space on either side unless its neighbor asks for one, and `RecordedToken::new` gives it to `Token::Period`.

### The anonymous field

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// A selection with declared parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnonymousField {
    pub type_parameters: Vec<TypeParameterName>,
    /// The position of a parameter is the index of its plan variable.
    pub parameters: Vec<Parameter>,
    pub selection: ReaderSelectionItem<VariableName>,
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
            selection: pico::intern_ref(db, selection.reference()),
        }
    }
}
```

`Parameter` is the struct of `iso_types` with a name and an `IsoType`. `AnonymousField` holds no record, because the position gives it.

Three functions read a `LoadableSelection`: one gives the names in scope under it, one checks it and one resolves it. Each takes the scope and the record around the `loadable`, so [loadable.md](loadable.md) calls the same three functions for a `loadable` in a selection.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// What a selection under a `loadable` can use: the names of the enclosing
/// scope, then the names that the `loadable` declares.
pub(crate) struct LoadableScope {
    pub type_parameters: IndexSet<TypeParameterName>,
    /// `None` when the variables of the enclosing scope are unknown or the
    /// parameters did not parse.
    pub variables: Option<Vec<ArgumentDefinition>>,
}

impl LoadableScope {
    pub(crate) fn within<'a>(&'a self, enclosing: Scope<'a>) -> Scope<'a> {
        Scope {
            type_parameters: self.type_parameters.as_slice(),
            variables: self.variables.as_deref(),
            ..enclosing
        }
    }
}

pub(crate) fn loadable_scope<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    enclosing: Scope<'_>,
    loadable: &LoadableSelection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> LoadableScope {
    let mut type_parameters = enclosing
        .type_parameters
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    parameters(loadable.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, report);
    });
    let list = loadable.variable_definitions.as_ref();
    list.into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let _ = resolve_field_type(
                db,
                client,
                type_parameters.as_slice(),
                variable.item.type_.reference(),
                enclosing.parse_errors,
                report,
            );
        });
    let known = enclosing.variables.unwrap_or_default();
    duplicate_argument_definition_errors(enclosing.owner, known, list)
        .map(|(error, _)| error)
        .chain(literal_argument_name_errors(list))
        .for_each(&mut *report);
    let declared = argument_list(enclosing.parse_errors, list).and_then(|list| {
        argument_definitions(
            db,
            client,
            enclosing.owner,
            type_parameters.as_slice(),
            list,
            enclosing.parse_errors,
        )
    });
    LoadableScope {
        variables: enclosing
            .variables
            .zip(declared.ok())
            .map(|(known, declared)| known.iter().cloned().chain(declared).collect()),
        type_parameters,
    }
}
```

`duplicate_argument_definition_errors` gains the parameter `enclosing: &[ArgumentDefinition]`, whose names count as declared. A field passes an empty slice.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
pub(crate) fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    loadable: &LoadableSelection,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
) {
    let inner = loadable_scope(db, client, scope, loadable, &mut |error| {
        report(scope.site.diagnostic(error));
    });
    let Ok(selection) = loadable.selection.as_ref() else {
        return;
    };
    validate_item(
        db,
        client,
        inner.within(scope),
        parent,
        selection.item.as_ref(),
        extra,
        report,
    );
}
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// `Err` when a parameter or the selection has an error.
pub(crate) fn resolve_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    loadable: &LoadableSelection,
) -> DiagnosticResult<AnonymousField> {
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(scope.owner).to_string(), None);
    let mut problem = None;
    let inner = loadable_scope(db, client, scope, loadable, &mut |error| {
        problem.get_or_insert(error.item);
    });
    if let Some(problem) = problem {
        return Diagnostic::new(problem.to_string(), None).wrap_err();
    }
    let parameters = inner
        .variables
        .as_ref()
        .ok_or_else(unchecked)?
        .iter()
        .skip(scope.variables.map_or(0, <[_]>::len))
        .map(|definition| {
            Parameter {
                name: definition.name,
                type_: definition.type_.clone().map_err(|_| unchecked())?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let selection = loadable
        .selection
        .as_ref()
        .map_err(|()| Diagnostic::new(UnparsedSelectionError(scope.owner).to_string(), None))?;
    AnonymousField {
        type_parameters: inner
            .type_parameters
            .iter()
            .skip(scope.type_parameters.len())
            .copied()
            .collect(),
        parameters,
        selection: reader_item(
            db,
            client,
            inner.within(scope),
            parent,
            selection.as_ref().map(Box::as_ref),
        )?,
    }
    .wrap_ok()
}
```

### The top level

A top-level literal has an empty enclosing scope and the record `Root`. Nothing else is specific to it.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
impl<'a> Scope<'a> {
    /// The scope around a top-level `loadable`, which declares no names.
    pub(crate) fn of_loadable_literal(
        site: LiteralSite,
        parse_errors: &'a [WithSpan<ParseError>],
    ) -> Self {
        Self {
            site,
            owner: SelectionOwner::Loadable,
            type_parameters: Slice::new(),
            variables: <&[ArgumentDefinition]>::default().wrap_some(),
            parse_errors,
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in item_validation_errors
        IsoLiteralItem::Loadable(loadable) => {
            let mut problems = Vec::new();
            selection_syntax_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
            unused_parameter_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
            let root = root_type();
            let parent = ParentType {
                type_: root.reference(),
                type_source: None,
            }
            .with_span(loadable.keyword.location);
            validate_loadable(
                db,
                client,
                Scope::of_loadable_literal(site, parse_errors),
                parent,
                loadable,
                parsed.extra(),
                &mut |error| problems.push(error),
            );
            problems.into_iter().boxed()
        }
```

`ParsedIsoLiteral::extra` returns the items that did not parse after the declaration, which the slot of the literal holds. `selection_syntax_errors` visits the whole literal, so the errors for a name that appears twice, a missing alias and a directive on a selection cover a loadable without new code.

```rust
// from crates/isograph_compiler/src/schema.rs, after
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

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// The anonymous field that a top-level literal declares.
#[memo]
pub fn anonymous_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<AnonymousField> {
    let unparsed = || {
        Diagnostic::new(
            UnparsedSelectionError(SelectionOwner::Loadable).to_string(),
            None,
        )
    };
    let site = loadable_literals(db, client)
        .get(text.reference())
        .ok_or_else(unparsed)?
        .dereference();
    let parsed = parse_iso_literal(text.lookup());
    let loadable = parsed.loadable().ok_or_else(unparsed)?;
    let root = root_type();
    let parent = ParentType {
        type_: root.reference(),
        type_source: None,
    }
    .with_span(loadable.keyword.location);
    let scope = Scope::of_loadable_literal(site, parsed.errors.as_slice());
    resolve_loadable(db, client, scope, parent, loadable)
}
```

The text is the key of `anonymous_field`, because the meaning of a literal depends only on its text and on the declarations that it names. The memo parses the text itself, and an edit elsewhere in the file does not change its result. `ParsedIsoLiteral::loadable` returns the `LoadableSelection` of a literal that has one.

`LoadableKey`, `loadable_resolution`, `loadable_keys` and `declared_field_as_anonymous` are deleted. `walk_plans` takes the keys from the literals:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in walk_plans
    walked.anonymous_fields.extend(
        loadable_literals(db, client)
            .keys()
            .filter_map(|text| anonymous_field(db, client, text.dereference()).as_ref().ok())
            .map(|field| field.key(db)),
    );
```

The errors of a literal that has no `AnonymousField` come from the checks.

The plan of a set gets its last step:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, at the end of anonymous_field_plan
    let (mut plan, mut positions) = steps(db, step_order);
    if let ReaderSelectionItem::SelectionSet(set) = selection {
        let data = positions.plan_selection_set(set, &mut plan.0);
        plan.0.push(PlanStep::SelectionSet(data));
    }
    plan.wrap_ok()
```

`selection` is `key.selection.lookup(db)`.

### Parameters that nothing uses

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// Reports each parameter and type parameter of a `loadable` that nothing in
/// the literal refers to. No error when a part of the literal did not parse,
/// because that part can hold the use.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    if !parsed.errors.is_empty() {
        return;
    }
    let mut used = HashSet::new();
    let mut declared = Vec::new();
    parsed.for_each_path(|path| match path.item {
        Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_)) =>
        {
            used.extend(variable_for_path(name.reference()).map(|found| found.name.location));
        }
        Node::EntityNameWrapper(name) => {
            used.extend(type_parameter_for_path(name.reference()).map(|found| found.location));
        }
        Node::LoadableSelection(loadable) => {
            let variables = loadable.inner.variable_definitions.as_ref();
            declared.extend(
                variables
                    .into_iter()
                    .flat_map(|list| items_that_parsed(list.item.0.reference()))
                    .map(|variable| {
                        let name = variable.item.name;
                        ValidationError::UnusedParameter(name.item.0).with_span(name.location)
                    }),
            );
            declared.extend(parameters(loadable.inner.type_parameters.as_ref()).map(
                |parameter| {
                    ValidationError::UnusedLoadableTypeParameter(parameter.item.0)
                        .with_span(parameter.location)
                },
            ));
        }
        _ => {}
    });
    declared
        .into_iter()
        .filter(|error| !used.contains(error.location.reference()))
        .for_each(report);
}
```

A use is counted for the declaration that it resolves to, by the place of that declaration.

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("The parameter `{0}` of `loadable` is not used.")]
    UnusedParameter(VariableName),
    #[error("The type parameter `{0}` of `loadable` is not used.")]
    UnusedLoadableTypeParameter(TypeParameterName),
```

### Generated files

The function file takes its types from the anonymous field. `item_type`, `iso_type`, `type_arguments` and `typescript_parameters` receive a `TypeOwner` in place of a `SelectableKey`, and `TypeOwner` gains the variant `Loadable`. The owner names the type parameters that are in scope in the file.

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// `<T>(<parameters>) => ItemCleanupPair<value>`
pub(crate) fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    field: &AnonymousField,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    let type_params = field
        .type_parameters
        .iter()
        .map(|name| {
            imports
                .identifier(LocalName::TypeParameter((owner, name.dereference())))
                .map(TypeParam::unconstrained)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let params = field
        .parameters
        .iter()
        .map(|parameter| {
            TypedName {
                name: Identifier::escape_reserved(parameter.name.lookup())?,
                type_: imports.iso_type(owner, parameter.type_.reference())?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let value = item_type(db, client, owner, field.selection.reference(), imports)?;
    FunctionType {
        type_params,
        params,
        return_type: imports.item_cleanup_pair(value)?,
    }
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// The module `loadables/<hash>.ts` default-exports a function that runs the
/// plan of an anonymous field on the value of `Root`.
pub(crate) fn loadable_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let field = anonymous_field(db, client, text).clone_err()?;
    let mut imports = ModuleImports::default();
    let plan_file = anonymous_field_file(db, field.key(db).reference());
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(plan_file)?,
            args: Vec::new(),
        }
        .boxed(),
    );
    let function =
        loadable_function_type(db, client, TypeOwner::Loadable, field, &mut imports)?;
    let (rest, arguments) = if function.params.is_empty() {
        (None, Expression::Array(Vec::new()))
    } else {
        let parameters = imports.identifier(LocalName::Generated(PARAMETERS))?;
        let members = function
            .params
            .into_iter()
            .map(|parameter| TupleMember {
                label: parameter.name,
                type_: parameter.type_,
            })
            .collect();
        (
            TypedName {
                name: parameters,
                type_: TypeScriptType::Tuple(members),
            }
            .wrap_some(),
            Expression::Identifier(parameters),
        )
    };
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ExecuteLoadable)?,
            args: vec![plan, arguments, ROOT_VALUE],
        }
        .boxed(),
    );
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            type_params: function.type_params,
            params: Vec::new(),
            rest,
            return_type: None,
            body: Expression::As(
                AsExpression {
                    expression: executed,
                    type_: function.return_type,
                }
                .boxed(),
            ),
        }
        .boxed(),
    ))
    .wrap_vec();
    let path = ArtifactPath::try_from(format!("{}.ts", loadable_module_path(loadable_file(text))))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items,
    }
    .wrap_ok()
}
```

`ROOT_VALUE` is the expression `null` that [implicit-root.md](implicit-root.md) defines. `ArrowFunction` gains `type_params: Vec<TypeParam>`, as `FunctionType` has. The function has a rest parameter, because a parameter can have the name of an import of the file, such as `executeLoadable`, and the label of a tuple member declares no name.

The overload needs nothing for a generic function, because `typeof loadable__<hash>` is the generic type. `generate_artifacts` and `iso_module` make one `loadable_artifact` and one `LoadableOverload` for each key of `loadable_literals`.

### Editor

The functions that walk from a node up to its declaration return a `&SelectableDeclaration` today. They return this instead:

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
/// The declaration that a node of a selection is part of.
#[derive(Clone, Copy)]
pub enum SelectingDeclaration<'a> {
    Selectable(&'a SelectableDeclaration),
    Loadable(&'a LoadableSelection),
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

`selection_context` and `selection_body_context` become one function over the place of a selection, and `rename.rs` calls it for a selection that is not in a set:

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after
/// The declaration that a selection is part of, and the record that the
/// selection reads.
pub fn selection_context<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'a>,
) -> DiagnosticResult<(SelectingDeclaration<'a>, SelectionParent)>
```

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after, in selection_context
        SelectionItemParent::Loadable(loadable) => (
            SelectingDeclaration::Loadable(loadable.inner),
            SelectionParent::root(),
        )
            .wrap_ok(),
```

- `enclosing_field`, `field_of_body`, `field_of_value`, `field_of_arguments` and `field_variable` in `type_parameter_for_path.rs`, `SelectionLookup::nested` in `selectable_for_path.rs`, and `checked_selection_parent` and `checked_body_parent` in `rename.rs` use `SelectingDeclaration`. A field also has the list after `field`, which `parent_type_parameter` reads.
- `resolve_path` in `selection_walk.rs` takes `SelectionParent::root()` for a selection under a `LoadableSelection` and stores nothing for it.
- Completion offers the fields of `Root` after the parameters and inside the braces. After the closing `}` of the outer set it offers nothing, as in a field.
- `loadable_hover` in `selectable_for_path.rs` and the special cases for loadables in `rename.rs`, `hover.rs` and `selection_walk.rs` are deleted. The field after `loadable` is a selection, so hover, go-to-definition, references and rename reach it through the code for selections.
- Rename of a parameter or of a type parameter changes its uses in the literal. Rename of a field changes the text of each loadable that selects it.

### mental-model.md

In the list of building blocks, `Loadable` becomes `AnonymousField`. The section "Loadable" is replaced by this one:

~~~text
## Anonymous field

An anonymous field is declared parameters and a selection. It can declare type parameters. It has no name and no function. Its value is the value of its selection.

```rust
struct AnonymousField {
    type_parameters: Vec<TypeParameterName>,
    parameters: Vec<Parameter>,
    selection: SelectionItem,
}
```

A `loadable` declares an anonymous field and gives a function. The function takes one argument for each parameter, constructs the selection, and returns the value and a cleanup.

```text
loadable HomePage
loadable(id: UserId) user(id) { name }
loadable<T>(record: T) at<T>(record) { describe }
loadable(id: UserId) { user(id) { name } settings }
```

The value of `loadable(id: UserId) user(id) { name }` is the value of `user(id) { name }`. The value of the last one is an object with `user` and `settings`. The parameters follow the rules for the parameters of a selectable declaration, and every argument is written. The caller of the function supplies the type parameters, whether they stand in a parameter type or in a type argument of the selection.

The place of the `loadable` decides the record that the selection reads. A top-level literal reads `Root`, whose one value the generated code passes, so the application passes only the arguments.

A record of another type is reached through a selectable on `Root`, such as `field Root.user(id: UserId) to User`. The function of that selectable supplies the record. An application that already holds a record passes it as an argument, as in `field Root.at<T>(record: T) to T`.

An anonymous field is not a selectable, because no selection can name it. It has no `to` clause and creates no entity. An anonymous entity is something else: it is the target of a named selectable whose declaration has no `to` clause.
~~~

In the two examples, "Loadable: selectable `Root.HomePage`." becomes "Anonymous field: no parameters, selection `HomePage`." In the GraphQL example the loadable becomes `loadable(id: ID) HomePage(id)`. The sentences about steps and requests under a loadable stay. The link in [presidents-demo.md](../../../docs-website/docs/presidents-demo.md) goes to `mental-model.md#anonymous-field`.

In `AGENTS.md`, the coding standard about interned-key wrappers says that a loadable name is a `SelectableNameWrapper`. That sentence keeps only the selectable name.

### The demo

Three literals in the presidents demo declare their parameters. The form without them is an error, so they change in the same PR.

```tsx
// from demos/presidents/src/application/App.tsx, before
    case 'Gallery':
      return iso(`loadable GalleryPage`)(route.number);
    case 'Lineage':
      return iso(`loadable LineagePage`)(route.number);
    case 'MountRushmore':
      return iso(`loadable MountRushmorePage`)();
    case 'Favorites':
      return iso(`loadable FavoritesPage`)(favoriteIds());
```

```tsx
// from demos/presidents/src/application/App.tsx, after
    case 'Gallery':
      return iso(`loadable(termNumber: TermNumber) GalleryPage(termNumber)`)(
        route.number,
      );
    case 'Lineage':
      return iso(`loadable(termNumber: TermNumber) LineagePage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`loadable MountRushmorePage`)();
    case 'Favorites':
      return iso(`loadable(ids: Array<PresidentId>) FavoritesPage(ids)`)(
        favoriteIds(),
      );
```

The page fields still log their construction and return their components, so the page works as before.

## Change 7: hover on the keyword

Hover on `loadable` shows the header of the literal, the type of the function and the generated file:

~~~text
```iso
loadable(termNumber: TermNumber)
```

```ts
(termNumber: TermNumber) => ItemCleanupPair<Root__GalleryPage__output_type>
```

Each call constructs the selection. The caller runs the cleanup.

Generated file: [__isograph/loadables/eba049909dfb55be.ts](file:///Users/me/presidents/src/__isograph/loadables/eba049909dfb55be.ts)
The compiler writes it when the project has no errors.
~~~

The last sentence also covers the time before the file exists. The server answers from its database and does not read the disk.

If `anonymous_field` returns an error, hover shows the header and "This literal has an error, so it has no generated file." If `variable_definitions` did not parse, the header has no parameters. In a Markdown document hover shows only the header, because no file is generated for a document.

The link is a `file:` URI in Markdown. Whether an editor opens it from a hover is up to the editor. I have not tested this in VS Code or Zed. The path is readable text in either case.

The type and the path belong to the host language, so the trait `HostLanguage` gains a constant and two functions. The name of the file is a hash, so hover is the only place that connects the literal to the file, and the core must not know TypeScript to show it. `HostLanguage` has one production implementation, in `isograph_extract_typescript`, which calls `typescript_artifacts`.

```rust
// from crates/isograph_compiler/src/host_language.rs, after, in trait HostLanguage
    /// The name of the host language in a Markdown code block.
    const MARKDOWN_LANGUAGE: &'static str;

    /// The type of the function in the syntax of the host language.
    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: SelectionOwner,
        field: &AnonymousField,
    ) -> DiagnosticResult<String>;

    /// The generated file of a top-level literal.
    fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath>;
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
pub fn loadable_function_type_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: SelectionOwner,
    field: &AnonymousField,
) -> DiagnosticResult<String> {
    let owner = match owner {
        SelectionOwner::Field(key) => TypeOwner::Field(key),
        SelectionOwner::Loadable => TypeOwner::Loadable,
    };
    let mut imports = ModuleImports::default();
    let function = loadable_function_type(db, client, owner, field, &mut imports)?;
    swc::type_text(TypeScriptType::Function(function.boxed()).reference())
}

pub fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath> {
    ArtifactPath::try_from(format!("{}.ts", loadable_module_path(loadable_file(text))))
}
```

`swc::type_text(type_: &TypeScriptType) -> DiagnosticResult<String>` prints one type with the emitter that `swc::print` uses for a module. `loadable_module` calls `loadable_path` too.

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

## Change 8: the favorites page is a selection set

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
  loadable(ids: Array<PresidentId>) {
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
  const [data, cleanup] = loadFavorites(ids);
  function FavoritesPageComponent({ onSelect }: SelectProps) {
```

The JSX stays. The function ends with `return [FavoritesPageComponent, cleanup];` in place of the callback's end, and `App.tsx` calls `loadFavoritesPage(favoriteIds())`. `ItemCleanupPair` comes from `@isograph/disposable-types`, `Component` from `../component` and `PresidentId` from `../../__isograph/types`.

The user sees the same page. In the Log tab the line for the page names the page instead of the field.

## Tests

Parser, in `selections.rs` and `parse_iso_literal.rs`:

- `loadable` before a field, a field with a set, a set, `as` and `match` parses with the expected tokens and spans, with type parameters, parameters, both and neither. The parameters resolve to their nodes.
- `loadable`, `loadable Root.foo` and `loadable pages: foo` report what they expect. `loadable(n: Number)` keeps its keyword and its parameters.
- `loadable {}` parses, and a line break before the `{` is an error.
- A loadable with braces formats to its own lines, and one without stays inline. `Option<Number>.Some(5)` keeps its format.

Compiler, in `anonymous_field.rs`, `validation.rs` and `execution_plan.rs`:

- Each error of "What the user writes and gets" has the given text and place.
- The plan of a loadable on one field has the steps that it had before change 2. I ran this comparison in a copy of i2, with a record plan in place of the anonymous field, and the steps are equal.
- The plan of a set ends in a `PlanStep::SelectionSet`. The plan of an empty set is that step alone.
- Two texts that differ in whitespace and in the names of the parameters and type parameters have one key.
- A change of a field's description runs no `anonymous_field` again whose literal does not select the field.

Generated files, in `generate_artifacts.rs`:

- The function file and the overload of a field with arguments, of a field with a type argument `Array<Option<Number>>`, of `loadable<T>(record: T) at<T>(record) { describe }`, of `match` and of a set.
- A parameter with the name `executeLoadable` does not change what the function calls.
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
- Hover, go-to-definition, references and rename on a parameter and on a field in the braces, and completion after the parameters and in the braces.

## What stays special

- A set in a selection set needs an alias, and a set after a top-level `loadable` does not. An alias names a property of the enclosing object, and the top level has no such object.
- The value of `Root` comes from the generated function at the top level. In a selection, the step of the enclosing plan passes the current record.
- `loadables/<hash>.ts` exists only for the top level, because only a literal needs a path that a plugin can compute.
- A `loadable` reports an unused parameter and a `field` does not, because only a `field` has a function that receives it.
- A `loadable` has one list of type parameters and a `field` has two, because only a `field` writes a parent type.
- A set ends its plan in a `returnData` step. Every other selection already is the last step of its plan. Change 1 of [loadable.md](loadable.md) removes this case.

## Open questions

There are none.

## Steps

Each step is one PR. Each builds and passes its tests without the next one. The steps of [implicit-root.md](implicit-root.md) land first.

1. The parser has `SelectionItem::Match`, and `SelectionBody` is deleted (change 1). The compiler and the language server read the new type. Behavior-preserving refactor.
2. The compiler has `ReaderSelectionItem::Match`, and `ReaderBody` is deleted (change 1). Behavior-preserving refactor. It depends on step 1.
3. `validate_item`, `reader_item`, `compose_item` and `insert_item` each work on one selection (change 1). Behavior-preserving refactor. It depends on step 2.
4. `item_type` and `push_item_text` in `typescript_artifacts` each work on one selection (change 1). Behavior-preserving refactor. It depends on step 2.
5. The plan of a loadable is the plan of an anonymous field, in `Root/anonymous_fields` (change 2). It changes the path of a generated file. It depends on steps 3 and 4.
6. `iso.ts` compares a loadable with its exact text (change 3, the parts "The text of a literal" and "The overload"). It changes types only. It depends on nothing.
7. The function file of a loadable is `loadables/<hash>.ts`, and both plugins import that path (change 3, the parts "The names" and "The plugins"). It changes the paths of generated files. The compiler and the plugins change together, because they compute the same path. It depends on steps 5 and 6.
8. `loadable` writes no type (change 4). The user writes `loadable GalleryPage`. It depends on step 7, after which no plugin reads the type.
9. Errors name a `SelectionOwner`, and the parameter list functions take a list (change 5). Behavior-preserving refactor. It depends on nothing.
10. `loadable` declares parameters, and every argument is written (change 6). The user writes `loadable(n: TermNumber) GalleryPage(n)`, and the demo changes. `consume_inner_selection` calls `parse_field`, so the selection is a field, with or without a set. The step leaves out the type parameters, the last step of a plan of a set, and `unused_parameter_errors`. It includes the editor and mental-model.md, whose text omits what steps 11 and 12 add. It depends on steps 8 and 9.
11. Any selection stands after a top-level `loadable`, so the user writes `loadable { a b }` and `loadable match foo { ... }`. `consume_inner_selection` calls `parse_selection_item`, and `anonymous_field_plan` adds the last step of a set. It depends on step 10.
12. `loadable` declares type parameters. The node, the scope, the function type and `ArrowFunction` gain them. It depends on step 10.
13. A parameter or a type parameter that nothing uses is an error. It depends on step 12.
14. Hover on `loadable` shows the header and the type of the function (change 7, `MARKDOWN_LANGUAGE` and `loadable_function_type`). It depends on step 12.
15. Hover on `loadable` shows the generated file (change 7, `loadable_path` and `artifact_uri`). It depends on step 14.
16. The favorites page of the demo loads a selection set (change 8). The user sees the same page. It depends on step 11.

[loadable.md](loadable.md) follows, with `loadable` in a selection.
