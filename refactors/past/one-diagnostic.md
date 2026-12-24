# One diagnostic type for the errors of a project

An error in an iso literal, in a source file or in the config is a `Diagnostic`. It holds a text, a location, and what the editor offers with it. `ValidationError`, `CompilerError`, `ParseError`, `AstError` and `HostLanguage::Error` are removed. Upstream works this way (`isograph/crates/common_lang_types/src/diagnostic.rs`).

The function that finds a mistake creates its diagnostic. When a caller has to branch on the kind of mistake, the function returns a small enum that only this caller reads, and the caller turns it into a diagnostic.

Authors see the same errors as before, with the same texts, positions, quick fixes and links to earlier declarations.

The errors of the CLI process, such as a socket that cannot be opened, are not part of this change.

## The type

```rust
// from crates/common_lang_types/src/diagnostic.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic<L = Option<Location>> {
    pub message: String,
    pub location: L,
    pub code_actions: Vec<QuickFix>,
    pub related_information: Vec<RelatedInformation>,
}

/// An edit of the literal that holds the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: StringKey,
    pub span: LiteralSpan,
    pub replacement: StringKey,
    /// The declaration that the edit relies on.
    pub declaration: LiteralId,
}

/// Another place that explains the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelatedInformation {
    pub message: &'static str,
    pub literal: LiteralId,
    pub span: LiteralSpan,
}

pub type DiagnosticResult<T> = Result<T, Diagnostic>;
```

What changes in the existing `Diagnostic<E, L, A>`:

- `E`, the type of the message, is removed. The message is a `String`.
- `A`, the type of a code action, is removed. A code action is a `QuickFix`.
- `related_information` is new. It has the name and the shape that the language server protocol gives it.
- `L` stays. A check creates a `Diagnostic<LiteralSpan>`, and the position of the literal in the file is added where the error is shown, which makes it a `Diagnostic<FileSpan>`. With one location type, moving a literal would run its checks again. This is the rule "An error has a location inside its literal" in `docs-website/docs/design-docs/pico.md`.

`ClientId`, `LiteralId`, `LiteralSpan`, `FileSpan` and `IsoLiteralStartIndex` move from `isograph_compiler` to `common_lang_types`, because `QuickFix` and `RelatedInformation` use them and the parser creates diagnostics. `isograph_compiler` exports them again, so their users do not change. `QuickFix::editable_span` reads the database, so it becomes a function in `isograph_compiler`:

```rust
// from crates/isograph_compiler/src/compiler_errors.rs
pub fn editable_span<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    fix: &QuickFix,
) -> Option<FileSpan>
```

## A check creates its diagnostic

Before, a check creates a struct in an enum, and the text is in an attribute:

```rust
// from crates/isograph_compiler/src/validation.rs
None => report(
    ValidationError::UnitVariantSelection(name.item.0).with_span(nested.location),
    None,
),
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
None => report(Diagnostic::new(
    format!(
        "`{}` has no payload. Its selection set must be empty.",
        name.item.0
    ),
    LiteralSpan(nested.location),
)),
```

Every `report: &mut impl FnMut(WithSpan<ValidationError>)` becomes `report: &mut impl FnMut(Diagnostic<LiteralSpan>)`. A text that several functions use, such as "Entity `X` is not defined.", is one function that returns a `String`.

The functions that check only a name return the text, because their callers have the location: `entity_name_error`, `variant_name_error`, `variable_name_error` and `HostLanguage::selection_name_error` return `Option<String>`. The rename of the language server shows this text.

## The places that branch on an error today

### Quick fixes

`selection_diagnostic` in `validation.rs` matches the finished error to add a quick fix for two kinds of errors, and every `report` in the selection checks carries an `Option<&Selection>` for it. The check that finds the mistake adds the quick fix, and `report` loses that parameter.

```rust
// from crates/isograph_compiler/src/validation.rs
None => report(Diagnostic {
    code_actions: complete_selection
        .and_then(|selection| selection_set_removal(db, client, resolved.field, selection))
        .into_iter()
        .collect(),
    ..Diagnostic::new(
        no_target_message(resolved.field),
        LiteralSpan(nested.location),
    )
}),
```

`selection_set_removal` and `extra_argument_removal` have the bodies of the two `removal` methods in `validation/opaque_selection.rs` and `validation/extra_arguments.rs`.

### The link to an earlier declaration

`file_diagnostics.rs` in `isograph_lsp` matches `DuplicateDefinition` and looks up the earlier declaration. The check for duplicates already knows the literal that declares it, so it adds a `RelatedInformation` with the span of the name there. The text is "The earlier declaration.", as today. A name that a built-in entity has gets none, as today. The language server converts each `RelatedInformation` without knowing the error.

### The check of a value

`iso_value_check` does not know what the arguments are passed to, so it keeps `ValueError`, which `check_value.rs` reads. The nine kinds whose text does not depend on that become one:

```rust
// from crates/iso_value_check/src/value_error.rs
pub enum ValueError {
    /// An error whose text does not depend on what receives the arguments.
    Message(String),
    UndeclaredVariable(VariableName),
    VariableTypeMismatch((Parameter, IsoType)),
    MissingFieldArgument(VariableName),
    TooManyFieldArguments((usize, usize)),
}
```

`validation_error` in `check_value.rs` becomes `value_diagnostic`, which returns a `Diagnostic<LiteralSpan>`. `Callee::Field` also holds the selection that a quick fix may edit:

```rust
// from crates/isograph_compiler/src/check_value.rs
#[derive(Clone, Copy)]
pub(crate) enum Callee<'a> {
    Field(FieldCallee<'a>),
    Directive(IsographDirectiveName),
}

#[derive(Clone, Copy)]
pub(crate) struct FieldCallee<'a> {
    pub(crate) scope: Scope<'a>,
    pub(crate) field: SelectableKey,
    /// `None` when text that did not parse follows the selection.
    pub(crate) editable: Option<&'a Selection>,
}
```

### The name of an entity

`NameProblem` stays, because its reader reports an unknown name and stays silent about an invalid declaration, whose errors are reported where they are written. `UnknownEntity` holds the name, and `validation_error` becomes `message`:

```rust
// from crates/isograph_compiler/src/declaration.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(EntityName),
    InvalidDeclaration(EntityName),
}

impl NameProblem {
    pub(crate) fn message(self) -> Option<String>
}
```

### Brackets in the parser

`BracketError` stays inside the parser, because `record_unmatched_closes` reads which errors are unmatched closing brackets. `parse_iso_literal` turns each one into a diagnostic after that. `ExpectedFound`, `Expectation` and `Found` stay, because they build the text "Expected X, found Y.".

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub struct ParsedIsoLiteral {
    pub item: Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral>,
    pub errors: Vec<Diagnostic<LiteralSpan>>,
    pub tokens: Vec<RecordedToken>,
}
```

Inside the parser, `Result<T, WithSpan<AstError>>` becomes `Result<T, Diagnostic<LiteralSpan>>`.

## Errors that nothing branches on

- `TypeResolutionError` in `iso_value_check` is removed. `ArgumentDefinition::type_` is a `DiagnosticResult<IsoType>` with the same two texts.
- `StandaloneDeclarationError`, `DirectiveSetError`, `UnparsedDirectiveError`, `UncheckedArgumentsError`, `UnresolvedSelectionError`, `UnparsedSelectionError`, `InvalidGlob` and `InvalidArtifactPathError` are removed. Each is turned into a `Diagnostic` right after it is created today.
- `HostLanguage::Error` and `TypeScriptHostError` are removed. `literal_errors` returns `Vec<Diagnostic<LiteralSpan>>`.

`compiler_errors_in_file` returns `Option<Vec<Diagnostic<FileSpan>>>`. `CompilerError` and `ProfileCompilerError` are removed.

## Tests

A test that compares a variant compares the text and the part of the source that the location covers, which is what an author sees. No test is removed. The fixture suite of the language server and the CLI tests compare complete responses, and their outputs do not change in any step.

## Steps

Each step is one PR and changes no text, position or quick fix.

1. `ClientId`, `LiteralId`, the spans and `QuickFix` move to `common_lang_types`, and the parameter `A` is removed.
2. The checks add their quick fixes, and `report` loses the selection.
3. `related_information` is added, and the check for duplicates fills it.
4. `HostLanguage::Error` and `TypeScriptHostError` are removed.
5. `ValueError` has five variants. The value errors of `ValidationError` become texts.
6. The errors in declarations of entities and type parameters become texts.
7. The errors in selections, matches and field declarations become texts.
8. The errors in directives and duplicate declarations become texts. `ValidationError` is removed, and `StandaloneDeclarationError` becomes a text with it.
9. The errors that become a `Diagnostic` right after their creation are created as one: `TypeResolutionError`, `DirectiveSetError` and the others in the list above.
10. The parser returns diagnostics, and `ParseError` and `AstError` are removed.
11. `CompilerError` and the parameter `E` are removed.

From step 4 until they are removed, `CompilerError` and `ValidationError` have a variant `Message(String)` for the errors that are texts already.
