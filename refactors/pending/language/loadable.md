# The `loadable` keyword

`loadable` in front of a selection gives the parent a function instead of a value. The parent calls the function when it needs the value, for example on a click. A call constructs the selection on the record that the parent was read from, and returns the value and a cleanup.

```text
# implicitly named foo, returns () => ItemCleanupPair
loadable(id: FooId) foo(id)

# needs alias
foo: loadable(id: FooId) {
  foo(id)
  bar
}
```

The first property is `foo: (id: FooId) => ItemCleanupPair<the value of foo>`. The second is `foo: (id: FooId) => ItemCleanupPair<{ foo, bar }>`. The inner `foo` belongs to the inner selection set, so its name does not conflict with the outer alias.

[mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) defines record, selection and selection set. Upstream paths are in `isograph` at `262ee53df`.

## What the user writes and gets

- `loadable foo` is a function without parameters. It returns the value that `foo` has without `loadable`.
- `loadable foo { name }` returns the value that `foo { name }` has.
- `loadable match opt { Some => { name } None => {} }` returns the value that the `match` has, which is a tagged union.
- `details: loadable { foo bar }` returns `{ foo, bar }`, both read from the current record. The alias is required.
- `loadable(id: FooId, size: Size)` in front of any of these forms declares the function's parameters.

Each function returns an `ItemCleanupPair`, which is the pair of the value and its cleanup. If a field returns a `PromiseWrapper`, the value in the pair is that `PromiseWrapper`.

The parameters use the grammar of a field's parameters. A selection under the keyword can use them, at any depth, together with the field's parameters and the parameters of each enclosing `loadable`. These two literals differ in which call supplies `x`:

```text
loadable(x: X) foo { loadable bar(x) { name } }
loadable foo { loadable(x: X) bar(x) { name } }
```

An omitted argument is an error. A function closes over the enclosing variables that it uses:

```text
// from demos/presidents/src/application/pages/AllTermsPage.tsx
field Root.AllTermsPage(pageSize: PageSize) {
  loadable(after: Option<Cursor>) termsAfter(after, pageSize) {
    number
    Card
  }
}
```

`data.termsAfter(after)` calls `termsAfter` with `after` and with the `pageSize` of this execution of `AllTermsPage`.

The caller runs the cleanup of each call. The cleanup of the parent does not run it. Two calls construct twice, and a call shares no construction with the same field selected outside the function. The selections of one call share their dependencies as the selections of any one record do.

The compiler reports these errors. The first needs change 3, and the others need change 2:

- `details` is missing in `loadable { foo }`: "A `loadable` selection set needs an alias, like `details: loadable { name }`."
- `loadable as Some { name }`: "`loadable` cannot precede `as`. Write `loadable { as Some { name } }` with an alias." This follows open question 2.
- A parameter reuses the name of a variable in scope: "`Root.Page` declares `id` more than once." This follows open question 3.
- A parameter is not used: "The parameter `id` of `loadable` is not used." This follows open question 4.
- A directive on a selection is an error, as it is today.

The parser recognizes the keyword when a name or a selection set follows it, after optional parentheses. So `loadable`, `loadable(4)` and `loadable: foo` still use the name `loadable` for a field or an alias, as `as` and `match` do today. `loadable { name }` is always the keyword. Open question 5 covers a field with that name.

In the editor, the parameters have hover, go-to-definition, references and rename. Rename refuses a name that the literal declares twice, which it does today for every variable, so it refuses a name that two sibling loadables declare. Hover on the keyword says "Each call constructs the selection. The caller runs the cleanup."

## One mechanism

A loadable function is a record plan and the list of variables that the function closes over. The plan is an ordinary record plan, with one difference: its record is the current record instead of a record that a field points to. The four forms differ only in what the plan's selection set holds and in what the call returns:

- `loadable { foo bar }` plans the selection set `{ foo bar }` and returns the object that the plan reads.
- `loadable foo` plans the selection set `{ foo }` and returns the property `foo` of that object. `loadable foo { name }` and `loadable match foo` are the same case.

`loadable foo` and `x: loadable { foo }` therefore share one generated plan file.

Upstream also compiles a loadable selection to its own kind of step whose value is a function (`isograph/libs/isograph-react/src/core/reader.ts:144-159`, read at `read.ts:308`). Upstream's function takes an object of arguments and fetch options, and returns a stable ID and a factory (`reader.ts:171-183`). i2 has no store and no framework requests, so the function returns the pair directly. Upstream writes `@loadable` as a directive on a field and has no form for a selection set.

A selection under `loadable` does not count toward the rule that a field may not need its own value on the same record. It runs at the call, after the field has its value. This follows open question 6. A field can therefore select itself with other arguments:

```text
field Root.Results(after: Cursor, first: Number) {
  nextPage: loadable(next: Cursor) Results(next, first)
}
```

The variables inside a function are numbered with the parameters first, then the captured variables in the order of first use. With that numbering, `nextPage` reaches the plan that contains `nextPage`, so planning ends.

## What pagination needs

The paginated list of terms is the second use, after the fun fact. `AllTermsPage` above works for it, and nothing in this design prevents it:

- `termsAfter` is an ordinary field `to Term` that fetches one page. The value that a field gives its reader has the field's own structure, because `readerSelectionSet` builds it. So `termsAfter` can return `PromiseWrapper<{ edges, pageInfo }>`, where `edges` holds the selected fields of each `Term` and `pageInfo` passes through unselected.
- `data.termsAfter` has the type `(after: Option<Cursor>) => ItemCleanupPair<PromiseWrapper<{ edges, pageInfo }>>`. That is the type of the `load` parameter of `createRequests` in #1194, so the function can be passed directly. `createRequests` makes one call for each page and for each retry, and runs the cleanup of each call.
- `createRequests` starts the first request when it is called. If `AllTermsPage` calls it in its function, `AllTermsPage` must be `@disposable` and return the cleanup.
- `load` takes one argument, so a loadable with two parameters needs a wrapper such as `({ first, after }) => data.termsAfter(after, first)`.
- `useConnectionSpecPagination` in #1194 passes `{ first: number, after: string | null }`, which is not `Option<Cursor>`. The new pagination either wraps `data.termsAfter` or changes the arguments of that hook. `loadable` does not need to change for either.

I checked this in a scratch directory. The type of `data.termsAfter` passes `tsc` as the argument of `createRequests`, and the step of change 1 loads two pages through `createRequests` and disposes both. Pagination needs changes 1 and 2 only.

## Change 1: the runtime step

This change adds a step kind that no generated file uses until change 2. It ships with unit tests.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, before
type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep;
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | LoadableStep;

/**
 * Appends a function. Each call runs the steps of `nested` on the record that
 * this step runs on, and returns the value in a pair with a cleanup.
 *
 * The variables of `nested` are the first `parameterCount` arguments of the
 * call, then this plan's variables at the indexes in `captured`.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  /** `selectionSets` of this plan has exactly one entry. */
  readonly nested: () => NestedPlan;
  readonly parameterCount: number;
  readonly captured: ReadonlyArray<number>;
  /**
   * The property of the selection set's object that a call returns, or `null`
   * when a call returns the object.
   */
  readonly alias: SelectionName | null;
};
```

`runPlan` handles the step before it builds the input of a field, because this step has no `args` and no `data`.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, before
  for (const step of plan) {
    const input: FieldInput = {
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
  for (const step of plan) {
    if (step.kind === 'Loadable') {
      values.push(loadableFunction(step, variables, record));
      continue;
    }
    const input: FieldInput = {
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
function loadableFunction(
  step: LoadableStep,
  variables: Variables,
  record: unknown,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const captured = step.captured.map((index) => variables[index]);
  return (...parameters) => {
    const { steps, selectionSets } = step.nested();
    // An event handler passes its event to a function without parameters.
    const own = parameters.slice(0, step.parameterCount);
    const [values, dispose] = runPlan(steps, [...own, ...captured], record);
    const data = selectionSets[0]!(values) as {
      readonly [alias: SelectionName]: unknown;
    };
    return [step.alias === null ? data : data[step.alias], dispose];
  };
}
```

The step adds nothing to `cleanups`. `executeEntrypoint` does not change.

Tests in `libs/isograph-runtime/test/executionPlan.test.ts`:

- The step constructs nothing until the function is called.
- A call with an `alias` returns that property, and a call without one returns the object.
- A field in the function receives the record of the enclosing plan as `self`.
- A field in the function receives the parameters, then the captured variables, and an extra argument is ignored.
- Each of two calls constructs its own value, and the cleanup of one call leaves the other's value in place.
- The cleanup of the enclosing plan does not run the cleanup of a call.

## Change 2: `loadable` in front of a field, and the fun fact

This change makes `loadable` work in front of a field, with a selection set, with `match` and with parameters. It also adds the fun fact to the presidents demo. The parser, checks, planner, generator and editor ship together, because a parser that accepts `loadable` before the planner supports it would accept source that does not compile.

### Parser types

`Selection` gains one field.

```rust
// from crates/isograph_parser/src/selections.rs, before
    #[resolve_field]
    #[parent_variant(Selection)]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<SelectionNameWrapper>,
```

```rust
// from crates/isograph_parser/src/selections.rs, after, in struct Selection
    #[resolve_field]
    #[parent_variant(Selection)]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    pub loadable: Option<WithSpan<Loadable>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<SelectionNameWrapper>,
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The keyword `loadable` and the parameters after it.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Loadable(
    #[resolve_field]
    #[parent_variant(Loadable)]
    pub Option<WithSpan<VariableDeclarationList>>,
);

pub type LoadablePath<'a> = PositionResolutionPath<&'a Loadable, SelectionPath<'a>>;
```

A parameter list now has two possible parents. The field `variable_definitions` of `SelectableDeclaration` gains `#[parent_variant(SelectableDeclaration)]`.

```rust
// from crates/isograph_parser/src/variables.rs, before
#[resolve_position(parent_type = SelectableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclarationList(
```

```rust
// from crates/isograph_parser/src/variables.rs, after
#[resolve_position(parent_type = VariableDeclarationListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclarationList(
```

```rust
// from crates/isograph_parser/src/variables.rs, before
pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, SelectableDeclarationPath<'a>>;
```

```rust
// from crates/isograph_parser/src/variables.rs, after
#[derive(Debug)]
pub enum VariableDeclarationListParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Loadable(LoadablePath<'a>),
}

pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, VariableDeclarationListParent<'a>>;
```

`IsographResolutionNode` gains `Loadable(LoadablePath<'a>)`.

### Parsing

```rust
// from crates/isograph_parser/src/chunk_stream.rs, after, in impl ItemCursor
    /// The item after the next one and after one optional parenthesis group.
    pub(crate) fn peek_kind_after_parentheses(&mut self) -> Option<&'a ChunkContentItem> {
        let mut items = self.items.after_next().map(|item| item.item.reference());
        match items.next()? {
            ChunkContentItem::Group(group)
                if group.opening.item.0 == BracketKind::Parenthesis =>
            {
                items.next()
            }
            item => item.wrap_some(),
        }
    }
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// `None` when `loadable` names a field, as in `{ loadable }`.
fn consume_loadable(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<Loadable>> {
    let ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Identifier)) =
        cursor.peek_kind_after_parentheses()?
    else {
        return None;
    };
    cursor
        .spanning(|cursor| {
            cursor
                .consume_keyword("loadable", IsographSemanticToken::Keyword)
                .ok_or_else(|| cursor.expected(Expectation::Keyword("loadable")))?;
            Loadable(consume_variable_declaration_list(cursor)).wrap_ok()
        })
        .ok()
}
```

`parse_selection` calls `consume_loadable` between the alias and the computation of `before_name`, so `loadable match opt` recomputes what follows `match`.

```rust
// from crates/isograph_parser/src/selections.rs, after, before `let before_name`
    let loadable = consume_loadable(cursor);
```

```rust
// from crates/isograph_parser/src/selections.rs, after, at the start of the `as` branch
        if let Some(loadable) = loadable {
            cursor.report_error(AstError::LoadableVariant.with_span(loadable.location));
        }
```

The rest of the `as` branch does not change, so the editor keeps the variant and its selections. The final `Selection { ... }` literal gains `loadable`.

```rust
// from crates/isograph_parser/src/parse_error.rs, after, in enum AstError
    #[error("`loadable` cannot precede `as`.")]
    LoadableVariant,
```

### Formatting

The formatter prints `loadable(id: FooId) foo(id)` and `foo: loadable(id: FooId) {`. Today a keyword puts a space before the parenthesis, and a closing parenthesis puts none before a name. A period directly after a closing bracket, as in `Option<Number>.Some(5)`, stays tight, so the period gets its own layout.

```rust
// from crates/isograph_parser/src/layout.rs, before
        (Open(_), _) | (_, Close | Open(Group::Inline)) => Gap::Inline(""),
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded)) => Gap::Inline(" "),
        _ => Gap::Inline(""),
```

```rust
// from crates/isograph_parser/src/layout.rs, after
        (Open(_), _) | (_, Close | Open(Group::Inline)) | (Spaced, Open(Group::Compact)) => {
            Gap::Inline("")
        }
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded))
        | (Close, Plain) => Gap::Inline(" "),
        _ => Gap::Inline(""),
```

`Layout` gains the variant `Tight`, which has no space on either side unless its neighbor asks for one. `RecordedToken::new` moves `Token::Period` from the `Layout::Plain` arm to `Token::Period => Layout::Tight`.

### Variables in scope

`variable_for_path` serves hover, go-to-definition, references and rename. It now looks at each enclosing `loadable` before the field.

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, before
        VariableNameWrapperParent::Usage(parent) => {
            field_variable(field_of_value(parent)?, path.inner.0)
        }
    }
}

fn field_variable(
    field: &SelectableDeclaration,
    name: VariableName,
) -> Option<&VariableDeclaration> {
    let list = field.variable_definitions.as_ref()?;
    items_that_parsed(list.item.0.reference())
        .map(|variable| variable.item.reference())
        .find(|variable| variable.name.item.0 == name)
}
```

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
        VariableNameWrapperParent::Usage(parent) => {
            variable_in_arguments(arguments_of_value(parent), path.inner.0)
        }
    }
}

fn variable_in_list(
    list: Option<&WithSpan<VariableDeclarationList>>,
    name: VariableName,
) -> Option<&VariableDeclaration> {
    items_that_parsed(list?.item.0.reference())
        .map(|variable| variable.item.reference())
        .find(|variable| variable.name.item.0 == name)
}

fn variable_in_arguments<'a>(
    parent: &ArgumentListParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    match parent {
        ArgumentListParent::Selection(selection) => variable_in_selection(selection, name),
        ArgumentListParent::IsographFieldDirective(directive) => {
            match directive.parent.parent.reference() {
                IsographFieldDirectiveListParent::SelectableDeclaration(field) => {
                    variable_in_list(field.inner.variable_definitions.as_ref(), name)
                }
                IsographFieldDirectiveListParent::VariantSelection(selection) => {
                    variable_in_set(selection.parent.parent.parent.reference(), name)
                }
                IsographFieldDirectiveListParent::Selection(selection) => {
                    variable_in_selection(selection, name)
                }
                IsographFieldDirectiveListParent::EntityDeclaration(_)
                | IsographFieldDirectiveListParent::EntrypointDeclaration(_) => None,
            }
        }
    }
}

fn variable_in_selection<'a>(
    selection: &SelectionPath<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    let loadable = selection.inner.loadable.as_ref();
    variable_in_list(loadable.and_then(|loadable| loadable.item.0.as_ref()), name)
        .or_else(|| variable_in_set(selection.parent.parent.parent.reference(), name))
}

fn variable_in_set<'a>(
    parent: &SelectionSetParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    match parent {
        SelectionSetParent::SelectableDeclaration(field) => {
            variable_in_list(field.inner.variable_definitions.as_ref(), name)
        }
        SelectionSetParent::Selection(body) => variable_in_body(body, name),
        SelectionSetParent::VariantSelection(variant) => {
            variable_in_set(variant.parent.parent.parent.reference(), name)
        }
    }
}

fn variable_in_body<'a>(
    parent: &SelectionBodyParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    match parent {
        SelectionBodyParent::Field(selection) => variable_in_selection(selection, name),
        SelectionBodyParent::MatchArm(arm) => {
            variable_in_body(arm.parent.parent.parent.reference(), name)
        }
    }
}
```

`field_of_value` walks from a value to its argument list and then to the field. The first half becomes a function that both lookups call.

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
fn field_of_value<'a>(parent: &NonConstantValueParent<'a>) -> Option<&'a SelectableDeclaration> {
    field_of_arguments(arguments_of_value(parent))
}

fn arguments_of_value<'p, 'a>(
    parent: &'p NonConstantValueParent<'a>,
) -> &'p ArgumentListParent<'a> {
    match parent {
        NonConstantValueParent::List(item) => {
            arguments_of_value(item.parent.parent.parent.reference())
        }
        NonConstantValueParent::ObjectEntry(entry) => {
            arguments_of_value(entry.parent.parent.parent.parent.reference())
        }
        NonConstantValueParent::Payload(item) => match item.parent.parent.parent.reference() {
            WrappedValueParent::Entity(value) => arguments_of_value(value.parent.reference()),
            WrappedValueParent::Variant(value) => arguments_of_value(value.parent.reference()),
        },
        NonConstantValueParent::Argument(argument) => argument.parent.parent.parent.reference(),
    }
}
```

A parameter's type can name a type parameter of the field.

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, before
        TypeAnnotationParent::VariableDeclaration(variable) => {
            field_type_parameter(variable.parent.parent.parent.inner, name)
        }
```

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
        TypeAnnotationParent::VariableDeclaration(variable) => {
            let field = match variable.parent.parent.parent.reference() {
                VariableDeclarationListParent::SelectableDeclaration(field) => field.inner,
                VariableDeclarationListParent::Loadable(loadable) => {
                    enclosing_field(loadable.parent.parent.parent.parent.reference())
                }
            };
            field_type_parameter(field, name)
        }
```

### Checks

`loadable_variables` checks a parameter list and returns the variables in scope under the keyword. Validation calls it to report errors, and the reader selection set calls it to resolve arguments.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// The variables of `scope`, then the parameters of `loadable`. `None` when
/// the variables of `scope` are unknown or a parameter did not parse.
pub(crate) fn loadable_variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    loadable: &Loadable,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<ArgumentDefinition>> {
    let mut variables = scope.variables.unwrap_or_default().to_vec();
    let slots = loadable.0.iter().flat_map(|list| list.item.0.iter());
    slots
        .clone()
        .filter_map(|slot| slot.item.as_ref().ok())
        .for_each(|slot| {
            let parameter = slot.item.item.reference();
            let name = parameter.name;
            let _ = resolve_field_type(
                db,
                client,
                scope.type_parameters,
                parameter.type_.reference(),
                scope.parse_errors,
                report,
            );
            if let Some(error) = variable_name_error(name.item.0) {
                report(error.with_span(name.location));
            }
            if variables.iter().any(|known| known.name == name.item.0) {
                let duplicate = DuplicateArgumentDefinition {
                    field: scope.field,
                    variable: name.item.0,
                };
                report(
                    ValidationError::DuplicateArgumentDefinition(duplicate)
                        .with_span(name.location),
                );
                return;
            }
            variables.push(ArgumentDefinition {
                name: name.item.0,
                type_: parameter_type(
                    db,
                    client,
                    scope.type_parameters,
                    slot,
                    scope.parse_errors,
                ),
            });
        });
    scope.variables?;
    slots
        .into_iter()
        .all(|slot| slot.item.is_ok())
        .to_option()
        .map(|()| variables)
}
```

`validate_selection_set` replaces the scope for the selection and everything under it.

```rust
// from crates/isograph_compiler/src/validation.rs, after, before the call of resolve_selection
        let variables = selection.loadable.as_ref().map(|loadable| {
            loadable_variables(db, client, scope, loadable.item.reference(), &mut |error| {
                report(site.diagnostic(error));
            })
        });
        let scope = variables.as_ref().map_or(scope, |variables| Scope {
            variables: variables.as_deref(),
            ..scope
        });
```

`check_arguments` does not change. A variable that is not in scope, a missing argument and a type mismatch give today's errors.

`selection_syntax_errors` reports an unused parameter. It declares `let mut parameters = Vec::new();` and `let mut used = HashSet::new();` before its walk, and gains one arm and a loop after the walk.

```rust
// from crates/isograph_compiler/src/validation.rs, after, in selection_syntax_errors
        Node::VariableNameWrapper(name) => match name.parent.reference() {
            VariableNameWrapperParent::Declaration(variable) => {
                if let VariableDeclarationListParent::Loadable(_) =
                    variable.parent.parent.parent.reference()
                {
                    parameters.push(variable.inner.name);
                }
            }
            VariableNameWrapperParent::Usage(_) => {
                used.extend(variable_for_path(name.reference()).map(|found| found.name.location));
            }
        },
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, at the end of selection_syntax_errors
    parameters
        .into_iter()
        .filter(|parameter| !used.contains(parameter.location.reference()))
        .for_each(|parameter| {
            report(
                ValidationError::UnusedLoadableParameter(parameter.item.0)
                    .with_span(parameter.location),
            );
        });
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("The parameter `{0}` of `loadable` is not used.")]
    UnusedLoadableParameter(VariableName),
```

### The reader selection set

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(ReaderSelection<TVariable, TTypeArguments>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(ReaderSelection<TVariable, TTypeArguments>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
}

/// A function that constructs `selection` on the record it is selected on.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<IsoType>> {
    /// The variables of `selection` that the function's parameters bind, in
    /// order.
    pub parameters: Vec<TVariable>,
    /// One type for each parameter. Plans hold `()`.
    pub parameter_types: TTypeArguments,
    /// The variables of the enclosing scope that `selection` uses, in the order
    /// of first use.
    pub captured: Vec<TVariable>,
    pub selection: ReaderSelection<TVariable, TTypeArguments>,
    /// The outer entity of the record.
    pub entity: Option<EntityName>,
}
```

`Loadable` is the last variant, so the order of existing items, and with it every existing generated file, stays the same.

`reader_selection_set` builds the new item.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
                    SelectionItem::Field(field) => ReaderSelectionItem::Field(reader_selection(
                        db, client, scope, parent, field,
                    )?),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
                    SelectionItem::Field(field) => match field.loadable.as_ref() {
                        None => ReaderSelectionItem::Field(reader_selection(
                            db, client, scope, parent, field,
                        )?),
                        Some(loadable) => {
                            let loadable = loadable.item.reference();
                            ReaderSelectionItem::Loadable(reader_loadable(
                                db, client, scope, parent, loadable, field,
                            )?)
                        }
                    },
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
fn reader_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: &IsoType,
    loadable: &Loadable,
    selection: &Selection,
) -> DiagnosticResult<ReaderLoadable<VariableName>> {
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(scope.field).to_string(), None);
    let mut problem = None;
    let variables = loadable_variables(db, client, scope, loadable, &mut |error| {
        problem.get_or_insert(error.item);
    });
    if let Some(problem) = problem {
        return Diagnostic::new(problem.to_string(), None).wrap_err();
    }
    let variables = variables.ok_or_else(unchecked)?;
    let (parameters, parameter_types) = variables
        .iter()
        .skip(scope.variables.map_or(0, <[_]>::len))
        .map(|parameter| {
            let type_ = parameter.type_.clone().map_err(|_| unchecked())?;
            (parameter.name, type_).wrap_ok()
        })
        .collect::<DiagnosticResult<(Vec<_>, Vec<_>)>>()?;
    let scope = Scope {
        variables: variables.as_slice().wrap_some(),
        ..scope
    };
    let selection = reader_selection(db, client, scope, parent, selection)?;
    let mut used = IndexSet::new();
    push_used_by_selection(selection.reference(), &mut used);
    ReaderLoadable {
        captured: used
            .into_iter()
            .filter(|name| !parameters.contains(name))
            .collect(),
        parameters,
        parameter_types,
        selection,
        entity: parent.entity_name(),
    }
    .wrap_ok()
}

fn push_used_by_set(
    set: &ReaderSelectionSet<VariableName>,
    used: &mut IndexSet<VariableName>,
) {
    set.0.values().for_each(|item| match item {
        ReaderSelectionItem::Field(selection) => push_used_by_selection(selection, used),
        ReaderSelectionItem::Variant(variant) => {
            push_used_by_set(variant.selection_set.selections.reference(), used);
        }
        ReaderSelectionItem::Loadable(loadable) => {
            used.extend(loadable.captured.iter().copied());
        }
    });
}

fn push_used_by_selection(
    selection: &ReaderSelection<VariableName>,
    used: &mut IndexSet<VariableName>,
) {
    selection.arguments.iter().for_each(|argument| {
        for_each_variable(argument, &mut |name| {
            used.insert(name.dereference());
        });
    });
    if let Some(Ok(nested)) = selection.selection_set.as_ref() {
        push_used_by_body(nested, used);
    }
}

fn push_used_by_body(
    body: &NestedSelectionSet<VariableName>,
    used: &mut IndexSet<VariableName>,
) {
    match body {
        ReaderBody::Fields(fields) => push_used_by_set(fields.selections.reference(), used),
        ReaderBody::Match(matched) => matched
            .arms
            .values()
            .flatten()
            .for_each(|payload| push_used_by_body(payload, used)),
    }
}

fn for_each_variable<TVariable>(
    value: &ArgumentValue<TVariable>,
    visit: &mut impl FnMut(&TVariable),
) {
    match value {
        ArgumentValue::Variable(variable) => visit(variable),
        ArgumentValue::String(_) | ArgumentValue::Number(_) | ArgumentValue::Boolean(_) => {}
        ArgumentValue::Object(record) => record
            .entries
            .values()
            .for_each(|entry| for_each_variable(entry, visit)),
        ArgumentValue::List(items) => {
            items.iter().for_each(|item| for_each_variable(item, visit));
        }
        ArgumentValue::Wrapper(wrapper) => for_each_variable(wrapper.payload.reference(), visit),
        ArgumentValue::Variant(variant) => variant
            .payload
            .iter()
            .for_each(|payload| for_each_variable(payload, visit)),
    }
}
```

### The plan

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    Loadable(LoadableStep),
}

/// A step whose value is a function. The plan of `nested` runs on the record
/// of this step. Its variables are the function's parameters, then `captured`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    /// The key has one nested selection set, which holds one selection.
    pub nested: RecordPlanKey,
    pub parameter_count: usize,
    pub captured: Vec<PlanVariable>,
    /// The alias of that selection. A call returns its value.
    pub alias: SelectionName,
}
```

`compose_loadable` replaces the variables of the reader with the numbering of the function. `compose_selection_set` calls it for `ReaderSelectionItem::Loadable`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn compose_loadable(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    loadable: &ReaderLoadable<VariableName>,
) -> ReaderLoadable<PlanVariable, ()> {
    let parameters = (0..loadable.parameters.len())
        .map(PlanVariable)
        .collect::<Vec<_>>();
    let mut captured = IndexSet::new();
    let captured_values = loadable
        .captured
        .iter()
        .filter_map(|name| received.get_key_value(name))
        .map(|(name, value)| {
            let inside = map_variables(value.dereference(), &mut |outer| {
                let (index, _) = captured.insert_full(outer.dereference());
                ArgumentValue::Variable(PlanVariable(parameters.len() + index))
            });
            (name.dereference(), inside)
        })
        .collect::<Vec<_>>();
    let parameter_values = parameters
        .iter()
        .copied()
        .map(ArgumentValue::Variable)
        .collect::<Vec<_>>();
    let received = loadable
        .parameters
        .iter()
        .copied()
        .zip(parameter_values.iter())
        .chain(captured_values.iter().map(|(name, value)| (name.dereference(), value)))
        .collect::<BTreeMap<_, _>>();
    ReaderLoadable {
        parameter_types: (),
        selection: compose_selection(received.reference(), loadable.selection.reference()),
        entity: loadable.entity,
        captured: captured.into_iter().collect(),
        parameters,
    }
}
```

`map_variables` is the body of `compose_value` with the `Variable` arm passed in. `compose_value` calls it and keeps its existing `expect`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn compose_value(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    value: &ArgumentValue<VariableName>,
) -> ArgumentValue<PlanVariable> {
    map_variables(value, &mut |name| {
        received
            .get(name)
            .expect("check_value accepts only declared variables and each has a received value")
            .dereference()
            .clone()
    })
}

fn map_variables<TFrom, TTo>(
    value: &ArgumentValue<TFrom>,
    map: &mut impl FnMut(&TFrom) -> ArgumentValue<TTo>,
) -> ArgumentValue<TTo> {
    match value {
        ArgumentValue::Variable(variable) => map(variable),
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Number(number) => ArgumentValue::Number(number.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record
                .entries
                .iter()
                .map(|(key, entry)| (key.dereference(), map_variables(entry, map)))
                .collect(),
        }),
        ArgumentValue::List(items) => {
            ArgumentValue::List(items.iter().map(|item| map_variables(item, map)).collect())
        }
        ArgumentValue::Wrapper(wrapper) => ArgumentValue::Wrapper(
            WrapperArgumentValue {
                entity: wrapper.entity,
                declared_payload: wrapper.declared_payload.clone(),
                payload: map_variables(wrapper.payload.reference(), map),
            }
            .boxed(),
        ),
        ArgumentValue::Variant(variant) => ArgumentValue::Variant(
            VariantArgumentValue {
                entity: variant.entity,
                variant: variant.variant,
                payload: variant
                    .payload
                    .as_ref()
                    .map(|payload| map_variables(payload, map)),
            }
            .boxed(),
        ),
    }
}
```

A loadable step reads only the record and the variables, so it precedes every field step that could read its function. Equal loadables on one record share a step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
/// Variants depend only on the input record, so they precede every field
/// that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    variants: BTreeMap<VariantKey, BTreeSet<NestedSelections<'db>>>,
    fields: IndexMap<StepKey<'db>, StepField<'db>>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Variants and loadables do not depend on another step, so they precede
/// every field that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    variants: BTreeMap<VariantKey, BTreeSet<NestedSelections<'db>>>,
    loadables: BTreeSet<&'db ReaderLoadable<PlanVariable, ()>>,
    fields: IndexMap<StepKey<'db>, StepField<'db>>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in the match of insert_selection_set
            ReaderSelectionItem::Loadable(loadable) => {
                step_order.loadables.insert(loadable);
                return ().wrap_ok();
            }
```

`insert_selection_set` does not enter the selection. `nested_record_plan` plans the selection from its `RecordPlanKey` with an empty `entered`, so the check for a field that selects itself starts over inside the function. That check still reports a cycle that lies wholly inside one function.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in steps, between variants and fields
    steps.extend(step_order.loadables.into_iter().map(|loadable| {
        positions.push(ReaderItem::Loadable(loadable));
        PlanStep::Loadable(loadable_step(db, loadable))
    }));
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn loadable_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    loadable: &ReaderLoadable<PlanVariable, ()>,
) -> LoadableStep {
    let alias = loadable.selection.name.selectable.unchecked_conversion();
    let item = ReaderSelectionItem::Field(loadable.selection.clone());
    let set = ReaderSelectionSet(BTreeMap::from([(alias, item)]));
    LoadableStep {
        nested: RecordPlanKey {
            entity: loadable.entity,
            nested_selection_sets: RecordPlanReader::Fields(pico::intern_ref(
                db,
                set.reference(),
            ))
            .wrap_vec(),
        },
        parameter_count: loadable.parameters.len(),
        captured: loadable.captured.clone(),
        alias,
    }
}
```

The remaining matches in this file gain these arms:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in enum ReaderItem
    Loadable(&'db ReaderLoadable<PlanVariable, ()>),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in reader_fields
            ReaderSelectionItem::Loadable(loadable) => ReaderItem::Loadable(loadable),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in ValuePositions::position
            ReaderItem::Field((_, None)) | ReaderItem::Variant(_) | ReaderItem::Loadable(_) => {
                self.0[item]
            }
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in ExecutionPlan::nested_keys
            PlanStep::Loadable(loadable) => loadable.nested.reference().wrap_some(),
```

### Recursion with a growing argument

`field Root.a(x: X) { loadable a(Wrap(x)) }` would create plans without end, as it does without `loadable`, so `growing_argument_check` reads the selections under a loadable too. A variable that a loadable declares is a new variable in each function and does not grow. `declared` holds those names.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// `parents` holds the enclosing selection aliases, outermost first.
/// `declared` holds the parameters of the enclosing loadables.
fn push_field_selections(
    field: SelectableKey,
    parents: &mut Vec<SelectionStep>,
    declared: &mut Vec<VariableName>,
    selection_set: &ReaderSelectionSet<VariableName>,
    selections: &mut Vec<FieldSelection>,
) {
    selection_set.0.iter().for_each(|(alias, item)| {
        let alias = alias.dereference();
        match item {
            ReaderSelectionItem::Variant(variant) => {
                let nested = variant.selection_set.selections.reference();
                parents.push(SelectionStep::Alias(alias));
                push_field_selections(field, parents, declared, nested, selections);
                parents.pop();
            }
            ReaderSelectionItem::Field(selection) => {
                push_selection(field, parents, declared, alias, selection, selections);
            }
            ReaderSelectionItem::Loadable(loadable) => {
                let enclosing = declared.len();
                declared.extend(loadable.parameters.iter().copied());
                let selection = loadable.selection.reference();
                push_selection(field, parents, declared, alias, selection, selections);
                declared.truncate(enclosing);
            }
        }
    });
}

fn push_selection(
    field: SelectableKey,
    parents: &mut Vec<SelectionStep>,
    declared: &mut Vec<VariableName>,
    alias: SelectionName,
    selection: &ReaderSelection<VariableName>,
    selections: &mut Vec<FieldSelection>,
) {
    selections.push(field_selection(field, parents, declared, alias, selection));
    if let Some(nested) = selection.nested_for_plan() {
        parents.push(SelectionStep::Alias(alias));
        push_nested_selections(field, parents, declared, nested.as_ref(), selections);
        parents.pop();
    }
}
```

`push_nested_selections` passes `declared: &mut Vec<VariableName>` through. `field_selection`, `wrapped_variable` and `first_variable_at` pass `declared: &[VariableName]` through, and `first_variable_at` skips those names:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
        ArgumentValue::Variable(name) => VariableAt {
            variable: name.dereference(),
            steps: Vec::new(),
        }
        .wrap_some(),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
        ArgumentValue::Variable(name) if declared.contains(name) => None,
        ArgumentValue::Variable(name) => VariableAt {
            variable: name.dereference(),
            steps: Vec::new(),
        }
        .wrap_some(),
```

### Generated files

`TypeScriptType::Function` already prints a function type. The parameter type of `Root.AllTermsPage` becomes:

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Root__termsAfter__read } from '../../../Root/fields/termsAfter/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Cursor, Option, Root } from '../../../types';
import type { Root__AllTermsPage__parameters } from './parameters_type';

export type Root__AllTermsPage__param = {
  readonly data: {
    readonly termsAfter: (after: Option<Cursor>) => ItemCleanupPair<
      ReturnType<
        typeof Root__termsAfter__read<{
          readonly Card: Term__Card__output_type;
          readonly number: ReturnType<typeof Term__number__no_selection_set>;
        }>
      >
    >;
  };
  readonly parameters: Root__AllTermsPage__parameters;
  readonly self: Root;
};
```

The entrypoint's plan holds this step. The hashes here are examples.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
    {
      kind: 'Loadable',
      nested: Root__record_plan__0123456789abcdef,
      parameterCount: 1,
      captured: [0],
      alias: 'termsAfter' as SelectionName,
    },
```

`Root/record_plans/0123456789abcdef.ts` calls `termsAfter` with variable 0, which is `after`, and variable 1, which is the captured `pageSize`:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__termsAfter__resolver,
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
        {
          kind: 'Variable',
          index: 1,
        },
      ],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__fedcba9876543210,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'termsAfter' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
```

The generator changes are one arm in each of three matches.

```rust
// from crates/typescript_artifacts/src/param_type.rs, after, in object_type
                    ReaderSelectionItem::Loadable(loadable) => {
                        loadable_type(db, client, owner, loadable, imports)?
                    }
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
/// `(<parameters>) => ItemCleanupPair<value>`
fn loadable_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: SelectableKey,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let value = selected_type(db, client, owner, loadable.selection.reference(), imports)?;
    let params = loadable
        .parameters
        .iter()
        .zip(loadable.parameter_types.iter())
        .map(|(name, ty)| {
            TypedName {
                name: Identifier::escape_reserved(name.lookup())?,
                type_: imports.iso_type(owner, ty)?,
            }
            .wrap_ok()
        })
        .collect::<Result<Vec<_>, IdentifierError>>()?;
    TypeScriptType::Function(
        FunctionType {
            type_params: Vec::new(),
            params,
            return_type: imports.item_cleanup_pair(value)?,
        }
        .boxed(),
    )
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after, in plan_expression
            PlanStep::Loadable(loadable) => loadable_step_expression(db, loadable, imports),
```

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
fn loadable_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &LoadableStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let captured = step
        .captured
        .iter()
        .map(|variable| Expression::Number(variable.0))
        .collect();
    let alias = selection_name_expression(step.alias, imports)?;
    let nested = imports.record_plan(record_plan_file(db, step.nested.reference()))?;
    Expression::Object(vec![
        property("kind", Expression::String("Loadable".to_owned()))?,
        property("nested", nested)?,
        property("parameterCount", Expression::Number(step.parameter_count))?,
        property("captured", Expression::Array(captured))?,
        property("alias", alias)?,
    ])
    .wrap_ok()
}

/// `'<alias>' as SelectionName`
fn selection_name_expression(
    alias: SelectionName,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::As(
        AsExpression {
            expression: Expression::String(alias.lookup().to_owned()),
            type_: imports.runtime_type(RuntimeTypeName::SelectionName)?,
        }
        .boxed(),
    )
    .wrap_ok()
}
```

`selection_set_expression` calls `selection_name_expression` for its `alias` property in place of the same expression inline.

The text that names a record plan file must differ for two different keys, so it includes the parameter count and the captured variables. `push_selection_text` is the existing code of the `Field` arm after the alias, moved to a function.

```rust
// from crates/typescript_artifacts/src/names.rs, after, in push_selection_set_text
            ReaderSelectionItem::Loadable(loadable) => {
                text.push_str(alias.lookup());
                text.push_str(":loadable>");
                text.push_str(record_directory(loadable.entity));
                text.push_str(format!(" {}(", loadable.parameters.len()).as_str());
                push_separated(text, loadable.captured.iter(), |text, variable| {
                    text.push('$');
                    text.push_str(variable.0.to_string().as_str());
                });
                text.push(')');
                push_selection_text(text, loadable.selection.reference());
            }
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
fn push_selection_text(text: &mut String, selection: &ReaderSelection<PlanVariable, ()>) {
    let key = selection.name;
    let name = format!("{}.{}{}", key.entity(), key.selectable, parent_suffix(key));
    text.push_str(name.as_str());
    if !selection.arguments.is_empty() {
        text.push('(');
        push_separated(text, selection.arguments.iter(), push_argument_value_text);
        text.push(')');
    }
    match selection.selection_set.as_ref() {
        Some(Ok(nested)) => push_nested_text(text, nested),
        Some(Err(_)) => text.push('!'),
        None => {}
    }
}
```

The function of a field that selects itself through a loadable needs the return type annotation that [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#selectionset) describes, because its parameter type names its own output type.

### Editor

In `hover.rs`, `IsographResolutionNode::Loadable(_)` returns the sentence quoted above. In `completion.rs` and `entity_or_selectable.rs`, it returns `None`. The other editor features follow from `variable_for_path`.

### The fun fact in the presidents demo

The Gallery shows a button under the nameplate. The user sees:

- Before the click, the button "Reveal fun fact". Nothing is requested.
- After the click, "Loading…" and a button "Hide fun fact". The log shows the construction of `funFact` and the start of its request.
- When the response arrives, the fact and "Hide fun fact".
- If the request fails, "The fun fact did not load." with the buttons "Try again" and "Hide fun fact". "Try again" calls the function again. One request in ten fails so that the demo shows this state.

"Hide fun fact" runs the cleanup of the call and shows the first button again. If the user moves to another president or another page, the component unmounts and React runs the same cleanup. In both cases the cleanup cancels a request that is still in flight, and the log shows "request cancelled". A later click requests the fact again.

The data field:

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const funFact = iso(`
  field President.funFact @disposable
  "Each construction sends its own request."
`)(({ self }) => {
  const subject = `President(${self.name}).funFact`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchFunFact(self.id);
  return [
    wrapper,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
```

`data.funFact` in the component has the type `() => ItemCleanupPair<PromiseWrapper<string>>`. `loadable funFact` has no selection set, and `funFact` has no `to`, so the value in the pair is the `PromiseWrapper` that the field returns.

The component holds the pair of the current call in state. The effect returns the pair's cleanup, so React runs it when another pair or `null` replaces the pair, and on unmount. `App` holds a page's pair in the same way. No new hook is needed, and open question 8 covers whether to add one.

```tsx
// from demos/presidents/src/application/components/FunFact.tsx, after
import { getPromiseState, type PromiseWrapper } from '@isograph/runtime';
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const FunFact = iso(`
  field President.FunFact
  "The request starts at the click."
  {
    loadable funFact
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).FunFact`);
  return function FunFactComponent() {
    const [loaded, setLoaded] = useState<ReturnType<
      typeof data.funFact
    > | null>(null);

    // Runs the cleanup of a call when another call or null replaces it, and
    // on unmount.
    useEffect(() => loaded?.[1], [loaded]);

    if (loaded == null) {
      return (
        <div className="fun-fact">
          <button
            type="button"
            className="step"
            onClick={() => setLoaded(data.funFact())}
          >
            Reveal fun fact
          </button>
        </div>
      );
    }
    return (
      <div className="fun-fact">
        <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
          <LoadedFunFact
            wrapper={loaded[0]}
            onTryAgain={() => setLoaded(data.funFact())}
          />
        </Suspense>
        <button type="button" className="step" onClick={() => setLoaded(null)}>
          Hide fun fact
        </button>
      </div>
    );
  };
});

function LoadedFunFact({
  wrapper,
  onTryAgain,
}: {
  readonly wrapper: PromiseWrapper<string>;
  readonly onTryAgain: () => void;
}) {
  const state = getPromiseState(wrapper);
  switch (state.kind) {
    case 'Pending':
      throw state.promise;
    case 'Ok':
      return <p>{state.value}</p>;
    case 'Err':
      return (
        <>
          <p>The fun fact did not load.</p>
          <button type="button" className="step" onClick={onTryAgain}>
            Try again
          </button>
        </>
      );
  }
}
```

`ReadPromiseWrapper` throws the error of a failed request, which would need an error boundary. `LoadedFunFact` reads the state with `getPromiseState` instead. It throws the promise while the request is pending, so the Suspense boundary shows "Loading…" and renders again when the promise resolves or rejects.

`GalleryPage` selects `FunFact` inside `president { ... }` of its `term`, and renders it after the nameplate.

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx, before
        president {
          TabTitle
          ZoomablePortrait
        }
```

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx, after
        president {
          FunFact
          TabTitle
          ZoomablePortrait
        }
```

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, before
                      <term.Nameplate />
```

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, after
                      <term.Nameplate />
                      <term.president.FunFact />
```

```css
/* from demos/presidents/src/styles.css, after */
.fun-fact {
  display: grid;
  justify-items: center;
  gap: 0.6rem;
  max-width: 28rem;
  margin: 0.9rem auto 0;
  text-align: center;
}

.fun-fact p {
  margin: 0;
  font-style: italic;
}
```

`.fun-fact-pending` joins the selector lists of the `waiting` animation and of its `prefers-reduced-motion` rule.

The fake endpoint answers by the president's ID, so both terms of Grover Cleveland have the same fact.

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, after
export function fetchFunFact(id: PresidentId) {
  const url = `/fun-fact?${new URLSearchParams({ id })}`;
  return request(url, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The fun fact request failed.');
    const funFact = funFacts.get(id);
    if (funFact == null) throw new Error(`No fun fact for ${id}.`);
    return funFact;
  });
}

const funFacts: ReadonlyMap<string, string> = new Map([
  [
    'George Washington',
    'George Washington is the only president whom the electors chose unanimously.',
  ],
  [
    'John Adams',
    'John Adams was the first president to live in the White House.',
  ],
  [
    'Thomas Jefferson',
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  ],
  [
    'James Madison',
    'James Madison, at five feet four inches, was the shortest president.',
  ],
  [
    'James Monroe',
    'James Monroe was the third president to die on Independence Day.',
  ],
  [
    'John Quincy Adams',
    'John Quincy Adams was the first president whose father had also been president.',
  ],
  [
    'Andrew Jackson',
    'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  ],
  [
    'Martin Van Buren',
    'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  ],
  [
    'William Henry Harrison',
    'William Henry Harrison died after 31 days in office, the shortest presidency.',
  ],
  ['John Tyler', 'John Tyler had 15 children, more than any other president.'],
  [
    'James K. Polk',
    'James K. Polk promised to serve only one term, and he kept the promise.',
  ],
  [
    'Zachary Taylor',
    'Zachary Taylor had never voted before 1848, the year he was elected president.',
  ],
  [
    'Millard Fillmore',
    'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  ],
  [
    'Franklin Pierce',
    'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  ],
  ['James Buchanan', 'James Buchanan is the only president who never married.'],
  [
    'Abraham Lincoln',
    'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  ],
  [
    'Andrew Johnson',
    'Andrew Johnson worked as a tailor before he entered politics.',
  ],
  ['Ulysses S. Grant', 'Ulysses S. Grant was born Hiram Ulysses Grant.'],
  [
    'Rutherford B. Hayes',
    'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  ],
  [
    'James A. Garfield',
    'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  ],
  [
    'Chester A. Arthur',
    'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  ],
  [
    'Grover Cleveland',
    'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  ],
  [
    'Benjamin Harrison',
    'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  ],
  [
    'William McKinley',
    'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  ],
  [
    'Theodore Roosevelt',
    'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  ],
  [
    'William Howard Taft',
    'William Howard Taft is the only person to have been both president and chief justice.',
  ],
  ['Woodrow Wilson', 'Woodrow Wilson is the only president who earned a PhD.'],
  [
    'Warren G. Harding',
    'Warren G. Harding was the first sitting senator elected president.',
  ],
  [
    'Calvin Coolidge',
    'Calvin Coolidge is the only president born on Independence Day.',
  ],
  [
    'Herbert Hoover',
    'Herbert Hoover developed gold mines in China before he entered politics.',
  ],
  [
    'Franklin D. Roosevelt',
    'Franklin D. Roosevelt is the only president who served more than two terms.',
  ],
  [
    'Harry S. Truman',
    'The S in Harry S. Truman does not stand for any one name.',
  ],
  [
    'Dwight D. Eisenhower',
    'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  ],
  [
    'John F. Kennedy',
    'John F. Kennedy, at 43, was the youngest person elected president.',
  ],
  [
    'Lyndon B. Johnson',
    'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  ],
  ['Richard Nixon', 'Richard Nixon was the first president to visit Israel.'],
]);
```

I checked each fact on 2026-12-23 against the linked Wikipedia article: [George Washington](https://en.wikipedia.org/wiki/George_Washington), [John Adams](https://en.wikipedia.org/wiki/John_Adams), [Thomas Jefferson](https://en.wikipedia.org/wiki/Thomas_Jefferson), [James Madison](https://en.wikipedia.org/wiki/Heights_of_presidents_and_presidential_candidates_of_the_United_States), [James Monroe](https://en.wikipedia.org/wiki/James_Monroe), [John Quincy Adams](https://en.wikipedia.org/wiki/John_Quincy_Adams), [Andrew Jackson](https://en.wikipedia.org/wiki/Andrew_Jackson), [Martin Van Buren](https://en.wikipedia.org/wiki/Martin_Van_Buren), [William Henry Harrison](https://en.wikipedia.org/wiki/William_Henry_Harrison), [John Tyler](https://en.wikipedia.org/wiki/John_Tyler), [James K. Polk](https://en.wikipedia.org/wiki/James_K._Polk), [Zachary Taylor](https://en.wikipedia.org/wiki/Zachary_Taylor), [Millard Fillmore](https://en.wikipedia.org/wiki/Millard_Fillmore), [Franklin Pierce](https://en.wikipedia.org/wiki/Franklin_Pierce), [James Buchanan](https://en.wikipedia.org/wiki/James_Buchanan), [Abraham Lincoln](https://en.wikipedia.org/wiki/Abraham_Lincoln), [Andrew Johnson](https://en.wikipedia.org/wiki/Andrew_Johnson), [Ulysses S. Grant](https://en.wikipedia.org/wiki/Ulysses_S._Grant), [Rutherford B. Hayes](https://en.wikipedia.org/wiki/Rutherford_B._Hayes), [James A. Garfield](https://en.wikipedia.org/wiki/James_A._Garfield), [Chester A. Arthur](https://en.wikipedia.org/wiki/Chester_A._Arthur), [Grover Cleveland](https://en.wikipedia.org/wiki/Grover_Cleveland), [Benjamin Harrison](https://en.wikipedia.org/wiki/Benjamin_Harrison), [William McKinley](https://en.wikipedia.org/wiki/William_McKinley), [Theodore Roosevelt](https://en.wikipedia.org/wiki/Theodore_Roosevelt), [William Howard Taft](https://en.wikipedia.org/wiki/William_Howard_Taft), [Woodrow Wilson](https://en.wikipedia.org/wiki/Woodrow_Wilson), [Warren G. Harding](https://en.wikipedia.org/wiki/Warren_G._Harding), [Calvin Coolidge](https://en.wikipedia.org/wiki/Calvin_Coolidge), [Herbert Hoover](https://en.wikipedia.org/wiki/Herbert_Hoover), [Franklin D. Roosevelt](https://en.wikipedia.org/wiki/Franklin_D._Roosevelt), [Harry S. Truman](https://en.wikipedia.org/wiki/Harry_S._Truman), [Dwight D. Eisenhower](https://en.wikipedia.org/wiki/Dwight_D._Eisenhower), [John F. Kennedy](https://en.wikipedia.org/wiki/John_F._Kennedy), [Lyndon B. Johnson](https://en.wikipedia.org/wiki/Lyndon_B._Johnson), [Richard Nixon](https://en.wikipedia.org/wiki/Richard_Nixon).

### mental-model.md

The change replaces "A variable names a parameter of the enclosing selectable declaration." with "A variable names a parameter of the enclosing selectable declaration or of an enclosing `loadable`." It adds this section after "Variant selections":

```text
### Loadable selections

The value of a loadable selection is a function. Each call constructs the selection and returns its value in a pair with a cleanup, which the caller owns.

loadable(id: FooId) foo(id)

The selection is on the record of the enclosing selection set. The default alias is the name of the selectable. The parameters are in scope in everything under the keyword.
```

To the paragraph on a selectable that needs its own value, it adds: "A selection under `loadable` does not count, because it is constructed when the function is called."

### Tests

- Parser: `loadable` is a keyword before a name, before parentheses and a name, and before `match` and a name. It is a field name alone, before arguments, and before a colon. `loadable as Some {}` reports the error and keeps the variant.
- Validation: each error of this change has a test. An inner loadable can use an outer parameter, two sibling loadables can declare the same name, and an omitted argument is `MissingFieldArgument`.
- Plan: two loadables that differ only in parameter names share a step. A captured variable inside a list keeps its position. `loadable foo` next to `foo` gives two steps.
- Recursion: a field that selects itself under `loadable` with the captured variable has a finite list of record plan keys. A captured variable wrapped in a value reports `GrowingArgumentError`, and a wrapped parameter does not.
- Generator: the parameter types of a plain loadable, one with a selection set, one with `match` and one with parameters, and the step.
- Language server: a fixture `crates/isograph_cli/tests/fixtures/lsp/loadable` covers formatting, hover on the keyword and on a parameter, go-to-definition, references and rename.
- Demo: `the_presidents_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs` gains `FunFact.tsx` in its sources and `President/fields/FunFact/param_type.ts` in its written paths.

## Change 3: `loadable` in front of a selection set

This change adds `foo: loadable(id: FooId) { foo(id) bar }`. The runtime does not change.

### Parser

The selection set form is a new item, because it has no name, type arguments, arguments or directives.

```rust
// from crates/isograph_parser/src/selections.rs, before
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
}

impl SelectionItem {
    pub fn response_name(&self) -> WithSpan<SelectionNameWrapper> {
        match self {
            Self::Field(field) => field.reader_alias.unwrap_or(field.name),
            Self::Variant(variant) => variant.reader_alias.unwrap_or_else(|| {
                variant
                    .name
                    .map(|name| SelectionNameWrapper(name.0.unchecked_conversion()))
            }),
        }
    }

    pub fn directive_set(&self) -> Option<&WithSpan<IsographFieldDirectiveList>> {
        match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Variant(variant) => variant.directive_set.as_ref(),
        }
    }
}
```

```rust
// from crates/isograph_parser/src/selections.rs, after
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    Loadable(LoadableSelectionSet),
}

impl SelectionItem {
    /// `None` for a loadable selection set without an alias, which is an error.
    pub fn response_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        match self {
            Self::Field(field) => field.reader_alias.unwrap_or(field.name).wrap_some(),
            Self::Variant(variant) => variant
                .reader_alias
                .unwrap_or_else(|| {
                    variant
                        .name
                        .map(|name| SelectionNameWrapper(name.0.unchecked_conversion()))
                })
                .wrap_some(),
            Self::Loadable(loadable) => loadable.reader_alias,
        }
    }

    pub fn directive_set(&self) -> Option<&WithSpan<IsographFieldDirectiveList>> {
        match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Variant(variant) => variant.directive_set.as_ref(),
            Self::Loadable(_) => None,
        }
    }
}

/// `details: loadable(id: FooId) { foo(id) bar }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableSelectionSet {
    #[resolve_field]
    #[parent_variant(LoadableSelectionSet)]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    #[parent_variant(LoadableSelectionSet)]
    pub loadable: WithSpan<Loadable>,
    #[resolve_field]
    #[parent_variant(LoadableSelectionSet, recursive)]
    pub selection_set: WithSpan<SelectionSet>,
}

#[derive(Debug)]
pub enum LoadableParent<'a> {
    Selection(SelectionPath<'a>),
    LoadableSelectionSet(LoadableSelectionSetPath<'a>),
}

pub type LoadablePath<'a> = PositionResolutionPath<&'a Loadable, LoadableParent<'a>>;

pub type LoadableSelectionSetPath<'a> =
    PositionResolutionPath<&'a LoadableSelectionSet, SelectionSlotPath<'a>>;
```

```rust
// from crates/isograph_parser/src/selections.rs, before
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(SelectionBodyParent<'a>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
}

#[derive(Debug)]
pub enum SelectionNameWrapperParent<'a> {
    Selection(SelectionPath<'a>),
    VariantSelection(VariantSelectionPath<'a>),
}
```

```rust
// from crates/isograph_parser/src/selections.rs, after
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(SelectionBodyParent<'a>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
    LoadableSelectionSet(PathLink<'a, LoadableSelectionSetPath<'a>>),
}

#[derive(Debug)]
pub enum SelectionNameWrapperParent<'a> {
    Selection(SelectionPath<'a>),
    VariantSelection(VariantSelectionPath<'a>),
    LoadableSelectionSet(LoadableSelectionSetPath<'a>),
}
```

`Loadable` changes its parent type from `SelectionPath<'a>` to `LoadableParent<'a>`, `Selection.loadable` gains `#[parent_variant(Selection)]`, and `IsographResolutionNode` gains `LoadableSelectionSet(LoadableSelectionSetPath<'a>)`.

The keyword now also precedes a brace.

```rust
// from crates/isograph_parser/src/selections.rs, before
    let ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Identifier)) =
        cursor.peek_kind_after_parentheses()?
    else {
        return None;
    };
```

```rust
// from crates/isograph_parser/src/selections.rs, after
    match cursor.peek_kind_after_parentheses()? {
        ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Identifier)) => {}
        ChunkContentItem::Group(group) if group.opening.item.0 == BracketKind::Brace => {}
        _ => return None,
    }
```

```rust
// from crates/isograph_parser/src/selections.rs, before
    let loadable = consume_loadable(cursor);
```

```rust
// from crates/isograph_parser/src/selections.rs, after
    let loadable = match consume_loadable(cursor) {
        Some(loadable) => match consume_selection_set(cursor) {
            Some(selection_set) => {
                return SelectionItem::Loadable(LoadableSelectionSet {
                    reader_alias,
                    loadable,
                    selection_set,
                })
                .wrap_ok();
            }
            None => loadable.wrap_some(),
        },
        None => None,
    };
```

The message of `AstError::LoadableVariant` becomes "`loadable` cannot precede `as`. Write `loadable { as Some { name } }` with an alias."

### Scope and checks

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after, in variable_in_set
        SelectionSetParent::LoadableSelectionSet(set) => {
            variable_in_list(set.inner.loadable.item.0.as_ref(), name)
                .or_else(|| variable_in_set(set.parent.parent.parent.reference(), name))
        }
```

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after, in enclosing_field
        SelectionSetParent::LoadableSelectionSet(set) => {
            enclosing_field(set.parent.parent.parent.reference())
        }
```

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after, in parameter_in
                VariableDeclarationListParent::Loadable(loadable) => {
                    let slot = match loadable.parent.reference() {
                        LoadableParent::Selection(selection) => selection.parent.reference(),
                        LoadableParent::LoadableSelectionSet(set) => set.parent.reference(),
                    };
                    enclosing_field(slot.parent.parent.reference())
                }
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in the match of validate_selection_set
            SelectionItem::Loadable(set) => {
                let variables = loadable_variables(
                    db,
                    client,
                    scope,
                    set.loadable.item.reference(),
                    &mut |error| report(site.diagnostic(error)),
                );
                let scope = Scope {
                    variables: variables.as_deref(),
                    ..scope
                };
                let nested = set.selection_set.item.reference();
                validate_selection_set(db, client, scope, parent, nested, report);
                return;
            }
```

`selection_syntax_errors` skips an item without a response name in its check for duplicate names, and gains this arm:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in selection_syntax_errors
        Node::LoadableSelectionSet(set) if set.inner.reader_alias.is_none() => report(
            ValidationError::LoadableSelectionSetWithoutAlias
                .with_span(set.inner.loadable.location),
        ),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("A `loadable` selection set needs an alias, like `details: loadable {{ name }}`.")]
    LoadableSelectionSetWithoutAlias,
```

### Reader and plan

`ReaderLoadable.selection` becomes `pub body: LoadableBody<TVariable, TTypeArguments>`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LoadableBody<TVariable, TTypeArguments = Vec<IsoType>> {
    Selection(ReaderSelection<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
}
```

`reader_selection_set` returns an error for an item without a response name.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
            let alias = selection.response_name().item.0;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
            let alias = selection.response_name().ok_or_else(|| {
                let error = ValidationError::LoadableSelectionSetWithoutAlias;
                Diagnostic::new(error.to_string(), None)
            })?;
            let alias = alias.item.0;
```

`reader_loadable` takes a function that builds the body in the new scope, in place of `selection: &Selection`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
    loadable: &Loadable,
    selection: &Selection,
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
    loadable: &Loadable,
    body: impl FnOnce(Scope<'_>) -> DiagnosticResult<LoadableBody<VariableName>>,
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
    let selection = reader_selection(db, client, scope, parent, selection)?;
    let mut used = IndexSet::new();
    push_used_by_selection(selection.reference(), &mut used);
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
    let body = body(scope)?;
    let mut used = IndexSet::new();
    match body.reference() {
        LoadableBody::Selection(selection) => push_used_by_selection(selection, &mut used),
        LoadableBody::SelectionSet(set) => push_used_by_set(set, &mut used),
    }
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in reader_selection_set
                        Some(loadable) => {
                            let loadable = loadable.item.reference();
                            ReaderSelectionItem::Loadable(reader_loadable(
                                db,
                                client,
                                scope,
                                parent,
                                loadable,
                                |scope| {
                                    reader_selection(db, client, scope, parent, field)
                                        .map(LoadableBody::Selection)
                                },
                            )?)
                        }
                    },
                    SelectionItem::Loadable(set) => ReaderSelectionItem::Loadable(reader_loadable(
                        db,
                        client,
                        scope,
                        parent,
                        set.loadable.item.reference(),
                        |scope| {
                            let nested = set.selection_set.item.reference();
                            reader_selection_set(db, client, scope, parent, nested)
                                .map(LoadableBody::SelectionSet)
                        },
                    )?),
```

`LoadableStep.alias` becomes `pub value: LoadableValue`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// What a call returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadableValue {
    /// The value of the one selection in the nested selection set.
    Selection(SelectionName),
    /// The object of the nested selection set.
    SelectionSet,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn loadable_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    loadable: &ReaderLoadable<PlanVariable, ()>,
) -> LoadableStep {
    let (selections, value) = match loadable.body.reference() {
        LoadableBody::Selection(selection) => {
            let alias = selection.name.selectable.unchecked_conversion();
            let item = ReaderSelectionItem::Field(selection.clone());
            let set = ReaderSelectionSet(BTreeMap::from([(alias, item)]));
            (
                pico::intern_ref(db, set.reference()),
                LoadableValue::Selection(alias),
            )
        }
        LoadableBody::SelectionSet(set) => {
            (pico::intern_ref(db, set), LoadableValue::SelectionSet)
        }
    };
    LoadableStep {
        nested: RecordPlanKey {
            entity: loadable.entity,
            nested_selection_sets: RecordPlanReader::Fields(selections).wrap_vec(),
        },
        parameter_count: loadable.parameters.len(),
        captured: loadable.captured.clone(),
        value,
    }
}
```

The other readers of `ReaderLoadable.selection` match on the body:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in compose_loadable
        body: match loadable.body.reference() {
            LoadableBody::Selection(selection) => {
                LoadableBody::Selection(compose_selection(received.reference(), selection))
            }
            LoadableBody::SelectionSet(set) => {
                LoadableBody::SelectionSet(compose_selection_set(received.reference(), set))
            }
        },
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in push_field_selections
                match loadable.body.reference() {
                    LoadableBody::Selection(selection) => {
                        push_selection(field, parents, declared, alias, selection, selections);
                    }
                    LoadableBody::SelectionSet(set) => {
                        parents.push(SelectionStep::Alias(alias));
                        push_field_selections(field, parents, declared, set, selections);
                        parents.pop();
                    }
                }
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after, in loadable_type
    let value = match loadable.body.reference() {
        LoadableBody::Selection(selection) => {
            selected_type(db, client, owner, selection, imports)?
        }
        LoadableBody::SelectionSet(set) => object_type(db, client, owner, set, imports)?,
    };
```

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after, in loadable_step_expression
    let alias = match step.value {
        LoadableValue::Selection(alias) => selection_name_expression(alias, imports)?,
        LoadableValue::SelectionSet => Expression::Null,
    };
```

```rust
// from crates/typescript_artifacts/src/names.rs, after, in push_selection_set_text
                match loadable.body.reference() {
                    LoadableBody::Selection(selection) => push_selection_text(text, selection),
                    LoadableBody::SelectionSet(set) => push_selection_set_text(text, set),
                }
```

In `plan_error.rs`, the loop of `parsed_selection` gains the arm `SelectionItem::Loadable(set) => set.selection_set.item.reference()`, and its last match returns `None` for `SelectionItem::Loadable(_)`.

### Editor

- In `selectable_for_path.rs`, `selection_context` returns `selection_context(db, client, set.parent.parent.reference())` for `SelectionSetParent::LoadableSelectionSet(set)`. In `rename.rs`, `checked_selection_parent` calls itself in the same way.
- In `selection_walk.rs`, `set_span` returns the span of `set.inner.selection_set`. When `resolve_path` reaches `Node::LoadableSelectionSet`, it stores a clone of the enclosing parent under that span. `SelectionParent` derives `Clone` for that.
- In `completion.rs`, a caret after the closing brace of a loadable selection set completes the enclosing set, as it does after a variant selection. The two matches on `SelectionItem` treat `Loadable` as they treat `Variant`.
- The new node and its alias return `None` in `hover.rs`, `entity_or_selectable.rs` and `selection_slot` of `rename.rs`. The new node returns `None` in `completion.rs`.
- `rename.rs`, `plan_error.rs`, `completion.rs` and `isograph_extract_typescript/src/lib.rs` skip an item whose `response_name` is `None`.

### mental-model.md

"Loadable selections" gains this text:

```text
foo: loadable(id: FooId) { foo(id) bar }

`loadable` also precedes a selection set. A call returns `{ foo, bar }` in a pair with a cleanup. This form requires an alias.
```

### Tests

- Parser: `loadable { name }` and `loadable(id: FooId) { foo(id) }` are loadable selection sets.
- Validation: a missing alias is an error, and the alias `foo` does not conflict with a `foo` inside the braces.
- Plan: `loadable foo` and `x: loadable { foo }` reach the same `RecordPlanKey`. `x: loadable { as Some { name } }` plans the variant.
- Generator: the parameter type of the form with and without parameters, and the step with `alias: null`.
- Language server: the `loadable` fixture gains completion, go-to-definition and rename inside a loadable selection set.

## Open questions

1. Can an entrypoint fix some arguments, as in `entrypoint(termNumber: TermNumber) Root.neighbor(termNumber, Neighbor.Predecessor)`? A plain `entrypoint Root.neighbor` keeps taking every argument in either case.
   - (a) No. An application wraps the function: `(termNumber) => load(null, termNumber, predecessor)`. Nothing changes.
   - (b) Yes. `EntrypointDeclaration` gains a parameter list and an argument list. Two literals for one field then need two entrypoint files and two overloads in `iso.ts`, and the SWC and Babel plugins must compute from the literal which file to import.
   - Recommendation: (a) for now. No code in the repository needs (b), and it can be added later without a change to `loadable`.
2. Is `loadable as Some { name }` an error?
   - (a) Yes. `some: loadable { as Some { name } }` already covers the case and returns `{ Some: { name } | null }`. This doc is written this way.
   - (b) No. It returns `{ name } | null` directly, with the default alias `Some`. `LoadableBody` gains a third variant, and `loadable` then combines with every kind of selection.
   - Recommendation: (a). The selection set form makes (b) a second way to write the same request, at the cost of one more property access.
3. Can a parameter reuse a name that is already in scope, as in `field Root.Page(id: FooId) { loadable(id: FooId) foo(id) }`?
   - (a) No, it is an error. Two sibling loadables can still declare the same name. This doc is written this way.
   - (b) Yes, and the inner parameter hides the outer one. The checks and the list of captured variables must then respect the nesting, and a person who reads the literal must look upward to learn which `id` an argument means.
   - Recommendation: (a). Each name in a literal then has one meaning, and renaming the parameter is always possible.
4. Is an unused parameter an error, as in `loadable(id: FooId) bar`?
   - (a) Yes. This doc is written this way.
   - (b) No. The generated function then requires an argument that has no effect.
   - Recommendation: (a). A field may leave a parameter unused in its literal because its function also receives `parameters`. Nothing else can read a loadable's parameter.
5. Is `loadable` reserved as a field name?
   - (a) No, as `as` and `match` are not. This doc is written this way. A field `loadable` that has `to` can then be declared, but `loadable { name }` never selects it. `x: loadable { name }` selects `name` on the current record, without an error if the current record has a `name`.
   - (b) Yes. `field User.loadable` is an error at the declaration: "A field cannot be named `loadable`." This adds one `ValidationError` variant and one check in `selectable_declaration_errors`. The rest of this doc stays the same.
   - Recommendation: (b). The selection set form creates a problem that `as` and `match` do not have, and (b) reports it where the name is chosen.
6. Does a selection under `loadable` count toward the rule that a field may not need its own value on the same record?
   - (a) No. This doc is written this way. `Results` can select `nextPage: loadable(next: Cursor) Results(next, first)`.
   - (b) Yes. The rule compares fields and ignores arguments, so it would reject that selection, although each call is finite.
   - Recommendation: (a). The rule exists because construction would not end, and construction under `loadable` starts only at a call.
7. What does a call do after the parent's cleanup ran?
   - (a) It constructs as before. The record and the captured values are plain values that the function holds. This doc is written this way.
   - (b) It throws. The runtime must then keep a mutable flag that each loadable function shares with its plan's cleanup.
   - Recommendation: (a). The caller owns each call, and (b) adds shared mutable state to the runtime for a mistake that has no effect on another construction.
8. Should `@isograph/react` have a hook that holds the pair of a call?
   - (a) Not in this work. The component uses `useState` for the pair and `useEffect` for its cleanup, as `App.tsx` does for a page. This doc is written this way. Each component that holds a pair repeats those two lines.
   - (b) Yes. The fun fact change then also designs and tests a hook.
   - Recommendation: (a). [react-api.md](../react-api.md) already designs `useImperativeReference` for this pattern, and pagination brings `createRequests`, which has the pending, failed and retry states. A third hook would overlap both.
