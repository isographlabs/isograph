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

A function can declare type parameters, at the root and in a selection:

```iso
fn<T>(item: T) => keep<T>(item)

field<T> Array<T>.Lookup {
  get: fn<U>(key: U) => get<U>(key)
}
```

In `Lookup`, `get` has the type `<U>(key: U) => ItemCleanupPair<...>`. The types inside a function can name its type parameters, those of each function around it and those of the field.

## When `fn` is the keyword

A literal at the root starts with a keyword, so `fn` is always the keyword there. In a selection, `fn` is the keyword if and only if a `=>` follows it, directly or after type parameters and parentheses. Otherwise `fn` is the name of a field.

```text
fn() => avatar                the keyword
fn(id: UserId) => user(id)    the keyword
fn<T>(id: T) => user<T>(id)   the keyword
fn() => fn                    the keyword before the field fn
fn => avatar                  the keyword, and an error for the parentheses
fn                            the field fn
fn(id)                        the field fn with an argument
fn(id: UserId)                the field fn with a wrong argument
fn { a }                      the field fn with a set
fn: avatar                    the alias fn
```

`fn => avatar` reports "Expected the parameters of the function, like '()' or '(id: Number)', found arrow ('=>')." Hover, go-to-definition and completion work on `avatar`. `fn(id: UserId)` in a selection has the error that every field has for `id: UserId` in its arguments.

A function reports its first missing part and reads the parts after it. `fn` at the root has one error, for the parentheses, `fn()` and `fn(id: UserId)` have one, for the `=>`, and `fn() =>` has one, for the selection.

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

`consume_fn_keyword` replaces `consume_loadable_keyword`, `name_or_braces` and `name_and_colon`.

```rust
// from crates/isograph_parser/src/selections.rs, after
/// Consumes nothing when no `=>` follows, because `fn` is then the name of a
/// field.
fn consume_fn_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>> {
    let mut following = cursor.peek_kinds_after_next().peekable();
    following.next_if(|item| is_group(item, BracketKind::Angle));
    following.next_if(|item| is_group(item, BracketKind::Parenthesis));
    token_of_kind(following.next()?, NonBracketTokenKind::Arrow)?;
    cursor
        .consume_keyword("fn", IsographSemanticToken::Keyword)
        .map(|location| LoadableKeyword.with_span(location))
}

fn is_group(item: &ChunkContentItem, kind: BracketKind) -> bool {
    matches!(item, ChunkContentItem::Group(group) if group.opening.item.0 == kind)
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

## Type parameters of a function in a selection

The parser stores the type parameters of every function in `LoadableDeclaration::type_parameters`, and `ReaderLoadable` has the fields `type_parameters` and `parameter_types`. The form in a plan has an empty list and `()` there, so two functions that differ only in their types share a plan. No type changes, and generated plans do not change.

`Scope::type_parameters` holds the names that a type can use. Today only the root of a literal fills it. `validate_loadable` and `reader_loadable` add the type parameters of their function to the scope that they receive, and use the longer one for the parameters and the selection. The root passes an empty scope, so `loadable_errors` and `anonymous_field` no longer collect type parameters.

```rust
// from crates/isograph_compiler/src/validation.rs, after, at the start of validate_loadable
    let mut type_parameters = scope
        .type_parameters
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    parameters(loadable.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, &mut |error| {
            report(error, None);
        });
    });
    let scope = Scope {
        type_parameters: type_parameters.as_slice(),
        ..scope
    };
```

A type parameter that is already in scope is an error at the second declaration: "The type parameter `T` is declared more than once." Two functions side by side can both declare `U`. A type parameter that no type uses is an error: "The type parameter `U` is not used." Both errors exist today for a function at the root.

Go-to-definition, references, hover and rename ask which declaration a type names. The answer is the nearest one: the functions around the type from the inside out, and then the field.

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
/// The type parameters that a type in a selection at `parent` can name.
pub(crate) fn type_parameters_in_scope(
    parent: &SelectionItemParent<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = IndexSet::new();
    declarations_around_item(parent, &mut |declaration| {
        names.extend(declaration.type_parameters());
    });
    names
}
```

`declarations_around_item` replaces `field_of_item`. It passes each function around the item and then the field to a callback, instead of returning the field and passing the functions. `variable_for_path` and `type_parameter_for_path` take the first declaration that has the name.

`item_context` and `selection_context` return the record that a selection reads together with the declaration that the selection is in. The declaration is used only for its type parameters, and one declaration is not enough when functions nest. They return only the record, and the two functions that need the type parameters receive the path of the selection.

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, before
pub fn item_context<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'a>,
) -> DiagnosticResult<(SelectingDeclaration<'a>, SelectionParent)>

pub fn nested<TProfile: CompilationProfile>(
    self,
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: SelectingDeclaration<'_>,
    selection: &Selection,
) -> DiagnosticResult<SelectionParent>

pub fn selection_hover<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    context: (SelectingDeclaration<'_>, SelectionParent),
    selection: &Selection,
) -> Option<(&'db Selectable, Option<SelectionDetails>)>
```

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after
pub fn item_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
) -> DiagnosticResult<SelectionParent>

pub fn nested<TProfile: CompilationProfile>(
    self,
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> DiagnosticResult<SelectionParent>

pub fn selection_hover<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> Option<(&'db Selectable, Option<SelectionDetails>)>
```

`selection_context` becomes the body of `entity_for_selection_set_path`, which discarded the declaration. The hover on an alias needs the path of the field that the alias names, which can be inside a function:

```rust
// from crates/isograph_parser/src/selections.rs, after, in impl SelectionItem
    /// The path of `selected_field`, for an item at `parent`.
    pub fn selected_field_path<'a>(
        &'a self,
        parent: SelectionItemParent<'a>,
    ) -> Option<SelectionPath<'a>> {
        match self {
            Self::Field(field) => field.path(parent).wrap_some(),
            Self::Loadable(loadable) => {
                let path = loadable.path::<LoadableDeclarationParent<'_>>(
                    LoadableDeclarationParent::Selection(parent),
                );
                let selection = loadable.selection.as_ref().ok()?;
                selection
                    .item
                    .selected_field_path(SelectionItemParent::Loadable(path.to()))
            }
            Self::Variant(_) | Self::SelectionSet(_) => None,
        }
    }
```

Rename refuses a name that conflicts in the scope of the parameter. The scope of a type parameter is that of a variable of the same function, so renaming one of two functions' `U` changes that function only.

## Errors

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

Each step is one PR and passes its tests without the next one. The parser reads both keywords from step 1 to step 8.

1. The parser reads `fn`. `parse_fn`, `consume_fn_keyword`, `require_arrow` and `DeclarationKeyword::Fn` are new. In a selection, `consume_fn_keyword` does not skip type parameters yet, so `fn<U>(key: U) => foo` is a field with errors.
2. The type parameters in scope come from the path of a selection, and `item_context` returns only the record. Behavior-preserving refactor.
3. A function in a selection declares type parameters.
4. Errors, hover and completion use `fn`.
5. The SWC plugin and the Babel plugin recognise `fn`.
6. The presidents demo uses `fn`.
7. The design docs and the page about the demo use `fn`.
8. The tests and fixtures use `fn`. This step is mechanical.
9. `loadable` is removed: `parse_loadable`, `consume_loadable_keyword`, `selection_starts`, `DeclarationKeyword::Loadable` and the word in both plugins. `variable_definitions` becomes a `Result`.
