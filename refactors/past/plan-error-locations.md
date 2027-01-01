# Plan errors are shown at a span in the editor

The owner: "we should just in parallel fix the lack of location info".

Today an error of an execution plan reaches nobody. `generate_artifacts` in `crates/isograph_cli/src/compile.rs` logs it (`tracing::error!(error = %error.0.message, "artifacts not written")`) and writes no artifacts. The editor shows nothing, because `compiler_errors_in_file` holds parse, host and validation errors only. Every `Diagnostic::new` in `crates/isograph_compiler/src` passes `None` as its location.

This doc makes each error that only the planner finds carry an address: the field whose declaration holds the error, the aliases from that declaration's selection set to the selection, and for a value, the argument's position and the steps into an object or a list. A memo resolves the address to a `FileSpan` in the declaring file when a file's errors are read. `compiler_errors_in_file` includes those errors, so the editor shows them at the span and the compile counts them before it generates artifacts. It also makes the one artifact error that has a site in a literal, a TypeScript reserved word as an argument name, a host error of that literal.

The code planned against is `args/09-no-type-wrappers` at `926300acb` (PR #1190), on top of `i2` with #1145 (arguments in the planner), #1180 (the variable type check of the plan) and #1188. In #1190 an iso type is an entity name: an argument definition's type and a `to` target have no list or non-null wrapper, and the planner's variable check compares entity names. Every `// from` path and every line number is at `926300acb` unless it says new.

## Decisions

The owner left the shape of spans and addresses to the implementer ("i have no opinion re how you do the spans and address stuff"). Each question below is resolved with its held option.

1. Errors that re-report a parse or validation error. When the planner reads a declaration that does not derive (`field_argument_definitions`, `selectable_reader_selection_set`, `declared_field` and the other lookup memos return `Err`), or a selection whose argument count differs from the definitions, the error already has a located parse or validation error at its site. "Every site" below shows the located error for each. Options: (a) the planner returns these as `PlanError::InvalidDeclaration`, which has no address and is not shown in the editor; (b) give them addresses and show them too. (b) shows two errors at one selection (for example `TooManyFieldArguments` from validation and `ArgumentCountError` from the plan), and an argument count error inside a record plan has no single address, because the record plan's selection set is shared by every declaration that wrote an equal one. Resolved: (a).
2. Where plan errors enter the editor and the compile. Options: (a) a `CompilerError::Plan` variant that `compiler_errors_in_file` fills from `plan_errors_in_file`, so the LSP and the compile both read them; (b) an LSP-only memo next to `lsp_diagnostics_for_file`. (b) leaves the compile reporting plan errors as the log line only. Resolved: (a). The compile then skips `generate_artifacts` when there is a plan error, as it does for a validation error.
3. Which plans are checked. Options: (a) the plan of each entrypoint and each record plan those plans reach, as `record_plan_keys` walks them today; (b) also the composed selection set of every declared field, so that an undeclared variable in a field that no entrypoint reaches is shown. (b) decides a question no reader asks ("Validate on demand"). Upstream checks undeclared variables in validation of every field (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:470-479`). Resolved: (a).
4. One error per plan memo or all of them. Options: (a) each plan memo keeps returning its first error, and `plan_errors` collects the first error of every plan memo; (b) each plan memo collects every error. (b) turns the short-circuiting walks of `insert_selection_set`, `compose_selection_set` and `compose_value` into accumulating walks. Resolved: (a). A user who fixes the shown error sees the next.
5. How the resolver finds the literal's offset in the file. Options: (a) `FieldDeclaration` gains `literal_start: IsoLiteralStartIndex`, which `source_iso_literal_items` already holds; (b) the resolver scans `parsed_iso_literals_in_file` of the declaring file for the literal that declares the field. (a) makes `field_declaration` unequal when text is typed above the literal in its file, so its readers re-invoke and backdate. (b) scans each literal of the file for each error. Resolved: (a).
6. An address that does not resolve. The planner and the resolver read the same declaration in one database state, so the walk of an address always finds its selection; a miss is a bug. Options: (a) the error is left out of every file's list, and the compile, which then sees no error, reaches `generate_artifacts`, whose `Err` is the existing log line; (b) panic; (c) a separate memo of unresolved errors that the daemon logs. (b) takes down the daemon for a diagnostics bug. (c) adds a memo and a log for a state that does not occur. Resolved: (a).
7. The span of a selection's address. Options: (a) the selection's name, as validation places `UnknownSelectable` and `MissingFieldArgument`; (b) the whole selection, with its alias, arguments and selection set. (b) underlines a whole nested selection set for a self-selection. Resolved: (a).
8. Spans in the `Err` of the plan memos in place of addresses. The planner would read the parsed declaration, with spans, next to `ReaderSelectionSet`, and put a `LiteralSpan` into the error. Options: (a) addresses; (b) spans. (b) makes a failing plan memo unequal on every keystroke in its literal, so its dependents re-invoke, and makes the planner read the parse tree, which it does not read today. Resolved: (a).
9. Whether the TypeScript reserved-word check is in scope. It is the only artifact error with a site in a literal. Options: (a) change 1 below; (b) leave it a log line. Resolved: (a).

## What the user does and sees

`src/Lineage.ts`:

```ts
export const LineagePage = iso(`
  field Root.LineagePage(number: Int) {
    president(numbr) { TabTitle }
  }
`)(({ data }) => null);
```

`src/App.tsx` holds `` iso(`entrypoint Root.LineagePage`) ``.

Today the editor shows nothing in either file, the daemon log has `artifacts not written error=` followed by "`Root.LineagePage` uses the variable `numbr`, which it does not declare.", and no artifact is written.

After this doc, with `src/Lineage.ts` open, the editor underlines `numbr` on line 3 with that message. `src/App.tsx` has no diagnostic. The daemon logs `compiled errors=1`, writes no artifact until the error is fixed, and does not log `artifacts not written`.

The other errors of the planner are placed the same way:

- `field User.a { b }` and `field User.b { a }`, with an entrypoint whose plan reaches `a` before `b`: "`User.a` selects itself on the same record: `User.a` selects `User.b`, which selects `User.a`." is shown on `a` inside `field User.b { a }`, the selection where the walk reached `User.a` again. A plan that reaches `b` first shows the error of `User.b` on `b` inside `field User.a { b }`.
- `field Root.Outer(a: String) { leaf(a) }` with `field Root.leaf(c: Int)`: "`Root.Outer` passes the variable `a`, of type `String`, to `Root.leaf` at a position of type `Int`." is shown on `a` in `leaf(a)`.
- `field Node.Tree(path: Path) { children { Tree([path]) } }`: the growing argument error is shown on `path` inside `[path]`.
- `user({ id: missing })`: the undeclared variable is shown on `missing` inside the object.

`` export const a = iso(`field Root.a(class: Int)`)(() => null) ``: today the log has "`Root.a` declares an argument named `class`, which is a reserved word of TypeScript and cannot label an element of the tuple type of the field's arguments." After change 1 the editor underlines `class` with "`class` is a reserved word of TypeScript and cannot name an argument, because it labels an element of the tuple type of the field's arguments."

## Upstream

- A parsed name or selection carries `WithEmbeddedLocation`, an `EmbeddedLocation { text_source: TextSource { relative_path_to_source_file, span }, span }` (`../isograph/crates/common_lang_types/src/location.rs:30-35`) inside `Location::Embedded` (`location.rs:52-55`), and `DiagnosticData.location` is an `Option<Location>` (`../isograph/crates/common_lang_types/src/diagnostic.rs:10-19`).
- Validation walks the located parse and builds each `Diagnostic` with the location at hand: a duplicate alias at `selection.location` (`../isograph/crates/isograph_schema/src/validate_selection_sets.rs:78-85`), missing arguments at the selection's name (`validate_use_of_arguments.rs:321-330`), an undefined variable at the variable (`validate_argument_types.rs:470-479`), a variable type mismatch at the argument value (`validate_argument_types.rs:161-169`). Unused variables have `Location::Generated` with "TODO client_type name needs a location" (`validate_use_of_arguments.rs:241-242`).
- The merged selection map, upstream's plan, has no locations. It is keyed by `NormalizationKey` (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:33`, `:177-184`), and `MergedScalarFieldSelection` is a name and `ArgumentKeyAndValue`s (`create_merged_selection_set.rs:117-121`).
- Merged selection generation has no errors. It panics on input it does not expect: "Expected selections to be valid." (`create_merged_selection_set.rs:1313`), and "Parent context has missing variable. This should have been validated already." (`../isograph/crates/isograph_schema/src/variable_context.rs:70-77`, with "Panicking is okay, because we have previously validated this" at `:34-35`). A selection that reaches itself "probably stack overflows right now" (`create_merged_selection_set.rs:494`).
- Artifacts are generated only after `validate_entire_schema` returns `Ok` (`../isograph/crates/artifact_content/src/generate_artifacts.rs:106`). That memo collects every validation error of the project (`../isograph/crates/isograph_schema/src/validate.rs:32-79`).
- The LSP publishes `validate_entire_schema`'s errors after each debounce (`../isograph/crates/isograph_lsp/src/server.rs:208-221`), grouped by the path of each location, and drops a diagnostic without an embedded location ("TODO don't do this", `../isograph/crates/isograph_lsp/src/diagnostic_notification.rs:48-51`).

i2 deviates in where the planner's own errors are found. Upstream validates every question the merger could ask before merging, and the merger panics. i2 does not panic on user input (AGENTS.md, Panic and UnexpectedError), and the planner answers questions that no per-literal validation asks: whether a field reaches itself on one record, whether a variable is declared, whether its entity is the entity of the position it fills, and whether an argument grows on each level of a recursion. The planner reads `ReaderSelectionSet`, which has no spans, so it cannot build a location. It records an address, and a memo turns the address into a span. i2 follows upstream in two points: the plan holds no locations (`ReaderSelectionSet` and `RecordPlanKey` keep comparing equal for equal selection sets written in different places), and a diagnostic without a location is not published.

## Every site

On `926300acb` `crates/isograph_compiler/src` has 16 production calls of `Diagnostic::new(.., None)` and 11 in tests. The earlier count of 26 was 15 production and 11 test calls on an older `origin/i2`; #1145 and #1180 added production calls, and #1190 deleted the four that reported a type that did not parse. `crates/typescript_artifacts/src` has 6 production calls. For each: what it reports, the address or the located error that already reports it, and where the user sees it after this doc.

Errors that only the planner finds. Each gets an address and is shown in the editor at the resolved span.

- `execution_plan.rs:187`, `ComposeError::UndeclaredVariable`: address `Argument` (the composed field, the aliases to the selection, the argument's position, the steps to the variable). Shown on the variable.
- `execution_plan.rs:192`, `ComposeError::VariableTypeMismatch`: address `Argument`, as above, with no steps, because only a variable that is itself an argument is compared. Shown on the variable.
- `execution_plan.rs:458`, the self-selection in `insert_selection`: address `Selection` (the last field of `entered`, whose declaration selection set holds the selection, and the selection's alias). Shown on the selection's name.
- `execution_plan.rs:683`, `GrowingArgumentError` in `record_plan_keys`: address `Argument` (the field, the aliases to the selection, the argument's position, the steps to the variable inside the list or object). Shown on the variable.

Errors that re-report a located error. Each becomes `InvalidDeclarationError` in the planner or stays a `Diagnostic` of its lookup memo. The located error is shown in the editor already.

- `execution_plan.rs:550`, `ArgumentCountError`: validation's `MissingFieldArgument` at the selection's name or `TooManyFieldArguments` at each extra argument (`validation.rs` `field_argument_errors`). Both fire whenever every argument and every definition parsed, which `ReaderSelectionSet` and `field_argument_definitions` require. Inside a selection set under a field whose `to` entity is not defined, validation does not descend, and `UnknownEntity` at that `to` is the located error.
- `field_declaration.rs:66`, `field_declaration_diagnostic`: `UnknownSelectable` at the selection's or entrypoint's name, or `DuplicateDefinition` at each declaration's name.
- `field_declaration.rs:146`, an argument definition did not parse: the parse error of that slot (`parse_stream` reports every slot that does not parse, `crates/isograph_parser/src/chunk.rs:323`).
- `field_declaration.rs:162`, two definitions with one name: `DuplicateArgumentDefinition` at the later name.
- `field_declaration.rs:198`, `ReaderSelectionSetError`: `Unparsed` is a parse error, `DuplicateAlias` is `DuplicateResponseName`, `DuplicateObjectKey` is validation's `DuplicateObjectKey`.
- `directive_set.rs:75`, `field_directive_set`: `UnparsedArgument` is a parse error, `Deserialization` is validation's `DirectiveSet` at the directive list.
- `schema.rs:119`, `entity_definition_diagnostic`: `UnknownEntity` or `DuplicateDefinition::Entity`.
- `schema.rs:169`, `selection_set_target`'s `SelectionSetOnFieldWithoutTarget`: validation reports it at the nested selection set.
- `selectable_for_path.rs:54`: the same error as `schema.rs:169`, returned to hover, definition and completion, which show nothing for an `Err`. Not a diagnostic.
- `typescript_artifacts/src/project.rs:40` and `:66`, a literal not assigned to an exported const: the host errors `MissingEntityExport` and `MissingExport` at the name.
- `typescript_artifacts/src/parameters_type.rs:59`, a reserved word as an argument name: after change 1, the host error `ReservedArgumentName` at the definition's name.

Errors with no site in a literal. They stay log lines of the compile.

- `database.rs:110` and `:112`, no config or no `output_directory`: the daemon's config. `generate_artifacts` in `compile.rs` returns before generating when `state.artifact_folder` is `None`.
- `artifacts.rs:33`, an `ArtifactPath` with an empty, `.` or `..` segment: built from entity and field names, which are identifiers.
- `typescript_artifacts/src/project.rs:91`, a source file with no relative path from the artifact folder: the config.
- `typescript_artifacts/src/format_typescript.rs:44` and `swc.rs:60`: a generated module that dprint or swc cannot format or print.

The 11 test calls build expected values. The execution plan tests change with change 2. The others are unchanged.

## Opaque diagnostics or typed errors

The owner asked whether errors should be opaque diagnostics from the moment they are made, in place of typed enums such as `UndeclaredVariable` or `ReaderSelectionSetError`.

A `Diagnostic` is a message, an `Option<Location>` and code actions. Two facts need more than that. The planner's own errors are shown and its re-reports are not, so the type distinguishes them: `PlanError::Addressed` and `PlanError::InvalidDeclaration`. An address is not a `Location`, because it names a declaration and a path in it, not a file and a span; it becomes a span only when a file's errors are read. The planner's errors therefore stay typed until `lsp_diagnostics_for_file` and `file_reports` call `to_string`, which is where `ParseError` and `ValidationError` become text today.

What stays typed:

- `PlanError`, `AddressedPlanError`, `InvalidDeclarationError`, `PlanErrorAddress` and the error structs: the publish decision reads the first, the resolver reads the address, and tests assert facts about the error and its address in place of comparing message strings.
- `ReaderSelectionSetError` stays private and becomes a `Diagnostic` in `selectable_reader_selection_set`, as today. Nothing branches on its variants, and its errors are re-reports.
- The lookup memos (`field_argument_definitions`, `selectable_reader_selection_set`, `declared_field`, `field_directive_set`, `selectable_named` and the others) keep returning `DiagnosticResult`. Their errors are re-reports, and the planner wraps them unread in `InvalidDeclarationError::Lookup`.
- `ComposeError` is deleted. Its variants become `AddressedPlanError::UndeclaredVariable`, `AddressedPlanError::VariableTypeMismatch` and `InvalidDeclarationError::Lookup`.

`Diagnostic.location` stays `None` everywhere. This doc does not change it.

## Memos and invalidation

```text
compiler_errors_in_file(client, path)
  -> iso_literal_parse_errors_in_file, iso_literal_host_errors_in_file, iso_literal_validation_errors_in_file
  -> plan_errors_in_file(client, path)
       -> plan_errors(client)
            -> growing_argument_check(client)
            -> entrypoint_keys(client)
            -> entrypoint_execution_plan(client, entity, selectable), for each entrypoint
            -> nested_record_plan(client, key), for each key reached, when growing_argument_check is Ok
       -> field_declaration(client, field), for each addressed error
```

`plan_errors` is one memo per client. It reads the plans; `plan_errors_in_file` of each file reads `plan_errors` and resolves only the addresses whose field is declared in that file. No file's diagnostics recompute a plan.

`record_plan_keys` and `plan_errors` both walk the plans through `walk_plans`. The second walk in an epoch reads memoized plans.

A keystroke in a literal of file `X` for client `C`:

- `file_contents(C, X)`, `extract_iso_literals(C, X)` and `parsed_iso_literals_in_file(C, X)` re-invoke.
- `field_declaration(C, F)` re-invokes for every field `F`, because it scans `source_iso_literal_items`. It is unequal only for a field declared in `X` whose literal changed or moved.
- `selectable_reader_selection_set`, `field_argument_definitions`, `field_directive_set` and `selectable_named` of those fields re-invoke. They are equal unless the edit changed what they hold (a selection, an alias, an argument, a definition, a directive), and then they backdate.
- The plan memos re-invoke only below a memo that changed. `plan_errors(C)` re-invokes only when a plan memo's result changed.
- `plan_errors_in_file(C, P)` re-invokes when `plan_errors(C)` changed or when `field_declaration` of one of its errors' fields changed. `compiler_errors_in_file(C, P)` re-invokes when one of its four inputs changed.

The cost that grows is the scan in `field_declaration`. After this doc every field that a plan of an editor client reaches re-invokes its scan per keystroke. Today, for an editor client, only the fields that validation of the open files looks up do. The plans themselves do not run again unless the edit changed what they read. Each editor client has its own plan memos, as it has its own validation memos, and they are kept for the life of the process like every derived node.

## Change 1: a TypeScript reserved word as an argument name is a host error at the name

Target: stacked on #1190, which rewrites `parameters_type.rs`. The first line of its PR body is "Stacked on #1190.".

### `is_reserved_word`

```rust
// from crates/typescript_artifacts/src/parameters_type.rs (before)
        .map(|definition| {
            let name = definition.name.lookup();
            // A generated file is a module, and a module is strict code.
            if name.is_reserved() || name.is_reserved_in_strict_mode(true) {
```

```rust
// from crates/typescript_artifacts/src/parameters_type.rs (after)
/// A generated file is a module, and a module is strict code.
pub fn is_reserved_word(name: &str) -> bool {
    name.is_reserved() || name.is_reserved_in_strict_mode(true)
}

        .map(|definition| {
            let name = definition.name.lookup();
            if is_reserved_word(name) {
```

`crates/typescript_artifacts/src/lib.rs` adds `pub use parameters_type::is_reserved_word;`. The `bool` is a yes/no about a word, with no domain names for the two cases. `parameters_type_module` keeps its `Diagnostic`, which re-reports the host error after this change.

### `TypeScriptHostError::ReservedArgumentName`

```rust
// from crates/isograph_extract_typescript/src/lib.rs (after)
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum TypeScriptHostError {
    // MissingParentheses, MissingExport, MissingEntityExport and
    // MissingAssociatedFunction unchanged
    #[error(
        "`{0}` is a reserved word of TypeScript and cannot name an argument, because it labels an element of the tuple type of the field's arguments."
    )]
    ReservedArgumentName(VariableName),
}
```

### `literal_errors`

```rust
// from crates/isograph_extract_typescript/src/lib.rs (after)
    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithFileSpan<TypeScriptHostError>> {
        // missing_parentheses, unless_exported, missing_export and
        // missing_associated_function unchanged
        let field_declaration = match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => selectable.wrap_some(),
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_)) | Err(_) => None,
        };
        missing_parentheses
            .into_iter()
            .chain(missing_export)
            .chain(missing_associated_function)
            .chain(field_declaration.into_iter().flat_map(|declaration| {
                reserved_argument_name_errors(extraction.iso_literal_start_index, declaration)
            }))
            .collect()
    }

fn reserved_argument_name_errors(
    start: IsoLiteralStartIndex,
    declaration: &SelectableDeclaration,
) -> impl Iterator<Item = WithFileSpan<TypeScriptHostError>> + '_ {
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter(|definition| is_reserved_word(definition.item.name.item.0.lookup()))
        .map(move |definition| {
            WithFileSpan::new(
                TypeScriptHostError::ReservedArgumentName(definition.item.name.item.0),
                LiteralSpan(definition.item.name.location).in_file(start),
            )
        })
}
```

`literal_errors` is called by `iso_literal_host_errors_in_file`, so the error reaches `compiler_errors_in_file`, the editor and the compile's count.

### Tests

- `crates/isograph_extract_typescript/src/lib.rs`: `a_reserved_argument_name_is_an_error_at_the_name`. The literal `field Root.a(class: Int, size: Int)` has one `ReservedArgumentName(class)` at the file span of `class`.

## Change 2: plan errors carry an address, and `compiler_errors_in_file` shows them at its span

Target: stacked on #1190, which rewrites `compose_value` and `VariableTypeMismatch`. The first line of its PR body is "Stacked on #1190.".

It does not split. The address types have no reader without the resolver, and the resolver has no input without the addresses.

### `PlanError`

```rust
// from crates/isograph_compiler/src/plan_error.rs (new)
/// An error of a plan memo.
#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error, derive_more::From)]
pub enum PlanError {
    /// An error that only the planner finds. It is shown at its address.
    #[error("{}", .0.item)]
    #[from(skip)]
    Addressed(Box<WithAddress<AddressedPlanError>>),
    /// A declaration that the planner reads has an error, which the
    /// declaration's parse or validation reports at its own span.
    #[error("{0}")]
    InvalidDeclaration(InvalidDeclarationError),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum AddressedPlanError {
    #[error("{0}")]
    SelfSelection(SelfSelectionError),
    #[error("{0}")]
    UndeclaredVariable(UndeclaredVariableError),
    #[error("{0}")]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    #[error("{0}")]
    GrowingArgument(Box<GrowingArgumentError>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum InvalidDeclarationError {
    #[error("{0}")]
    ArgumentCount(ArgumentCountError),
    #[error("{}", .0.0.message)]
    Lookup(Diagnostic),
}

pub type WithAddress<T> = WithGenericLocation<T, PlanErrorAddress>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlanErrorAddress {
    Selection(SelectionAddress),
    Argument(ArgumentAddress),
}

/// A selection in the declaration selection set of `field`, at any depth.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectionAddress {
    pub field: SelectableKey,
    /// The alias of each selection that holds the selection, outermost first.
    pub parents: Vec<SelectionName>,
    pub alias: SelectionName,
}

/// A value in an argument of a selection.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArgumentAddress {
    pub selection: SelectionAddress,
    /// The position of the argument in the arguments of the selection.
    pub position: usize,
    /// The steps from the argument to the value, outermost first. Empty when
    /// the value is the argument.
    pub steps: Vec<ValueStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueStep {
    /// The value of the entry with this key of an object.
    Entry(ValueKeyName),
    /// The item at this position of a list.
    Item(usize),
}

impl PlanErrorAddress {
    pub fn field(&self) -> SelectableKey {
        match self {
            PlanErrorAddress::Selection(selection) => selection.field,
            PlanErrorAddress::Argument(argument) => argument.selection.field,
        }
    }
}

impl From<PlanError> for Diagnostic {
    fn from(error: PlanError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}
```

`derive_more::From` gives `From<InvalidDeclarationError>`, so `.map_err(InvalidDeclarationError::Lookup)?` returns a `PlanError`. `Addressed` is `#[from(skip)]`, because thiserror rejects `#[from]` on a variant. `From<PlanError> for Diagnostic` lets `typescript_artifacts` keep `entrypoint_execution_plan(..).clone_err()?`, `nested_record_plan(..).clone_err()?` and `record_plan_keys(..).clone_err()?` in its `DiagnosticResult` functions, as `artifacts.rs` does for `InvalidArtifactPathError`. The `Diagnostic` of `generate_artifacts` keeps the same message, so the log line reads as before.

`PlanError` is `Hash` so that `walk_plans` can hold an `IndexSet<PlanError>`. That adds `Hash` to the derives of `ArgumentCountError` (`validation.rs`), `VariableTypeMismatch` and `GrowingArgumentError` (`execution_plan.rs`).

### The error structs

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` selects itself on the same record: `{field}`{}.",
    self_selection_route_text(.route)
)]
pub struct SelfSelectionError {
    pub field: SelectableKey,
    /// The fields after `field` on the way back to `field`, which is the last
    /// one.
    pub route: Vec<SelectableKey>,
}

fn self_selection_route_text(route: &[SelectableKey]) -> String {
    std::iter::once(" selects")
        .chain(std::iter::repeat(", which selects"))
        .zip(route)
        .map(|(verb, selected)| format!("{verb} `{selected}`"))
        .collect::<String>()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("`{field}` uses the variable `{variable}`, which it does not declare.")]
pub struct UndeclaredVariableError {
    pub field: SelectableKey,
    pub variable: VariableName,
}
```

`SelfSelectionError` writes the text that `insert_selection` builds inline at `execution_plan.rs:448-462`, from the same fields. `UndeclaredVariableError` writes the text of `execution_plan.rs:188`. `VariableTypeMismatch` becomes `pub` with `pub` fields and its text unchanged. `GrowingArgumentError` is unchanged except for `Hash`.

The field in `UndeclaredVariableError`, `VariableTypeMismatch` and `GrowingArgumentError` is also the field of the error's address. The messages keep naming it, because the compile's log prints the message without the span. One expression builds both, in `compose_value` and `growing_argument_check`.

### `composed_selection_set` and the compose functions

```rust
// from crates/isograph_compiler/src/execution_plan.rs (before)
) -> DiagnosticResult<Option<ReaderSelectionSet<PlanVariable>>> {
    let field = SelectableKey { entity, selectable };
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    // composition unchanged
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .as_ref()
        .map(|selection_set| {
            compose_selection_set(
                composition.reference(),
                VariableCheck::On(entity),
                selection_set,
            )
        })
        .transpose()
        .map_err(|error| match error {
            ComposeError::UndeclaredVariable(variable) => Diagnostic::new(
                format!("`{field}` uses the variable `{variable}`, which it does not declare."),
                None,
            ),
            ComposeError::VariableTypeMismatch(mismatch) => {
                Diagnostic::new(mismatch.to_string(), None)
            }
            ComposeError::Lookup(diagnostic) => diagnostic,
        })
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
) -> Result<Option<ReaderSelectionSet<PlanVariable>>, PlanError> {
    let field = SelectableKey { entity, selectable };
    let definitions = field_argument_definitions(db, client, entity, selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?;
    // composition unchanged
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .as_ref()
        .map(|selection_set| {
            compose_selection_set(
                composition.reference(),
                VariableCheck::On(entity),
                &mut Vec::new(),
                selection_set,
            )
        })
        .transpose()
}
```

`ComposeError` is deleted.

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
/// `parents` holds the alias of each selection that holds `selection_set`,
/// outermost first.
fn compose_selection_set<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    check: VariableCheck,
    parents: &mut Vec<SelectionName>,
    selection_set: &ReaderSelectionSet<VariableName>,
) -> Result<ReaderSelectionSet<PlanVariable>, PlanError> {
    selection_set
        .0
        .iter()
        .map(|(alias, selection)| {
            (
                alias.dereference(),
                compose_selection(composition, check, parents, alias.dereference(), selection)?,
            )
                .wrap_ok()
        })
        .collect::<Result<BTreeMap<_, _>, _>>()
        .map(ReaderSelectionSet)
}

fn compose_selection<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    check: VariableCheck,
    parents: &mut Vec<SelectionName>,
    alias: SelectionName,
    selection: &ReaderSelection<VariableName>,
) -> Result<ReaderSelection<PlanVariable>, PlanError> {
    // selected, callee and nested_check unchanged, except that
    // `.map_err(ComposeError::Lookup)?` is
    // `.map_err(InvalidDeclarationError::Lookup)?`
    ReaderSelection {
        name: selection.name,
        arguments: selection
            .arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                let expected = callee.and_then(|callee| callee.expected(position));
                let place = ArgumentPlace {
                    field: composition.field,
                    parents: parents.as_slice(),
                    alias,
                    position,
                };
                compose_value(composition, place, &mut Vec::new(), argument, expected)
            })
            .collect::<Result<Vec<_>, _>>()?,
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| {
                parents.push(alias);
                let composed = compose_selection_set(composition, nested_check, parents, nested);
                parents.pop();
                composed
            })
            .transpose()?,
    }
    .wrap_ok()
}

/// The argument of a selection in the declaration selection set of `field`.
#[derive(Clone, Copy)]
struct ArgumentPlace<'a> {
    field: SelectableKey,
    parents: &'a [SelectionName],
    alias: SelectionName,
    position: usize,
}

impl ArgumentPlace<'_> {
    /// `steps` lead from the argument to the value that has `error`.
    fn error(self, steps: &[ValueStep], error: AddressedPlanError) -> PlanError {
        PlanError::Addressed(
            WithAddress::new(
                error,
                PlanErrorAddress::Argument(ArgumentAddress {
                    selection: SelectionAddress {
                        field: self.field,
                        parents: self.parents.to_vec(),
                        alias: self.alias,
                    },
                    position: self.position,
                    steps: steps.to_vec(),
                }),
            )
            .boxed(),
        )
    }
}

/// `steps` holds the steps from the argument of `place` to `value`.
fn compose_value<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    place: ArgumentPlace<'_>,
    steps: &mut Vec<ValueStep>,
    value: &ArgumentValue<VariableName>,
    expected: Option<Expected>,
) -> Result<ArgumentValue<PlanVariable>, PlanError> {
    match value {
        ArgumentValue::Variable(name) => {
            let received = composition.received.get(name).ok_or_else(|| {
                place.error(
                    steps,
                    AddressedPlanError::UndeclaredVariable(UndeclaredVariableError {
                        field: composition.field,
                        variable: name.dereference(),
                    }),
                )
            })?;
            if let Some(expected) = expected
                && received.type_ != expected.type_
            {
                return place
                    .error(
                        steps,
                        AddressedPlanError::VariableTypeMismatch(
                            VariableTypeMismatch {
                                field: composition.field,
                                variable: name.dereference(),
                                variable_type: received.type_,
                                selected: expected.selected,
                                expected: expected.type_,
                            }
                            .boxed(),
                        ),
                    )
                    .wrap_err();
            }
            ArgumentValue::clone(received.value)
        }
        // String, Integer, Boolean and Null unchanged
        ArgumentValue::Object(entries) => ArgumentValue::Object(
            entries
                .iter()
                .map(|(key, entry)| {
                    steps.push(ValueStep::Entry(key.dereference()));
                    let composed = compose_value(composition, place, steps, entry, None);
                    steps.pop();
                    (key.dereference(), composed?).wrap_ok::<PlanError>()
                })
                .collect::<Result<BTreeMap<_, _>, _>>()?,
        ),
        ArgumentValue::List(items) => ArgumentValue::List(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    steps.push(ValueStep::Item(index));
                    let composed = compose_value(composition, place, steps, item, None);
                    steps.pop();
                    composed
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
    }
    .wrap_ok()
}
```

The `steps` and `parents` vectors are pushed and popped on the way down, and copied into an address only when an error is built. An `Err` leaves them unpopped, and the caller drops them.

### The self-selection check moves to `insert_selection_set`

`insert_selection` does not know the alias of the selection it inserts, and the entrypoint's call has none. `insert_selection_set` has the alias, and `entered.last()` is the field whose declaration selection set it is walking. The check runs there, at the same point of the walk: after `step_order` misses the key and before the field's declaration is read.

```rust
// from crates/isograph_compiler/src/execution_plan.rs (before)
    if let Some(field) = step_order.get_mut(key.reference()) {
        field.selected.add_selection(nested_selection_set);
        return ().wrap_ok();
    }
    let field = key.field;
    if let Some(position) = entered
        .iter()
        .position(|entered| entered == field.reference())
    {
        // builds the path text
        return Diagnostic::new(
            format!("`{field}` selects itself on the same record: `{field}`{path}."),
            None,
        )
        .wrap_err();
    }
    let declared = declared_field(db, client, field.entity, field.selectable)
        .clone_err()?
        .dereference();
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
/// Inserts `key` into `step_order` after the fields that its declaration
/// selection set selects, so that their steps run first. When `step_order`
/// already has `key`, adds this selection to its entry.
///
/// `entered` holds the fields whose declaration selection sets the walk of
/// this record is inside of, outermost first. Each of them selects the next
/// one on the same record.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<StepKey<'db>, StepField<'db>>,
    entered: &mut Vec<SelectableKey>,
    key: StepKey<'db>,
    nested_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
) -> Result<(), PlanError> {
    if let Some(field) = step_order.get_mut(key.reference()) {
        field.selected.add_selection(nested_selection_set);
        return ().wrap_ok();
    }
    let field = key.field;
    let declared = declared_field(db, client, field.entity, field.selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .dereference();
    let declaration_selection_set = composed_selection_set(
        db,
        client,
        field.entity,
        field.selectable,
        key.arguments.to_vec(),
    )
    .clone_err()?
    .as_ref();
    // the rest unchanged
}

/// Inserts each selection of `selection_set`, a selection set on `entity`, into
/// `step_order` in order. A selection of a field that `entered` holds is
/// `Err`, because that field needs its own value on the same record.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<StepKey<'db>, StepField<'db>>,
    entered: &mut Vec<SelectableKey>,
    entity: EntityName,
    selection_set: &'db ReaderSelectionSet<PlanVariable>,
) -> Result<(), PlanError> {
    selection_set.0.iter().try_for_each(|(alias, selection)| {
        let key = SelectableKey {
            entity,
            selectable: selection.name,
        };
        let declared = field_argument_definitions(db, client, key.entity, key.selectable)
            .clone_err()
            .map_err(InvalidDeclarationError::Lookup)?
            .len();
        let passed = selection.arguments.len();
        if passed != declared {
            return InvalidDeclarationError::ArgumentCount(ArgumentCountError {
                field: key,
                declared,
                passed,
            })
            .to::<PlanError>()
            .wrap_err();
        }
        let step_key = StepKey {
            field: key,
            arguments: selection.arguments.as_slice(),
        };
        if !step_order.contains_key(step_key.reference())
            && let Some(error) = self_selection(entered, key, alias.dereference())
        {
            return PlanError::Addressed(error.boxed()).wrap_err();
        }
        insert_selection(
            db,
            client,
            step_order,
            entered,
            step_key,
            selection.selection_set.as_ref(),
        )
    })
}

/// `Some` when `field` is one of `entered`. The error is placed on the
/// selection with `alias` in the declaration selection set of the last field
/// of `entered`.
fn self_selection(
    entered: &[SelectableKey],
    field: SelectableKey,
    alias: SelectionName,
) -> Option<WithAddress<AddressedPlanError>> {
    let position = entered.iter().position(|entered| *entered == field)?;
    let selecting = entered.last()?.dereference();
    WithAddress::new(
        AddressedPlanError::SelfSelection(SelfSelectionError {
            field,
            route: entered
                .iter()
                .skip(position + 1)
                .copied()
                .chain(std::iter::once(field))
                .collect(),
        }),
        PlanErrorAddress::Selection(SelectionAddress {
            field: selecting,
            parents: Vec::new(),
            alias,
        }),
    )
    .wrap_some()
}
```

The top-level selections of `entered.last()`'s declaration selection set are the ones `insert_selection_set` walks while that field is last: `insert_selection` pushes the field, walks its declaration selection set, and pops it. A nested selection set goes to a record plan, whose walk starts with an empty `entered`, so `parents` of a self-selection address is always empty.

### The plan memos

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, PlanError> {
    let mut step_order = IndexMap::new();
    let arguments = entrypoint_arguments(db, client, entity, selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?;
    // the rest unchanged
}

#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: RecordPlanKey,
) -> Result<NestedPlan, PlanError> {
    // body unchanged
}

/// Returns the key of each record plan that the plan of an entrypoint of
/// `client` reaches, through any number of record plans. The keys have no
/// duplicates and are in the order in which they are first reached. Returns
/// the first error of `walk_plans` when it has one.
#[memo]
pub fn record_plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<Vec<RecordPlanKey>, PlanError> {
    let walked = walk_plans(db, client);
    match walked.errors.into_iter().next() {
        Some(error) => error.wrap_err(),
        None => walked.keys.into_iter().collect::<Vec<_>>().wrap_ok(),
    }
}

/// Returns the error of each plan that `walk_plans` reaches, each once, in the
/// order in which the walk reaches them.
#[memo]
pub fn plan_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<PlanError> {
    walk_plans(db, client).errors.into_iter().collect()
}

struct WalkedPlans {
    keys: IndexSet<RecordPlanKey>,
    errors: IndexSet<PlanError>,
}

/// Walks the plan of each entrypoint of `client` in order, then each record
/// plan that an `Ok` plan reaches, in the order in which it is first reached.
/// The record plans are not walked when `growing_argument_check` is `Err`,
/// because their keys would not end.
fn walk_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> WalkedPlans {
    let mut walked = WalkedPlans {
        keys: IndexSet::new(),
        errors: IndexSet::new(),
    };
    let growing = growing_argument_check(db, client).as_ref();
    if let Err(error) = growing {
        walked.errors.insert(PlanError::Addressed(
            WithAddress::new(
                AddressedPlanError::GrowingArgument(error.item.clone().boxed()),
                error.location.clone(),
            )
            .boxed(),
        ));
    }
    entrypoint_keys(db, client)
        .iter()
        .map(|entrypoint| {
            entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable)
        })
        .for_each(|plan| match plan {
            Ok(plan) => walked.keys.extend(plan.nested_keys().cloned()),
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        });
    if growing.is_ok() {
        let mut planned = 0;
        while let Some(key) = walked.keys.get_index(planned).cloned() {
            match nested_record_plan(db, client, key) {
                Ok(record_plan) => walked.keys.extend(record_plan.steps.nested_keys().cloned()),
                Err(error) => {
                    walked.errors.insert(error.clone());
                }
            }
            planned += 1;
        }
    }
    walked
}
```

`record_plan_keys` returns the same first error as today: the growing argument error, else the first entrypoint's error, else the first record plan's error. It now plans every entrypoint before returning an error, where today it stops at the first failing one.

`plan_errors` is called by `plan_errors_in_file`. `record_plan_keys` is called by `typescript_artifacts::generate_artifacts`, unchanged.

### `growing_argument_check`

```rust
// from crates/isograph_compiler/src/execution_plan.rs (after)
/// A selection in the declaration of a field, at any depth.
struct FieldSelection {
    selected: SelectableKey,
    /// The first variable that an argument of the selection holds inside a
    /// list or an object.
    wrapped_variable: Option<WrappedVariable>,
}

struct WrappedVariable {
    variable: VariableName,
    address: ArgumentAddress,
}

#[memo]
pub fn growing_argument_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<(), WithAddress<GrowingArgumentError>> {
    let selections = declared_field_keys(db, client)
        .iter()
        .map(|field| {
            let mut selections = Vec::new();
            if let Ok(Some(selection_set)) =
                selectable_reader_selection_set(db, client, field.entity, field.selectable)
            {
                push_field_selections(
                    db,
                    client,
                    field.dereference(),
                    field.entity,
                    &mut Vec::new(),
                    selection_set,
                    &mut selections,
                );
            }
            (field.dereference(), selections)
        })
        .collect::<BTreeMap<_, _>>();
    let growing = selections
        .iter()
        .flat_map(|(field, field_selections)| {
            field_selections
                .iter()
                .map(move |selection| (field, selection))
        })
        .find_map(|(field, selection)| {
            let wrapped = selection.wrapped_variable.as_ref()?;
            WithAddress::new(
                GrowingArgumentError {
                    field: field.dereference(),
                    selected: selection.selected,
                    variable: wrapped.variable,
                    route: route(
                        selections.reference(),
                        selection.selected,
                        field.dereference(),
                    )?,
                },
                PlanErrorAddress::Argument(wrapped.address.clone()),
            )
            .wrap_some()
        });
    match growing {
        Some(error) => error.wrap_err(),
        None => ().wrap_ok(),
    }
}

/// Pushes one item for each selection of `selection_set`, a selection set on
/// `entity` in the declaration of `field`, at any depth. `parents` holds the
/// alias of each selection that holds `selection_set`, outermost first.
fn push_field_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    entity: EntityName,
    parents: &mut Vec<SelectionName>,
    selection_set: &ReaderSelectionSet<VariableName>,
    selections: &mut Vec<FieldSelection>,
) {
    selection_set.0.iter().for_each(|(alias, selection)| {
        selections.push(FieldSelection {
            selected: SelectableKey {
                entity,
                selectable: selection.name,
            },
            wrapped_variable: wrapped_variable(selection.arguments.as_slice()).map(
                |(position, at)| WrappedVariable {
                    variable: at.variable,
                    address: ArgumentAddress {
                        selection: SelectionAddress {
                            field,
                            parents: parents.clone(),
                            alias: alias.dereference(),
                        },
                        position,
                        steps: at.steps,
                    },
                },
            ),
        });
        if let Some(nested) = selection.selection_set.as_ref()
            && let Ok(target) = selection_set_target(db, client, entity, selection.name)
        {
            parents.push(alias.dereference());
            push_field_selections(db, client, field, target.dereference(), parents, nested, selections);
            parents.pop();
        }
    });
}

/// The position of the first argument that holds a variable inside a list or
/// an object, and that variable. A variable that is itself an argument is not
/// inside one.
fn wrapped_variable(arguments: &[ArgumentValue<VariableName>]) -> Option<(usize, VariableAt)> {
    arguments
        .iter()
        .enumerate()
        .find_map(|(position, argument)| match argument {
            ArgumentValue::Variable(_)
            | ArgumentValue::String(_)
            | ArgumentValue::Integer(_)
            | ArgumentValue::Boolean(_)
            | ArgumentValue::Null => None,
            ArgumentValue::Object(_) | ArgumentValue::List(_) => {
                first_variable_at(argument).map(|at| (position, at))
            }
        })
}

/// A variable in a value, and the steps from the value to it.
struct VariableAt {
    variable: VariableName,
    steps: Vec<ValueStep>,
}

impl VariableAt {
    fn inside(mut self, step: ValueStep) -> Self {
        self.steps.insert(0, step);
        self
    }
}

/// The variable that `first_variable` returns, and the steps to it.
fn first_variable_at(value: &ArgumentValue<VariableName>) -> Option<VariableAt> {
    match value {
        ArgumentValue::Variable(name) => VariableAt {
            variable: name.dereference(),
            steps: Vec::new(),
        }
        .wrap_some(),
        ArgumentValue::String(_)
        | ArgumentValue::Integer(_)
        | ArgumentValue::Boolean(_)
        | ArgumentValue::Null => None,
        ArgumentValue::Object(entries) => entries.iter().find_map(|(key, entry)| {
            first_variable_at(entry).map(|at| at.inside(ValueStep::Entry(key.dereference())))
        }),
        ArgumentValue::List(items) => items.iter().enumerate().find_map(|(index, item)| {
            first_variable_at(item).map(|at| at.inside(ValueStep::Item(index)))
        }),
    }
}
```

`first_variable` stays for `compose_selection` and `selection_set_first_variable`, which ask only whether a variable is present and do not build steps.

### `FieldDeclaration.literal_start`

```rust
// from crates/isograph_compiler/src/field_declaration.rs (after)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

                .map(|()| FieldDeclaration {
                    path: source_item.path,
                    literal_start: source_item.literal_start,
                    context: source_item.context.clone(),
                    declaration: declaration.clone(),
                }),
```

### `plan_errors_in_file`

```rust
// from crates/isograph_compiler/src/plan_error.rs (new)
/// Returns each error of `plan_errors` whose address is in the declaration of
/// a field in `path`, with the span of the address, in the order of
/// `plan_errors`.
#[memo]
pub fn plan_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedPlanError>> {
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => addressed_error_in_file(db, client, path, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .collect()
}

fn addressed_error_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    error: &WithAddress<AddressedPlanError>,
) -> Option<WithFileSpan<AddressedPlanError>> {
    let field = error.location.field();
    let declaration = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()
    .ok()?;
    if declaration.path != path {
        return None;
    }
    let span = address_span(declaration.declaration.reference(), error.location.reference())?;
    WithFileSpan::new(error.item.clone(), span.in_file(declaration.literal_start)).wrap_some()
}

fn address_span(
    declaration: &SelectableDeclaration,
    address: &PlanErrorAddress,
) -> Option<LiteralSpan> {
    match address {
        PlanErrorAddress::Selection(selection) => {
            LiteralSpan(parsed_selection(declaration, selection)?.name.location).wrap_some()
        }
        PlanErrorAddress::Argument(argument) => argument_value_span(declaration, argument),
    }
}

fn parsed_selection<'a>(
    declaration: &'a SelectableDeclaration,
    address: &SelectionAddress,
) -> Option<&'a Selection> {
    let selection_set = address.parents.iter().try_fold(
        declaration.selection_set.as_ref()?.item.reference(),
        |selection_set, parent| {
            selection_with_alias(selection_set, parent.dereference())?
                .selection_set
                .as_ref()
                .map(|nested| nested.item.reference())
        },
    )?;
    selection_with_alias(selection_set, address.alias)
}

/// The alias is the one that `reader_selection_set` gives the selection.
fn selection_with_alias(selection_set: &SelectionSet, alias: SelectionName) -> Option<&Selection> {
    items_that_parsed(selection_set.0.reference())
        .map(|selection| selection.item.reference())
        .find(|selection| {
            selection
                .reader_alias
                .as_ref()
                .unwrap_or(selection.name.reference())
                .item
                .0
                == alias
        })
}

fn argument_value_span(
    declaration: &SelectableDeclaration,
    address: &ArgumentAddress,
) -> Option<LiteralSpan> {
    let argument = parsed_selection(declaration, address.selection.reference())?
        .arguments
        .as_ref()?
        .item
        .0
        .get(address.position)?
        .item
        .as_ref()
        .ok()?;
    let value = address
        .steps
        .iter()
        .try_fold(argument.item.item.0.reference(), |value, step| {
            value_at_step(value, step.dereference())
        })?;
    LiteralSpan(value.location).wrap_some()
}

fn value_at_step(
    value: &WithSpan<NonConstantValue>,
    step: ValueStep,
) -> Option<&WithSpan<NonConstantValue>> {
    match (value.item.reference(), step) {
        (NonConstantValue::Object(object), ValueStep::Entry(key)) => {
            items_that_parsed(object.0.reference())
                .find(|entry| entry.item.name.item.0 == key)
                .map(|entry| entry.item.value.reference())
        }
        (NonConstantValue::List(list), ValueStep::Item(index)) => list
            .0
            .get(index)?
            .item
            .as_ref()
            .ok()
            .map(|slot| slot.item.item.value.reference()),
        (NonConstantValue::Object(_), ValueStep::Item(_))
        | (NonConstantValue::List(_), ValueStep::Entry(_))
        | (
            NonConstantValue::Variable(_)
            | NonConstantValue::String(_)
            | NonConstantValue::Integer(_)
            | NonConstantValue::Boolean(_)
            | NonConstantValue::Null(_),
            _,
        ) => None,
    }
}
```

The position of an argument and the index of a list item index the parser's slots directly. `ReaderSelectionSet` holds a selection only when every argument, entry and item of it parsed (`reader_selection` and `argument_value` call `every_item`), so the slots and the positions agree. An object entry is found by its key, which is unique, because a duplicate key is `ReaderSelectionSetError::DuplicateObjectKey`.

`addressed_error_in_file` returns `None` for an error whose field is declared in another file. It also returns `None` when the walk misses, which does not happen (decision 6).

### `CompilerError::Plan`

```rust
// from crates/isograph_compiler/src/compiler_errors.rs (after)
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CompilerError<THostError: std::fmt::Display> {
    #[error("{0}")]
    Parse(ParseError),
    #[error("{0}")]
    Host(THostError),
    #[error("{0}")]
    Validation(ValidationError),
    #[error("{0}")]
    Plan(AddressedPlanError),
}

#[memo]
pub fn compiler_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ProfileCompilerError<TProfile>>>> {
    let parse_errors = iso_literal_parse_errors_in_file(db, client, path).as_ref()?;
    let host_errors = iso_literal_host_errors_in_file(db, client, path).as_ref()?;
    let validation_errors = iso_literal_validation_errors_in_file(db, client, path).as_ref()?;
    let plan_errors = plan_errors_in_file(db, client, path);
    parse_errors
        .iter()
        .map(|error| error.clone().map(CompilerError::Parse))
        .chain(
            host_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Host)),
        )
        .chain(
            validation_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Validation)),
        )
        .chain(
            plan_errors
                .iter()
                .map(|error| error.clone().map(CompilerError::Plan)),
        )
        .collect::<Vec<_>>()
        .wrap_some()
}
```

`lsp_diagnostics_for_file` (`crates/isograph_lsp/src/file_diagnostics.rs`) and `file_reports` (`crates/isograph_cli/src/compile.rs`) read `compiler_errors_in_file` and call `to_string` on each item. Neither changes. `compile` sees a non-empty `project_errors` and does not call `generate_artifacts`.

### Exports

```rust
// from crates/isograph_compiler/src/lib.rs (after)
mod plan_error;

pub use execution_plan::{
    DeclaredField, DeclaredFieldTarget, ExecutionPlan, ExecutionPlanStep, ExecutionPlanStepTarget,
    GrowingArgumentError, NestedPlan, PlanSelectionSet, RecordPlanKey, SelfSelectionError,
    ToStep, UndeclaredVariableError, ValueIndex, VariableTypeMismatch, composed_selection_set,
    declared_field, entrypoint_arguments, entrypoint_execution_plan, growing_argument_check,
    nested_record_plan, plan_errors, record_plan_keys,
};
pub use plan_error::{
    AddressedPlanError, ArgumentAddress, InvalidDeclarationError, PlanError, PlanErrorAddress,
    SelectionAddress, ValueStep, WithAddress, plan_errors_in_file,
};
```

### Tests

`crates/isograph_compiler/src/execution_plan.rs`:

- The existing tests that compare a plan's error with `message(..)` compare the error's `to_string()` with the same text. `an_argument_definition_that_did_not_parse_is_an_error_of_a_selection_of_the_field`, `an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error` and `the_error_of_a_record_plan_two_levels_below_an_entrypoint_is_the_error_of_the_keys` also assert that the error is `PlanError::InvalidDeclaration`.
- `a_self_selection_is_placed_on_the_selection_in_the_field_that_the_walk_was_in`: `Page { First }`, `First { Second }`, `Second { Second }`. The error's address is `Selection` with field `Second`, no parents and alias `Second`.
- `an_undeclared_variable_inside_an_object_is_placed_at_its_entry`: `Page { a: user({ id: missing }) }`. The address is `Argument` with field `Page`, alias `a`, position 0 and steps `[Entry(id)]`.
- `an_undeclared_variable_in_a_nested_selection_set_has_the_aliases_of_its_parents`: `Page { u: user(1) { f: friend(missing) } }`. The parents are `[u]` and the alias is `f`.
- `a_growing_argument_is_placed_at_the_variable_inside_the_list`: `Tree(path: Path) { children { Tree([path]) } }`. The address is `Argument` with field `Tree`, parents `[children]`, alias `Tree`, position 0, steps `[Item(0)]`.
- `plan_errors_holds_the_error_of_each_failing_entrypoint`: two entrypoints, each with an undeclared variable. `plan_errors` holds both. `record_plan_keys` is the first.

`crates/isograph_compiler/src/plan_error.rs`:

- `an_undeclared_variable_is_in_the_file_of_the_field_that_uses_it`: `src/a.ts` holds the entities, `field Query.user(id: ID)` and `entrypoint Query.Page`; `src/b.ts` holds `field Query.Page { user(missing) }`. `plan_errors_in_file` of `src/b.ts` is the error at the file span of `missing`. Of `src/a.ts` it is empty.
- `a_self_selection_is_at_the_name_of_the_selection`: the file span of the second `Second` in `field Query.Second { Second }`.
- `a_variable_inside_a_list_inside_an_object_is_at_the_variable`: `user({ ids: [1, missing] })`, the span of `missing`.
- `an_argument_count_error_is_not_placed`: `Page { name(1) }` with `field Query.name`. `plan_errors` holds `InvalidDeclaration(ArgumentCount(..))` and `plan_errors_in_file` is empty. `compiler_errors_in_file` holds the one `TooManyFieldArguments` at `1`.

`crates/isograph_lsp/src/file_diagnostics.rs`:

- `a_plan_error_is_published_at_the_selection_in_the_declaring_file`: the two files above. `lsp_diagnostics_for_file` of `src/b.ts` is one diagnostic with the undeclared variable's message at the range of `missing`. Of `src/a.ts` it is empty.

`crates/isograph_cli/src/compile.rs`:

- `project_errors_include_a_plan_error_with_its_absolute_path_and_range`: a disk file with an undeclared variable reached from an entrypoint. `project_errors` has one report with the file's absolute path, the range of the variable and the message.
- `a_plan_error_writes_nothing_until_it_is_fixed`: the compile fire writes nothing while the variable is undeclared and writes the artifacts after the fix.

## Changes in order

1. A TypeScript reserved word as an argument name is a host error at the name. Stacked on #1190.
2. Plan errors carry an address, and `compiler_errors_in_file` shows them at its span. Stacked on #1190.

The two changes do not depend on each other.
