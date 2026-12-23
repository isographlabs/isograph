# The compile finds every mistake before it writes files

This doc makes `project_errors` find every mistake that would make the generated files wrong. All five steps of [literal-positions.md](literal-positions.md) and all steps of [checked-declarations.md](checked-declarations.md) land before it. Step 6 also needs [config-source.md](../config-source.md).

```ts
// src/a.ts
export const c = iso(`field Root.c`)(() => null;
```

- Before, `isograph compile` succeeds. The compiler reads the literals that it can find and says nothing about the rest of the file. A `loadable` that it cannot find loses its generated files.
- After, the compile fails with "This file has a syntax error, so isograph cannot read all of its literals: Expected ',', got ';'." No generated file changes.

`project_errors` is the one pass that decides whether the compiler writes files. "Errors" in [pico.md](../../../docs-website/docs/design-docs/pico.md) says that no other function guards against a mistake. That is safe only when the pass misses nothing. Today it misses the cases below. In most of them the compile succeeds, and the author gets an error from TypeScript, from a bundler or at run time.

Upstream has the same single pass. `validate_entire_schema` (isograph `crates/isograph_schema/src/validate.rs:32`) runs before generation (`crates/artifact_content/src/generate_artifacts.rs:106`).

## The steps

Each step is one PR and closes one gap. Step 4 needs step 3, and step 7 is written for the extensions of step 8. No other step needs another.

1. Every declaration of an entity is checked.
2. A field that selects itself is an error without a `loadable`.
3. The compiler reports what the SWC and Babel transforms reject.
4. A syntax error that hides literals is an error.
5. Names whose folders differ only in case are an error.
6. An output directory outside of the project is an error.
7. A source file that an import cannot reach is an error.
8. `.mts`, `.mjs`, `.cts` and `.cjs` files are source files.

Steps 2 and 4 matter most. Step 2 finds a cycle in 9,640 of 20,000 random projects in which there is no error today. Step 4 stops the compiler from deleting the files of a `loadable` that it did not find.

## 1. Every declaration of an entity is checked

```text
struct A(Number)
struct A { x: Missing, x: Number }
```

- Before: only "Entity `A` is defined more than once."
- After: also that `Missing` is not defined, and that the record declares `x` more than once.

```rust
// from crates/isograph_compiler/src/validation.rs, before, in item_validation_errors
            duplicate_entity_error(db, literal, declaration.name)
                .map_or_else(
                    || crate::declaration::declaration_errors(db, client, declaration),
                    Postfix::wrap_vec,
                )
                .into_iter()
// after
            duplicate_entity_error(db, literal, declaration.name)
                .into_iter()
                .chain(crate::declaration::declaration_errors(
                    db,
                    client,
                    declaration,
                ))
```

No existing test changes.

## 2. A field that selects itself is an error without a `loadable`

```text
field User.A { A }
```

- Before: no error, unless a `loadable` reaches `User.A`.
- After: "`User.A` selects itself on the same record: `User.A` selects `User.A`."

No `loadable` can ever use the field, so the declaration is wrong by itself. The check walks the declarations and not the plans:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The errors for which the plans of `client` have no end.
#[memo]
pub fn plan_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<WithAddress<AddressedPlanError>> {
    let cycles = self_selection_errors(db, client)
        .iter()
        .map(|error| error.clone().map(AddressedPlanError::SelfSelection));
    let growing = growing_argument_check(db, client)
        .iter()
        .map(|error| error.clone().map(AddressedPlanError::GrowingArgument));
    cycles.chain(growing).collect()
}

/// One error for each selection that closes a cycle.
#[memo]
pub fn self_selection_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<WithAddress<SelfSelectionError>> {
    let mut walk = SelfSelectionWalk::default();
    for field in declared_field_keys(db, client) {
        walk.enter(db, client, field.dereference());
    }
    walk.errors
}

#[derive(Default)]
struct SelfSelectionWalk {
    /// Each field selects the next one on the same record.
    entered: Vec<SelectableKey>,
    left: BTreeSet<SelectableKey>,
    errors: Vec<WithAddress<SelfSelectionError>>,
}

impl SelfSelectionWalk {
    fn enter<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) {
        if self.left.contains(field.reference()) {
            return;
        }
        self.entered.push(field);
        for (address, selected) in fields_on_same_record(db, client, field) {
            match self_selection(self.entered.as_slice(), address, selected.dereference()) {
                Some(error) => self.errors.push(error),
                None => self.enter(db, client, selected.dereference()),
            }
        }
        self.entered.pop();
        self.left.insert(field);
    }
}

/// The fields that the declaration of `field` selects on its own record.
/// Validation reports a selection that has no field.
#[memo]
pub fn fields_on_same_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Vec<(SelectionAddress, SelectableKey)> {
    let mut fields = Vec::new();
    if let Some(literal) = field_literal(db, client, field)
        && let Some(Ok(selection_set)) = literal.item.selection_set.as_ref()
        && let Ok(record) = field_parent(db, client, field)
    {
        push_fields_on_same_record(
            selection_set.item.reference(),
            &mut Vec::new(),
            &mut |parents, alias, selection| {
                let name = selection.name.item.0.unchecked_conversion();
                if let Some((selected, _)) = selected_field(db, client, record, name) {
                    let address = SelectionAddress {
                        field,
                        parents: parents.to_vec(),
                        alias,
                    };
                    fields.push((address, selected));
                }
            },
        );
    }
    fields
}

/// `push` receives the aliases of the enclosing selection sets, outermost
/// first, and the first selection with each alias.
fn push_fields_on_same_record(
    selection_set: &SelectionSet,
    parents: &mut Vec<SelectionStep>,
    push: &mut impl FnMut(&[SelectionStep], SelectionName, &Selection),
) {
    let mut seen = BTreeSet::new();
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        let Some(alias) = selection.item.response_name().map(|name| name.item.0) else {
            return;
        };
        if !seen.insert(alias) {
            return;
        }
        match selection.item.item.item.reference() {
            SelectionItem::Field(field) => push(parents, alias, field),
            SelectionItem::SelectionSet(set) => {
                parents.push(SelectionStep::Alias(alias));
                push_fields_on_same_record(set, parents, push);
                parents.pop();
            }
            SelectionItem::Variant(_) => {}
        }
    });
}
```

`self_selection` keeps its message and its route, and takes the address in place of the aliases:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// `Some` when `field` is one of `entered`. `address` is the selection of
/// `field` in the declaration of the last field of `entered`.
fn self_selection(
    entered: &[SelectableKey],
    address: &SelectionAddress,
    field: SelectableKey,
) -> Option<WithAddress<SelfSelectionError>>;
```

`growing_argument_check` returned the first growing argument of the project, and now returns all of them:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
pub fn growing_argument_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<(), WithAddress<Box<GrowingArgumentError>>>
// after
) -> Vec<WithAddress<Box<GrowingArgumentError>>>
```

Its body uses `filter_map` and `collect` where it used `find_map`.

The planner loses `entered`, `parents` and its own check for cycles:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Returns the plan of `loadable entity.selectable`. The last value of the
/// plan is the value of the loadable's field. The walk ends only when
/// `plan_errors` is empty.
#[memo]
pub fn loadable_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<ExecutionPlan> {
    let mut step_order = StepOrder::default();
    let arguments = loadable_arguments(db, client, field).clone_err()?;
    insert_selection(
        db,
        client,
        &mut step_order,
        StepKey {
            field,
            arguments: arguments.as_slice(),
        },
        None,
    )?;
    let (plan, _) = steps(db, step_order);
    plan.wrap_ok()
}
```

The walk of the planner has no end when a field selects itself. The compiler generates files only after `project_errors` is empty, so the planner does not check this again. The test helpers `plan_of` and `keys_of` ask `plan_errors` first.

`composed_selection_set`, `nested_record_plan` and `record_plan_keys` also return a `DiagnosticResult`. `ArgumentCountError` becomes a `Diagnostic` where it is found. Nothing matches on the kind of the error, so `PlanError`, `InvalidDeclarationError`, `walk_plans` and `WalkedPlans` are deleted. Each item of `plan_errors` then has an address:

```rust
// from crates/isograph_compiler/src/plan_error.rs, before, in plan_errors_by_file
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => literal_of_error(db, client, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
// after
    plan_errors(db, client)
        .iter()
        .filter_map(|error| literal_of_error(db, client, error))
```

What also changes for the author:

- A cycle of two fields with a `loadable` on each has one error, where it had two.
- A cycle is reported when another selection of the same set is `b extra`.

In 20,000 random projects, each of the 7,087 with a cycle error today keeps one. All of the 2,722 projects without an error generate their files.

Tests that change:

- The tests that used `page_plan_error` ask `self_selection_errors` or `plan_errors(..).first()` for the error and its address. The helpers `page_plan_error` and `address` are deleted.
- Four tests lose their assertion on `PlanError::InvalidDeclaration` and keep the one on the message: `an_argument_definition_that_did_not_parse_is_an_error_of_a_selection_of_the_field`, `a_loadable_on_a_field_that_is_not_defined_is_a_lookup_error`, `the_error_of_a_record_plan_two_levels_below_a_loadable_is_the_error_of_the_keys` and `an_argument_count_error_is_reported_once_by_validation`.
- `plan_errors_holds_the_error_of_each_failing_loadable` is deleted.
- `plan_error::a_mistake_in_a_match_does_not_hide_a_growing_argument` moves the recursive selection into the arm, because it is a cycle where it is now.

## 3. The compiler reports what the SWC and Babel transforms reject

Before, each of these passes the compiler and fails in both transforms. After, the compiler reports it:

- ``iso(`entity User`)`` without a call: "An entity literal must be called with no arguments, like iso(`entity Name`)<BackingType>()."
- ``const c = iso(`struct C(Number)`)``: "A struct literal must be a statement, like iso(`struct Name(String)`);", and the same for an enum.
- ``iso(`field Root.c`)(() => null, 1)``, ``iso(`field Root.c`)()`` and ``iso(`field Root.c`)(...f)``: "A field literal must be called with exactly one argument, its function."
- ``iso(`field Root.${name}`)``, `iso("field Root.c")` and `iso()`: "`iso` takes one template literal without substitutions."

`TypeScriptHostError` gets one unit variant for each message: `EntityCall`, `StructPosition`, `EnumPosition`, `FieldArguments` and `NoTemplateLiteral`.

```rust
// from crates/typescript_artifacts/src/lib.rs, after
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptLiteralContext {
    pub const_export_name: Option<ConstExportName>,
    pub call: IsoCall,
    pub associated_js_function: AssociatedJsFunction,
    /// `None` in a statement with a syntax error.
    pub position: Option<LiteralPosition>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AssociatedJsFunction {
    Present,
    /// The result of `iso` is not called.
    Absent,
    /// The result of `iso` is called without arguments.
    NoArguments,
    /// The result of `iso` is called with several arguments or with a spread.
    OtherArguments,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LiteralPosition {
    Statement,
    Expression,
}
```

The last error belongs to no literal, so the extraction returns errors next to the literals:

```rust
// from crates/isograph_compiler/src/host_language.rs, after
pub struct ExtractedIsoLiterals<THost: HostLanguage> {
    pub literals: Vec<IsoLiteralExtraction<THost>>,
    /// The errors that belong to no literal.
    pub errors: Vec<WithFileSpan<THost::Error>>,
}

    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self>;
```

`ExtractedIsoLiterals` implements `PartialEq` and `Eq` by hand, as `IsoLiteralExtraction` does. The private `extract_iso_literals` returns `Option<ExtractedIsoLiterals<..>>`. `iso_literals_in_file`, `iso_literal_starts_in_file` and `editable_calls` read its `literals`. The test hosts in `isograph_compiler/src/test_profile.rs` and `isograph_cli/src/watch.rs` return no errors.

```rust
// from crates/isograph_compiler/src/iso_literals.rs, after, in iso_literal_host_errors_in_file
        .chain(
            extract_iso_literals(db, client, path)
                .as_ref()?
                .errors
                .iter()
                .cloned(),
        )
        .collect::<Vec<_>>()
        .wrap_some()
```

`visit_iso_calls`, `recover_iso_calls` and `IsoCalls` pass a `FoundCall` to `visit`:

```rust
// from crates/isograph_extract_typescript/src/formatting.rs
pub(super) enum FoundCall {
    Literal((FileSpan, TypeScriptLiteralContext)),
    /// A call of `iso` without one template literal without substitutions.
    NoLiteral(FileSpan),
}

    /// `expr` is not a call for which `literal` is `Some`.
    fn call_without_literal(&self, expr: &Expr) -> Option<FileSpan> {
        let (callee, span) = match expr {
            Expr::Call(call) => {
                let Callee::Expr(callee) = call.callee.reference() else {
                    return None;
                };
                (callee.as_ref(), call.span)
            }
            Expr::TaggedTpl(tagged) => (tagged.tag.as_ref(), tagged.span),
            _ => return None,
        };
        self.is_iso(callee)
            .map(|()| FileSpan(Span::new(span.lo.0, span.hi.0)))
    }
```

`expression` gets the parameter `position: LiteralPosition`. When it finds no literal, it passes `FoundCall::NoLiteral` for the span of `call_without_literal`. `is_iso(&self, callee: &Expr) -> Option<()>` is the test for the name and the binding that `literal` has today. `visit_expr` calls `expression` with `LiteralPosition::Expression`, and the new `visit_expr_stmt` calls it with `LiteralPosition::Statement`. `recover_tokens` gives `position: None`. `visit_iso_calls` returns early when the file does not contain `iso`. Today it returns early when the file has no backtick, and then it does not find `iso()`.

```rust
// from crates/isograph_extract_typescript/src/formatting.rs, after, in expression
            let associated_js_function = match outer.args.as_slice() {
                [] => AssociatedJsFunction::NoArguments,
                [argument] if argument.spread.is_none() => AssociatedJsFunction::Present,
                _ => AssociatedJsFunction::OtherArguments,
            };
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs
/// `None` for a tagged template, which has its own error, and for a call in a
/// statement with a syntax error.
fn entity_call_error(
    context: TypeScriptLiteralContext,
    body: Option<&Result<WithSpan<EntityBody>, MissingBody>>,
) -> Option<TypeScriptHostError> {
    let (IsoCall::FunctionCall, Some(position)) = (context.call, context.position) else {
        return None;
    };
    let not_a_statement = match body {
        None | Some(Err(MissingBody::Entity)) => {
            return match context.associated_js_function {
                AssociatedJsFunction::NoArguments => None,
                AssociatedJsFunction::Present
                | AssociatedJsFunction::Absent
                | AssociatedJsFunction::OtherArguments => {
                    TypeScriptHostError::EntityCall.wrap_some()
                }
            };
        }
        Some(Err(MissingBody::Enum)) => TypeScriptHostError::EnumPosition,
        Some(Err(MissingBody::Struct)) => TypeScriptHostError::StructPosition,
        Some(Ok(body)) => match body.item {
            EntityBody::Enum(_) => TypeScriptHostError::EnumPosition,
            EntityBody::Wrapper(_) | EntityBody::Record(_) => TypeScriptHostError::StructPosition,
        },
    };
    match (position, context.associated_js_function) {
        (LiteralPosition::Statement, AssociatedJsFunction::Absent) => None,
        _ => not_a_statement.wrap_some(),
    }
}
```

In `literal_errors`, `FieldArguments` is reported for `NoArguments` and `OtherArguments`, next to `MissingAssociatedFunction` for `Absent`.

An alias of `iso` and `iso?.()` stay as they are.

Tests that change: the constant `CLEAN` in `isograph_cli/src/state.rs` and the fixtures of four tests in `isograph_lsp/src/file_diagnostics.rs` export ``iso(`entity User`)`` without a call. They get `<null>()`. The LSP fixture `host-errors` gets new diagnostics. The tests of `isograph_extract_typescript` that call `extract_iso_literals_from_text` read `.literals` of its result.

## 4. A syntax error that hides literals is an error

The example at the top shows the change. The error is only for a file of which SWC makes no tree, and only when the file has the identifier `iso`. SWC recovers from many other syntax errors, such as a missing semicolon, and these give no error. A file that does not use isograph never stops the compile. The compiler still reads the literals that it can find, so the editor keeps its answers.

```rust
// from crates/isograph_extract_typescript/src/formatting.rs
pub(super) enum HostFileError {
    TooLarge,
    /// SWC made no tree of the file.
    NoTree(WithFileSpan<String>),
    /// SWC made a tree in which whole declarations can be missing.
    PartialTree(String),
}
```

`visit_iso_calls` returns `Result<(), HostFileError>`. Today it drops the position of the error.

```rust
// from crates/isograph_extract_typescript/src/formatting.rs
/// `Some` when the file has the identifier `iso`.
pub(super) fn iso_identifier(path: &Path, contents: &str) -> Option<()> {
    let input = input(contents).ok()?;
    Lexer::new(syntax(path), Default::default(), input, None)
        .any(|token| &contents[token.span.lo.0 as usize..token.span.hi.0 as usize] == "iso")
        .to_option()
}
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after, in extract_iso_literals_from_text
        if let Err(error) =
            formatting::visit_iso_calls(path, contents, IsoImports::AnySource, &mut collect)
        {
            formatting::recover_iso_calls(path, contents, collect);
            if let HostFileError::NoTree(error) = error
                && formatting::iso_identifier(path, contents).is_some()
            {
                errors.push(WithFileSpan::new(
                    TypeScriptHostError::HostSyntax(error.item),
                    error.location,
                ));
            }
        }
```

`HostSyntax(String)` is a variant of `TypeScriptHostError`.

I checked the rule in two ways. Of 28 valid files with unusual syntax, only a Flow file that uses `iso` gets the error. Of 5,843 files with one broken token, 4,806 have an error, 1,012 lose nothing, and 25 lose a literal without an error. Of these 25, 16 are valid TypeScript, such as `iso=(...)`.

Tests that change: `file_diagnostics::a_surrogate_pair_before_the_literal_adds_two_to_the_start_character` has a fixture with a syntax error, which is corrected. The LSP fixtures `host-errors` and `host-recovery` get the new diagnostic.

## 5. Names whose folders differ only in case are an error

```text
field Root.name
field Root.Name
```

- Before: no error. The fields have the files `Root/fields/name/param_type.ts` and `Root/fields/Name/param_type.ts`. On a file system that ignores case, which is the default on macOS and Windows, these are one file, and the second replaces the first.
- After: "The generated folders of `Root.name` and `Root.Name` differ only in upper and lower case." at `name`.

`B<Pet>.v` next to `B<PET>.v` has the same problem and gets the same error. So does `Pet.b` next to `PET.a`. No two of their files have one path, but the folder on disk has one of the two names, and `tsc` rejects the import of the other: "Already included file name differs only in casing" (TS1261). `entity PET` without fields next to `Pet` generates no folder and gets no error.

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The generated folders of `{field}` and `{earlier}` differ only in upper and lower case.")]
pub struct CaseCollisionError {
    pub field: SelectableKey,
    pub earlier: SelectableKey,
}

/// The folder of the parent, and the folder of the field in it.
fn folder_names(field: SelectableKey) -> [String; 2] {
    [field.entity().to_string(), field.to_string()].map(|folder| folder.to_lowercase())
}

/// The first field, in the order of `declared_field_keys`, of each generated
/// folder. The name of the folder is in lower case.
#[memo]
pub fn first_field_of_each_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<String, SelectableKey> {
    let mut folders = BTreeMap::new();
    declared_field_keys(db, client)
        .iter()
        .flat_map(|field| folder_names(field.dereference()).map(|folder| (folder, field)))
        .for_each(|(folder, field)| {
            folders.entry(folder).or_insert(field.dereference());
        });
    folders
}

/// A field whose generated folder has the same name in lower case.
pub(crate) fn case_collision<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<CaseCollisionError> {
    let folders = first_field_of_each_folder(db, client);
    let [parent, own] = folder_names(field).map(|folder| folders.get(folder.as_str()));
    let earlier = parent
        .filter(|earlier| earlier.entity() != field.entity())
        .or(own.filter(|earlier| earlier.dereference() != field.reference()))?
        .dereference();
    CaseCollisionError { field, earlier }.wrap_some()
}
```

The first of two keys in the order of `declared_field_keys` keeps the name, and the later one gets the error. That order puts upper case first.

`ValidationError` gets the variant `CaseCollision(CaseCollisionError)`. `selectable_declaration_errors` reports it on the name of the field, after the overlaps:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in selectable_declaration_errors
        problems.extend(case_collision(db, client, candidate.key).map(|error| {
            literal_diagnostic(
                ValidationError::CaseCollision(error).with_span(declaration.name.location),
            )
        }));
```

Upstream also puts the type and field names in its paths, and I found no check there. No existing test changes.

## 6. An output directory outside of the project is an error

```json
{ "source_files": ["src/**/*"], "output_directory": "../generated" }
```

- Before: no file is written, `isograph errors` prints no error, and only the log has the reason.
- After: "`output_directory` must be inside the directory of the config, but is `../generated`."

I ran the compiler, both transforms and `tsc` on each form:

- `../generated` and an absolute path fail in the compiler, because `source_from_artifact_folder` finds no relative path from the folder to a source file. SWC handles both. Babel handles `../generated` and turns an absolute path into a wrong import. After this step both are errors.
- `.`, `./src` and `src/../gen` are inside the project. For `.` the generated imports do not resolve today, and for `src/../gen` no file is written. After this step they work.

`../generated` is an error and not a supported path, because the generated imports would contain the name of the directory of the config. That name can differ from one checkout to the next.

```rust
// from crates/isograph_compiler/src/project_config.rs, before, in CompilerConfig::parse
            artifact_folder: config.output_directory.map(|directory| {
                directory
                    .join(ISOGRAPH_FOLDER)
                    .to_string_lossy()
                    .intern()
                    .to()
            }),
// after
            artifact_folder: config
                .output_directory
                .map(|directory| artifact_folder_in(directory.as_path()))
                .transpose()?,
```

```rust
// from crates/isograph_compiler/src/project_config.rs
/// The folder without `.` and `..`. `Err` when it is not in the directory of
/// the config.
fn artifact_folder_in(
    output_directory: &Path,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    let mut folder = PathBuf::new();
    output_directory
        .components()
        .try_for_each(|component| match component {
            Component::Normal(name) => {
                folder.push(name);
                ().wrap_some()
            }
            Component::CurDir => ().wrap_some(),
            Component::ParentDir => folder.pop().to_option(),
            Component::RootDir | Component::Prefix(_) => None,
        })
        .ok_or_else(|| {
            Diagnostic::new(
                format!(
                    "`output_directory` must be inside the directory of the config, but is `{}`.",
                    output_directory.display()
                ),
                None,
            )
        })?;
    folder
        .join(ISOGRAPH_FOLDER)
        .to_string_lossy()
        .intern()
        .to::<RelativePathToArtifactFolder>()
        .wrap_ok()
}
```

`project_errors` reports the error first and without a location, as every error of the config. No existing test changes. After this step, a failed generation is a defect of the compiler.

## 7. A source file that an import cannot reach is an error

```text
src/a.ts    export const x = iso(`field Root.x`)(() => null)
src/a.tsx   export const y = iso(`field Root.y`)(() => null)
```

- Before: no error. The generated files import `src/a` for both fields. TypeScript finds `a.ts`, and `tsc` says that it does not export `y` (TS2305).
- After: "An import of this file without its extension finds `src/a.ts`." at `y`.

An import of `./a.jsx` would find `a.tsx` in `tsc` and esbuild, but not in webpack with its default settings, so the generated import cannot name the file.

The check needs the other files of the project, which `literal_errors` does not receive:

```rust
// from crates/isograph_compiler/src/host_language.rs, after, in HostLanguage
    /// The errors of `literal` that depend on other source files.
    fn project_errors<TProfile: CompilationProfile<HostLanguage = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _path: RelativePathToSourceFile,
        _literal: &IsoLiteral<Self::LiteralContext>,
        _parsed: &ParsedIsoLiteral,
    ) -> Vec<WithLiteralSpan<Self::Error>> {
        Vec::new()
    }
```

```rust
// from crates/isograph_compiler/src/iso_literals.rs, before, in iso_literal_host_errors_in_file
            TProfile::HostLanguage::literal_errors(literal, parsed)
                .into_iter()
// after
            TProfile::HostLanguage::literal_errors(literal, parsed)
                .into_iter()
                .chain(TProfile::HostLanguage::project_errors(
                    db, client, path, literal, parsed,
                ))
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after, in HostLanguage for TypeScriptHostLanguage
    fn project_errors<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
        _literal: &IsoLiteral<TypeScriptLiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithLiteralSpan<TypeScriptHostError>> {
        let name = match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => selectable.name.location,
            Ok(IsoLiteralItem::Entity(entity)) if entity.body.is_none() => entity.name.location,
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Loadable(_)) | Err(_) => {
                return Vec::new();
            }
        };
        typescript_artifacts::file_imported_instead(db, client, path)
            .map(|other| {
                WithLiteralSpan::new(TypeScriptHostError::OtherFileImported(other), LiteralSpan(name))
            })
            .into_iter()
            .collect()
    }
```

```rust
// from crates/typescript_artifacts/src/project.rs
/// The source file that an import of `path` finds before `path`.
pub fn file_imported_instead<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<RelativePathToSourceFile> {
    let files = source_file_paths(db, client);
    let written = Path::new(path.lookup());
    let extension = written.extension().and_then(OsStr::to_str)?;
    // TypeScript looks for a file in this order.
    [
        ["ts", "tsx", "js", "jsx"].as_slice(),
        &["mts", "mjs"],
        &["cts", "cjs"],
    ]
    .into_iter()
    .find(|extensions| extensions.contains(&extension))?
    .iter()
    .take_while(|earlier| earlier.dereference() != extension.reference())
    .find_map(|earlier| {
        let other = written.with_extension(earlier);
        files
            .iter()
            .find(|file| Path::new(file.lookup()) == other)
            .copied()
    })
}
```

`OtherFileImported(RelativePathToSourceFile)` is a variant of `TypeScriptHostError`. The generated files import a source file only for a field and for an entity without a body, so only these get the error. Until step 8, the last two lists of extensions match no source file. No existing test changes.

## 8. `.mts`, `.mjs`, `.cts` and `.cjs` files are source files

```text
src/a.mts   export const x = iso(`field Root.x`)(() => null)
```

- Before: no file is generated and no error is given, because `should_include_source_file` skips the extension.
- After: the files are generated, and they import `src/a.mjs`.

An import without an extension does not find an `.mts` file. TypeScript finds `a.mts` as `a.mjs`, and `a.cts` as `a.cjs`:

```rust
// from crates/typescript_artifacts/src/project.rs
/// The path with which an import finds the file `path`. TypeScript finds
/// `a.mts` only as `a.mjs`, and `a.cts` only as `a.cjs`.
fn import_path(path: &Path) -> PathBuf {
    let extension = match path.extension().and_then(OsStr::to_str) {
        Some("mts" | "mjs") => "mjs",
        Some("cts" | "cjs") => "cjs",
        _ => "",
    };
    path.with_extension(extension)
}
```

In `source_from_artifact_folder`, `import_path(Path::new(path.lookup()))` replaces `Path::new(path.lookup()).with_extension("")`.

```rust
// from crates/isograph_extract_typescript/src/lib.rs, before, in should_include_source_file
            Some("ts" | "tsx" | "js" | "jsx") => IncludeFile::Include,
// after
            Some("ts" | "tsx" | "js" | "jsx" | "mts" | "mjs" | "cts" | "cjs") => {
                IncludeFile::Include
            }
```

`syntax` in `formatting.rs` reads `mjs` and `cjs` with the settings for `js`. I checked the import with `tsc`, esbuild and Vite, which find the file. webpack needs `resolve.extensionAlias` for it.

One test changes. `memo_tests::should_include_source_file_includes_ts_tsx_js_jsx` asserts today that `.mjs` and `.mts` are skipped, and asserts after this step that they are included. Upstream reads only the first four extensions (`crates/isograph_compiler/src/read_files.rs:27`).

## New tests

Each example with a "Before" and an "After", and each item under "What also changes for the author", becomes one test of the exact list of errors. Step 6 has a table for `artifact_folder_in` with `gen`, `.`, `./src`, `src/../gen`, `../gen`, `src/../../gen` and `/gen`. Step 8 has one for `import_path`.

## Known limits

- In step 4, 9 of the 5,843 broken files lose a literal, have a syntax error and get no error, because SWC makes a tree of them. Examples are a string that does not end and `iso)(`. TypeScript reports these files.
- In step 5, a field on every entity, such as `field<T> T.id`, that is selected on `PET` and on `Pet` could generate folders for both. I did not test this.
- `enum E { A }, B }` and `struct P<T>, U>(T)` are complete for the parser up to the bracket in the wrong place. The parse error stops the compile, so no wrong file is written.

## Decisions for the owner

- A TypeScript syntax error stops the compile when it hides literals (step 4). I hold this, because the compiler can otherwise delete the files of a `loadable` that it did not find. The cost is that the editor shows the error twice, once from TypeScript and once from isograph.
- Names whose folders differ only in case are an error (step 5). I hold this over a path that encodes the case, because both transforms compute the path of a `loadable` from the name. The cost is that a component `User.Name` cannot stand next to a value `User.name`.
- `Pet.b` next to `PET.a` is also an error (step 5), although no two files have one path. I hold this, because `tsc` rejects the generated files on macOS and Windows. The cost is that such a project fails on Linux too, where it works today.
- `.mts` and the three similar extensions become source files (step 8). I hold this over an error, because the generated import works in every tool that I tried except webpack with its default settings. The cost is that a test states the opposite today, so the exclusion was deliberate, and I found no reason for it.
