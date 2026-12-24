# `fn` in place of `loadable`

`fn` replaces the keyword `loadable`. The parentheses are required, also when they are empty, and a `=>` stands before the selection. The meaning is that of `loadable` today: a call constructs the selection and returns the value and a cleanup.

```iso
fn() => MountRushmorePage
fn(first: Number) => allTerms(first) { number }
loadFacts: fn() => { funFact, birthplace }
fn(filter: Filter) => fn(after: Option<Cursor>) => termsMatching(filter, after) { number }
```

```text
function := 'fn' [type parameters] parameters '=>' selection
literal  := function | a declaration
```

## What the user writes

At the root:

```tsx
// from demos/presidents/src/application/App.tsx, before
    case 'Gallery':
      return iso(`loadable(termNumber: TermNumber) GalleryPage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`loadable MountRushmorePage`)();
```

```tsx
// from demos/presidents/src/application/App.tsx, after
    case 'Gallery':
      return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`fn() => MountRushmorePage`)();
```

In a field. Without an alias, the function has the name of the field that it selects:

```iso
field Root.TimelinePage(pageSize: Number) {
  loadMoreTerms: fn(first: Number, after: Option<Cursor>) => allTerms(first, after) {
    edges { node { number, Card } }
  }
  fn() => settings
}
```

Any selection that stands after `loadable` today stands after the `=>`: a field, a set, `as Some { ... }`, `match user(id) { ... }` and another `fn`.

A literal at the root can declare type parameters, as in `fn<T>(item: T) => keep<T>(item)`. In a selection set the parser reads them too, and the compiler reports "A function in a selection set cannot declare type parameters." at the list. The compiler has no scope for them there.

## When `fn` is the keyword

A literal at the root starts with a keyword, so `fn` is always the keyword there. In a selection, `fn` is the keyword if parentheses and then `=>` follow it. Type parameters can stand before the parentheses. Otherwise `fn` is the name of a field.

```text
fn() => avatar                the keyword
fn(id: UserId) => user(id)    the keyword
fn<T>(id: T) => user<T>(id)   the keyword
fn                            the field fn
fn(id)                        the field fn with an argument
fn { a }                      the field fn with a set
fn: avatar                    the alias fn
fn() => fn                    the keyword before the field fn
```

Two texts are errors in both readings, and the parser takes the keyword, because that reading keeps the answers of the editor:

```text
fn => avatar       the parentheses are missing
fn(id: UserId)     the => is missing
```

`fn => avatar` reports "Expected the parameters of the function, like '()' or '(id: Number)', found arrow ('=>')." Hover, go-to-definition and completion work on `avatar`. No argument has the form `id: UserId`, so the types of the parameters have their hover while the user types, as after `loadable` today.

A function reports its first missing part and reads the parts after it. `fn` at the root has one error, for the parentheses, `fn()` has one, for the `=>`, and `fn() =>` has one, for the selection.

An arm of a `match` starts with a pattern, which is the name of a variant or `_`, so `fn => { name }` in an arm is the pattern for a variant named `fn`. A type can have the name `fn` in every place where a type stands.

## The parser

The node is `LoadableDeclaration`, as today. The parentheses are required, so the parameters are a `Result`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
pub struct LoadableDeclaration {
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
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
/// `fn(id: FooId) => foo(id)`
pub struct LoadableDeclaration {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub variable_definitions: Result<WithSpan<VariableDeclarationList>, ()>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}
```

The `=>` has the semantic token `Arrow`, as in an arm, and is not in the tree. A position on it resolves to the `LoadableDeclaration`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
pub(crate) fn parse_loadable(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> LoadableDeclaration {
    let type_parameters = consume_field_type_parameter_list(cursor);
    let variable_definitions = consume_variable_declaration_list(cursor);
    let selection = cursor
        .spanning(|cursor| parse_selection_item(cursor, Expectation::Selection).map(Box::new))
        .map_err(|error| cursor.report_error(error));
    if selection.is_ok() {
        cursor.consume_line_breaks();
    }
    LoadableDeclaration {
        keyword,
        type_parameters,
        variable_definitions,
        selection,
    }
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
/// The rest of `fn(id: FooId) => foo(id)` after `keyword`.
///
/// Without the `=>`, a selection is read for the editor, and its absence is not
/// a second error.
///
/// Consumes line breaks only after a selection, so that `fn() =>`, a line
/// break and `foo` report one error.
pub(crate) fn parse_fn(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> LoadableDeclaration {
    let type_parameters = consume_field_type_parameter_list(cursor);
    let variable_definitions = consume_variable_declaration_list(cursor)
        .ok_or_else(|| cursor.expected(Expectation::FunctionParameters))
        .map_err(|error| cursor.report_error(error));
    let arrow = match variable_definitions {
        Ok(_) => require_arrow(cursor),
        Err(()) => cursor
            .require_token(NonBracketTokenKind::Arrow, IsographSemanticToken::Arrow)
            .map(|_| ()),
    };
    let selection = cursor
        .spanning(|cursor| parse_selection_item(cursor, Expectation::Selection).map(Box::new))
        .map_err(|error| {
            if arrow.is_ok() {
                cursor.report_error(error);
            }
        });
    if selection.is_ok() {
        cursor.consume_line_breaks();
    }
    LoadableDeclaration {
        keyword,
        type_parameters,
        variable_definitions,
        selection,
    }
}
```

`require_arrow` is the code of `parse_match_arm` that reports a missing `=>`. Both functions call it.

```rust
// from crates/isograph_parser/src/selections.rs, after
/// Reports a missing `=>`.
pub(crate) fn require_arrow(cursor: &mut ItemCursor<'_>) -> Result<(), ()> {
    cursor
        .require_token(NonBracketTokenKind::Arrow, IsographSemanticToken::Arrow)
        .map(|_| ())
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Arrow)))
        .map_err(|error| cursor.report_error(error))
}
```

`consume_fn_keyword` replaces `consume_loadable_keyword` and `name_or_braces`. `name_and_colon` and `token_of_kind` stay as they are.

```rust
// from crates/isograph_parser/src/selections.rs, after
/// Consumes nothing when the next word is the name of a field.
///
/// `fn => foo` and `fn(id: FooId)` are errors as a function and as a field, and
/// are read as functions.
fn consume_fn_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>> {
    let mut following = cursor
        .peek_kinds_after_next()
        .skip_while(|item| chunks_in(item, BracketKind::Angle).is_some());
    let next = following.next()?;
    match chunks_in(next, BracketKind::Parenthesis) {
        None => token_of_kind(next, NonBracketTokenKind::Arrow)?,
        Some(parameters) => following
            .next()
            .and_then(|item| token_of_kind(item, NonBracketTokenKind::Arrow))
            .or_else(|| {
                parameters
                    .iter()
                    .find_map(|chunk| name_and_colon(chunk.item.reference()))
            })?,
    }
    cursor
        .consume_keyword("fn", IsographSemanticToken::Keyword)
        .map(|location| LoadableKeyword.with_span(location))
}

/// The chunks of `item` when it is a group in brackets of `kind`.
fn chunks_in(item: &ChunkContentItem, kind: BracketKind) -> Option<&[WithSpan<Chunk>]> {
    match item {
        ChunkContentItem::Group(group) if group.opening.item.0 == kind => {
            group.children.item.0.as_slice().wrap_some()
        }
        _ => None,
    }
}
```

```rust
// from crates/isograph_parser/src/standalone.rs, after
pub enum DeclarationKeyword {
    Entity,
    Struct,
    Enum,
    Fn,
    Field,
}
```

`Expectation` gains `FunctionParameters`, which prints "the parameters of the function, like '()' or '(id: Number)'". `DECLARATION_KEYWORD` lists `fn` in the place of `loadable`.

The formatter needs no change. The tokens give `fn(n: Number) => foo(n)`, `fn<T>(n: T) => foo<T>(n)`, `fn() => {}` and, for a described parameter:

```iso
fn(
  size: Number
  "The width."
) => Avatar(size)
```

## Errors

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("A function in a selection set cannot declare type parameters.")]
    TypeParametersInSelectionSet,
```

`unused_parameter_errors` reports it for a `LoadableDeclaration` whose parent is `LoadableDeclarationParent::Selection`, at the location of the list. It reports `UnusedLoadableTypeParameter` for the other parent, as today.

These texts change:

```text
Undeclared variable `n` in `fn`.
`fn` declares `n` more than once.
`Root.page` expects `Number`, but `fn` declares `n` as `String`.
`fn` declarations do not accept the directive `@bad`.
A function needs a host expression to expose its plan. Declare it in an embedded iso call.
The built-in entity where an application starts. Each `fn` literal loads a field of `Root`.
Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.
```

## The editor

The hover on the keyword prints the function in the new form:

~~~text
```iso
fn(termNumber: TermNumber)
```

```ts
(termNumber: TermNumber) => ItemCleanupPair<Root__GalleryPage__output_type>
```

Each call constructs the selection. The caller runs the cleanup.
~~~

Completion offers the fields of the record after the `=>`. Today it offers them after `loadable` and after its parameters. Between the parts of a function and at the end of a literal, `completion_items` compares the caret with each of the `selection_starts`. The selection of a function always starts after its `=>`, so the text before the caret decides, and `selection_starts` is deleted.

```rust
// from crates/isograph_lsp/src/completion.rs, before
        IsographResolutionNode::LoadableDeclaration(loadable) => {
            selection_starts(loadable.inner).find(|start| start.dereference() == end)?;
            match loadable.parent.reference() {
```

```rust
// from crates/isograph_lsp/src/completion.rs, after
        IsographResolutionNode::LoadableDeclaration(loadable) if trimmed.ends_with("=>") => {
            match loadable.parent.reference() {
```

```rust
// from crates/isograph_lsp/src/completion.rs, before
        IsographResolutionNode::IsoLiteralSlot(literal) => {
            let IsoLiteralItem::Loadable(loadable) = literal.inner.item.item.reference() else {
                return None;
            };
            return selection_starts(loadable)
                .find(|start| start.dereference() == end)
                .map(|_| root_items(db, client));
        }
```

```rust
// from crates/isograph_lsp/src/completion.rs, after
        IsographResolutionNode::IsoLiteralSlot(literal)
            if matches!(literal.inner.item.item, IsoLiteralItem::Loadable(_))
                && trimmed.ends_with("=>") =>
        {
            return root_items(db, client).wrap_some();
        }
```

The other `LoadableDeclaration` and `IsoLiteralSlot` positions return `None`. The keyword has the semantic token `Keyword`, as today. The extensions for VS Code and Zed do not name the keywords, so they do not change.

## The plugins

The SWC plugin and the Babel plugin replace a literal that starts with `fn` with a reference to its generated file.

```rust
// from crates/swc_isograph_plugin/src/lib.rs, after
static LOADABLE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^fn\b").expect("LOADABLE_REGEX is a valid regex"));
```

```js
// from libs/isograph-babel-plugin/compileTag.js, after
const loadableRegex = /^\s*fn\b/;
```

The folder of a generated file is a hash of the text between the backticks, so each literal gets a new folder.

## Names

The names in Rust and TypeScript, such as `LoadableDeclaration`, `ReaderLoadable` and `executeLoadable`, and the folder `__isograph/loadables` stay.

## Steps

Each step is one PR and passes its tests without the next one. The parser reads both keywords from step 1 to step 6.

1. The parser reads `fn`. `parse_fn`, `consume_fn_keyword`, `require_arrow` and `DeclarationKeyword::Fn` are new. The compiler reports type parameters in a selection set.
2. Errors, hover and completion use `fn`.
3. The SWC plugin and the Babel plugin recognise `fn`.
4. The presidents demo uses `fn`.
5. The design docs and the page about the demo use `fn`.
6. The tests and fixtures use `fn`. This step is mechanical.
7. `loadable` is removed: `parse_loadable`, `consume_loadable_keyword`, `selection_starts`, `DeclarationKeyword::Loadable` and the word in both plugins. `variable_definitions` becomes a `Result`.
