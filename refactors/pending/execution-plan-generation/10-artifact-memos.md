# Step 10: every artifact is a memo, and a selection is resolved where it is read

Overview: [overview.md](overview.md). This step reworks [04-execution-plan-model.md](04-execution-plan-model.md) (PR 1039, `epg/04-execution-plan-model`) and [05-typescript-artifacts.md](05-typescript-artifacts.md) (PR 1040, `epg/05-typescript-artifacts`). The user decided that the rework is folded into those two PRs. "Order of the changes" says which change goes into which PR.

After this step:

- Each generated file is the result of one memo, keyed by the entity and field that the file is for. A compile after an edit re-invokes only the memos whose inputs changed.
- No function builds a description of the whole project. `SourceDeclarations`, `DeclaredEntity`, `DeclaredEntrypoint` and `source_declarations` are deleted.
- `HostLanguage::generate_artifacts` takes the database and the client.
- A field's braces are stored as written, without spans, and without looking up any field that they select. A selection is looked up by the function that needs the answer.
- The plan of one record is a memo, keyed by the record's entity and by the braces that are read on the record.
- Every function of this step returns `DiagnosticResult<T>`. `DeclaredFieldError`, `ExecutionPlanError`, `ArtifactError`, `ArtifactFormatError`, `TypeScriptGenerationError`, `FieldDirectiveSetError` and the associated type `HostLanguage::GenerationError` are deleted.
- The config is a singleton source in the database, and a memo returns its artifact folder.

## What the user does and sees

The user runs the compiler as before. The files it writes for a supported project are byte for byte the files PR 1040 writes.

When `project_errors` is not empty, or any artifact memo returns an error, the compiler writes no file and deletes no file in the artifact folder, and logs the error. This is unchanged.

An error of this step is logged as the message of its `Diagnostic`. The messages that change are listed in "Existing properties this step alters".

A compile after an edit does less work. Editing the body of a resolver re-invokes the lookups that read every literal, and re-invokes no artifact memo and no `record_plan`. Editing the braces of one field re-invokes that field's `param_type.ts` memo, the record plans that read those braces, the record plans above them, and the `execution_plan.ts` memo of each entrypoint that reaches the field.

## Rules this design follows

The user set these rules for this step.

- A function is a memo unless this doc states a reason it is not. Each function that stays plain has its reason next to it.
- A function returns `Err` only for what the function itself needs. A caller unwraps a memo's `Result` with `?` only when the caller needs the `Ok` value. `declared_field` does not fail because a selection in the field's braces does not resolve. The plan of entrypoint `A` does not fail because field `B`, which `A` does not reach, is broken.
- No struct exists without a reader.
- Every error is a `Diagnostic`. An error enum stays only when production code matches on its variants.
- The compiler writes nothing and deletes nothing when any artifact fails.

## Existing properties this step alters

- `HostLanguage::generate_artifacts` takes `db` and `client`. In PR 1040 it takes `artifact_folder: &Path` and `&SourceDeclarations<Self::LiteralContext>`.
- `HostLanguage::GenerationError` is deleted. The method returns `DiagnosticResult`.
- `SourceDeclarations`, `DeclaredEntity`, `DeclaredEntrypoint` and `source_declarations` are deleted.
- `DeclaredFieldError`, `ExecutionPlanError`, `FieldDirectiveSetError`, `ArtifactError`, `ArtifactFormatError` and `TypeScriptGenerationError` are deleted. Code that reads an error of this step cannot branch on the kind of error. It can read the message.
- `DeclaredField` loses `key`, `path`, `context` and `data`, and gains `variables`. It is no longer generic over the literal context. `declared_field` no longer returns an error for a field that declares variables, or for anything inside the field's braces.
- `ReaderSelection` loses `field` and `kind`, and gains `name`, `arguments` and `selection_set`. `ReaderSelectionKind` is deleted. `ReaderSelectionSet` and `ReaderSelection` move from `execution_plan.rs` to `field_declaration.rs`.
- `field_directive_set` returns `DiagnosticResult<SelectableDeclarationDirectiveSet>`.
- `entrypoint_execution_plan` returns `DiagnosticResult<ExecutionPlan>`. It is a memo whose result is an owned `ExecutionPlan`, as in PR 1039.
- `ExecutionPlanStepKind` is renamed `ExecutionPlanStepTarget`, and the field `ExecutionPlanStep.kind` is renamed `target`. `ToStep` is an enum with the variants `WithoutSelectionSet`, `WithSelectionSets(NestedPlan)` and `WithAndWithoutSelectionSets(NestedPlan)`. In PR 1039 it is a struct with `without_selection_set: WithoutSelectionSet` and `nested: Option<NestedPlan>`. The enum `WithoutSelectionSet` is deleted. `NestedPlan.selection_sets` is a `NonEmpty<PlanSelectionSet>`.
- The selection sets under one field are in the order in which the planner's walk first meets each braces. In PR 1039 the braces of every reader come before the braces that the own braces of a field write. The order of the steps does not change, and no generated file of the construction demo changes.
- `isograph_compiler` gains the dependency `nonempty`, which is a workspace dependency.
- A generated `execution_plan.ts` has no comments. In PR 1039 the plan printer writes a comment for each value that a selection reads, for the braces of each field, and above each plan. `ReadIndices`, `value_count`, `without_selection_set_count`, `braces` and `selection_text` are deleted. `ExportDefault`, `ArrayElement`, the `comment` field of `ObjectProperty`, and `LineComments` in `swc.rs` are deleted, because no module sets a comment. `TypeScriptItem::ExportDefault` holds an `Expression`, and `Expression::Array` holds a `Vec<Expression>`.
- A cycle error names the first field, in step order, that selects itself. In PR 1039 it names the first field that the depth-first walk meets twice. For `A { B, C }`, `B { D }`, `D { B }`, `C { A }` the new error names `A`, and the PR 1039 error names `B`.
- The planner no longer deserializes the directive list of a selection. Validation reports an unknown directive on a selection (`crates/isograph_compiler/src/validation.rs:406`), and `compile` generates artifacts only when validation reports nothing.
- A field that no entrypoint reaches, and that declares variables or passes arguments to a selection, no longer makes the compiler write nothing. In PR 1040 `source_declarations` fails on it. No plan contains such a field, and its `param_type.ts` and `output_type.ts` do not depend on variables or arguments.
- When a project has several errors, the error that is logged can be a different one. Each artifact memo reports the first error that the memo itself meets.
- The messages for a selected field that is not declared and for an entity that is not declared change. They are the messages of `selectable_named` and `entity_named` ("Field `X.y` is not defined.", "Entity `X` is not defined."). In PR 1040 they are the texts of `ArtifactError::FieldNotDeclared` and `ArtifactError::EntityNotDeclared`.
- `generate_artifacts` returns the two files of each field in key order, and each entity and field once. In PR 1040 the order is source order. `compile` collects the result into a `BTreeMap` keyed by path (`crates/isograph_cli/src/compile.rs:101`), and `iso.ts` sorts its overloads with `overload_order`, so no file changes.
- `Project` in `crates/typescript_artifacts/src/project.rs` is deleted. Its three methods become memos in that file.
- `TypeScriptLiteralContext`, `IsoCall` and `AssociatedJsFunction` move from `isograph_extract_typescript` to `typescript_artifacts`. `isograph_extract_typescript` re-exports them, so no path that another crate writes changes.
- `typescript_artifacts` gains the dependencies `pico`, `pico_macros` and `tracing`, and loses `derive_more` and `thiserror`. The code that `#[memo]` expands to names `::tracing`, so a crate that has a memo depends on `tracing`.
- `SelectableKind` has no `Unparsed` variant. `SelectableKind::To` holds `Result<EntityName, UnparsedTargetTypeError>`, and `Err` is a `to` type that did not parse.
- `SelectableKind` gains the method `target_entity`. `Selectable::target_entity` calls it. Both return `Option<Result<EntityName, UnparsedTargetTypeError>>`.
- `selectable_target` builds its message from `SelectionSetOnFieldWithoutTargetError`. The text is unchanged. For a `to` type that did not parse it returns the message of `UnparsedTargetTypeError`.
- A reader of a memo that returns a `Result` reads it with `ErrClone::clone_err` of `prelude`, which turns `&Result<T, E>` into `Result<&T, E>` and clones only the error.

## pico facts this design relies on

Each fact was checked by reading the source at the line given and by compiling and running a program against this worktree's `pico`, `pico_macros` and `isograph_compiler`.

- A memo's stored result is `Box<dyn DynEq>` and `DynEq` requires `Any`, so a result type is `'static`. A result cannot hold `&'db T`. A result can hold a `MemoRef<T>` (`crates/pico/src/memo_ref.rs:11`), which is `Copy`, `Hash` and `Eq`.
- `pico::intern_ref(db, &value)` (`crates/pico/src/database.rs:468`) returns a `MemoRef<T>` to a value that lives inside another memo's result. The identity of the `MemoRef` is the hash of the value. `pico::intern_value(db, value)` (`crates/pico/src/database.rs:346`) stores an owned value. `MemoRef::lookup(db)` returns `&'db T`.
- A memo argument of type `Vec<MemoRef<T>>` or `NonEmpty<MemoRef<T>>` works. pico interns the collection as an owned param, and each `MemoRef` in it keeps its kind. The test `a_record_plan_has_one_selection_set_for_each_reader` calls `record_plan` with a `NonEmpty` of `MemoRef`s from `intern_ref`.
- A memo argument of type `MemoRef<T>` whose value came from `intern_ref` panics in `lookup` with "Unexpected memoized value type". `#[memo]` rebuilds the argument with `MemoRef::new` (`crates/pico_macros/src/memo_macro.rs:131`), which sets the kind `Value`, and an `intern_ref` node stores a `RawPtr<T>`. This design passes `NonEmpty<MemoRef<ReaderSelectionSet>>` and never a bare `MemoRef` from `intern_ref`.
- `#[memo]` works on a function that is generic over `TProfile` and has the bound `TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>`, in a crate other than `isograph_compiler`. The macro keeps the generics and the where clause (`crates/pico_macros/src/memo_macro.rs:80`).
- `#[memo]` works on a method of a trait impl that is generic over `TProfile: CompilationProfile<HostLanguage = Self>`. The trait declares the return type as `&T` and the impl writes `T`. Upstream does this (`../isograph/crates/graphql_network_protocol/src/graphql_network_protocol.rs:109` and `:120`). `refactors/pending/memo-on-trait-methods.md` is not needed for it.
- A memo that calls itself with the same arguments panics with "Cyclic dependency detected" (`crates/pico/src/dependency.rs:95`).
- When a memo's result changes, pico pushes the new value onto an append-only vector and keeps the old value (`crates/pico/src/execute_memoized_function.rs:168`, `crates/pico/src/database.rs:294`). i2 never runs garbage collection, so every past result of every memo stays allocated. For this reason a pointer that `intern_ref` took into an earlier result stays valid.
- pico checks a dependency that is a memo by re-invoking that memo when one of its own dependencies changed (`crates/pico/src/execute_memoized_function.rs:208`). A memo can therefore be re-invoked before the memo that calls it.

## The memos

Every memo takes `db: &IsographDb<TProfile>` first. `key` below means the two arguments `entity: EntityName, selectable: SelectableName`.

In `crates/isograph_compiler`:

- `selectable_kind(db, client, entity_name, selectable_name) -> DiagnosticResult<SelectableKind>`, in `schema.rs`. It reads `selectable_named`.
- `selection_set_target(db, client, entity_name, selectable_name) -> DiagnosticResult<EntityName>`, in `schema.rs`. It reads `selectable_kind`.
- `entrypoint_keys(db, client) -> Vec<SelectableKey>`, `declared_field_keys(db, client) -> Vec<SelectableKey>` and `declared_entity_names(db, client) -> Vec<EntityName>`, in `schema.rs`. Each reads every parsed literal.
- `entity_literal_context(db, client, entity_name) -> DiagnosticResult<LiteralContextOf<TProfile>>`, in `schema.rs`. It reads every parsed literal.
- `selectable_reader_selection_set(db, client, key) -> DiagnosticResult<Option<ReaderSelectionSet>>`, in `field_declaration.rs`. It reads `field_declaration`.
- `field_directive_set(db, client, field) -> DiagnosticResult<SelectableDeclarationDirectiveSet>`, in `directive_set.rs`. It exists. Its error type changes.
- `artifact_folder(db) -> DiagnosticResult<RelativePathToArtifactFolder>`, in `database.rs`. It reads the singleton `CompilerConfig`.
- `declared_field(db, client, key) -> DiagnosticResult<DeclaredField>`, in `execution_plan.rs`. It reads `selectable_kind`, `field_directive_set` and `field_declaration`.
- `fields_selected_by(db, client, key) -> DiagnosticResult<Vec<SelectableKey>>`, in `execution_plan.rs`. It reads `selectable_reader_selection_set` and `selection_set_target`.
- `field_does_not_select_itself(db, client, key) -> DiagnosticResult<()>`, in `execution_plan.rs`. It reads `fields_selected_by` of each field that the braces reach.
- `record_plan(db, client, entity, readers: NonEmpty<MemoRef<ReaderSelectionSet>>) -> DiagnosticResult<NestedPlan>`, in `execution_plan.rs`. It reads `declared_field`, `selectable_reader_selection_set` and `field_does_not_select_itself` of each field that has a step, and `record_plan` of each record below.
- `entrypoint_execution_plan(db, client, key) -> DiagnosticResult<ExecutionPlan>`, in `execution_plan.rs`. It reads the same three memos for each field that has a step on the record the entrypoint is on, and `record_plan` of each record below.

In `crates/typescript_artifacts`, each with the bound `TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>` except `source_from_artifact_folder`:

- `source_from_artifact_folder(db, path: RelativePathToSourceFile) -> DiagnosticResult<String>`, in `project.rs`. It reads `artifact_folder`.
- `entity_export(db, client, entity) -> DiagnosticResult<SourceExport>`, in `project.rs`. It reads `entity_named` and `entity_literal_context`.
- `field_export(db, client, key) -> DiagnosticResult<SourceExport>`, in `project.rs`. It reads `field_declaration`.
- `iso_artifact(db, client) -> DiagnosticResult<(ArtifactPath, String)>`, in `iso.rs`. It reads the three lists of keys, `declared_field` of each field, and `entity_export` and `source_from_artifact_folder` of each `to` target.
- `param_type_artifact(db, client, key) -> DiagnosticResult<(ArtifactPath, String)>`, in `param_type.rs`. It reads `entity_export` and `source_from_artifact_folder` of the field's entity, `selectable_reader_selection_set` of the field, and `selectable_kind` or `selection_set_target` of each selection at every depth.
- `output_type_artifact(db, client, key) -> DiagnosticResult<(ArtifactPath, String)>`, in `output_type.rs`. It reads `field_export`, `source_from_artifact_folder` and `declared_field`.
- `execution_plan_artifact(db, client, key) -> DiagnosticResult<(ArtifactPath, String)>`, in `execution_plan.rs`. It reads `entrypoint_execution_plan`, and `field_export` and `source_from_artifact_folder` of each field that has a step.
- `entrypoint_artifact(db, client, key) -> DiagnosticResult<(ArtifactPath, String)>`, in `entrypoint.rs`. It reads `entity_export`, `source_from_artifact_folder` and `selectable_kind`.

`tsconfig.json` is a constant and has no memo.

`selectable_named` returns a `Selectable`, whose `definition` holds the span of the declared name in its file. That span changes whenever text above the declaration changes length, which includes every edit to a resolver body above it. No artifact memo and no planner memo reads `selectable_named`. They read `selectable_kind`, `selection_set_target` and `declared_field`, whose results hold no span. pico re-invokes those three after such an edit, finds an equal result, and does not re-invoke their readers.

## `HostLanguage::generate_artifacts`

Upstream's profile methods take the database (`../isograph/crates/isograph_schema/src/compilation_profile.rs:18` and `:26`), and upstream's artifact generation reads the database (`../isograph/crates/artifact_content/src/generate_artifacts.rs:101`). This step does the same. In i2 the database is generic over the profile and the host language is an associated type of the profile, so the method is generic over `TProfile: CompilationProfile<HostLanguage = Self>`.

Before:

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait HostLanguage: Send + Sync + Sized + 'static {
    type Error: std::fmt::Display + std::error::Error + Clone + PartialEq + Eq + 'static;
    type LiteralContext: Clone + PartialEq + Eq + Debug + 'static;
    /// An artifact this host language cannot print.
    type GenerationError: std::fmt::Display + std::error::Error + 'static;

    fn extract_iso_literals_from_text(contents: &str) -> Vec<IsoLiteralExtraction<Self>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    /// The errors the host language reports for one literal, in file-absolute spans.
    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithSpan<Self::Error>>;

    /// The path and text of every artifact of `declarations`. `artifact_folder` is the folder
    /// the artifacts are written to, relative to the directory source file paths are relative
    /// to.
    fn generate_artifacts(
        artifact_folder: &Path,
        declarations: &SourceDeclarations<Self::LiteralContext>,
    ) -> Result<Vec<(ArtifactPath, String)>, Self::GenerationError>;
}
```

After:

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait HostLanguage: Send + Sync + Sized + 'static {
    type Error: std::fmt::Display + std::error::Error + Clone + PartialEq + Eq + 'static;
    type LiteralContext: Clone + PartialEq + Eq + Debug + 'static;

    fn extract_iso_literals_from_text(contents: &str) -> Vec<IsoLiteralExtraction<Self>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    /// The errors the host language reports for one literal, in file-absolute spans.
    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithSpan<Self::Error>>;

    /// The path and text of every artifact of the source files `client` reads, each borrowed
    /// from the result of the memo that made it. `Err` when any one artifact cannot be made.
    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>;
}
```

Caller: `isograph_cli::compile::generate_artifacts`.

The method is plain, and its body only calls memos. pico allows `#[memo]` on it (see "pico facts"). The method is not a memo for two reasons. Its result borrows from the results of the artifact memos, and a memo's result cannot hold a borrow. An owned result would be a second copy of every artifact's text, and pico keeps every past result, so the daemon would keep one more copy of every artifact's text each time any one artifact changed. The plain method copies no text. On a compile where nothing changed it reads each artifact memo once and `ArtifactFiles::replace` compares each text with the text it holds.

The TypeScript host:

```rust
// from crates/isograph_extract_typescript/src/lib.rs
impl HostLanguage for TypeScriptHostLanguage {
    type LiteralContext = TypeScriptLiteralContext;
    type Error = TypeScriptHostError;

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>> {
        typescript_artifacts::generate_artifacts(db, client)
    }
}
```

The body that maps each `DeclaredEntity` and `DeclaredField` to its exported const name is deleted. `entity_export` and `field_export` read the exported const name for the one entity or field that an artifact imports.

`TestHostLanguage` in `crates/isograph_compiler/src/test_profile.rs` and `InHost` in the tests of `crates/isograph_cli/src/watch.rs` take the new arguments, ignore them, and return `Vec::new().wrap_ok()`. Each loses its `type GenerationError`.

## `compile`

Before:

```rust
// from crates/isograph_cli/src/compile.rs
fn generate_artifacts<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let Some(folder) = state.artifact_folder.clone() else {
        return no_effects();
    };
    let input = state.compile_input();
    let Some(declarations) = source_declarations(input.db, input.client)
        .map_err(|error| tracing::error!(%error, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
    let Some(files) = TProfile::HostLanguage::generate_artifacts(
        state.globs.artifact_folder(),
        declarations.reference(),
    )
    .map_err(|error| tracing::error!(%error, "artifacts not written"))
    .ok() else {
        return no_effects();
    };
    state
        .artifact_files
        .replace(ArtifactFiles(files.into_iter().collect()))
        .map(|changes| {
            IsographEffect::WriteArtifacts(WriteArtifactsEffect { folder, changes }.boxed())
        })
        .into_iter()
        .collect()
}
```

After:

```rust
// from crates/isograph_cli/src/compile.rs
fn generate_artifacts<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let Some(folder) = state.artifact_folder.clone() else {
        return no_effects();
    };
    let client = state.compile_input().client;
    let Some(files) = TProfile::HostLanguage::generate_artifacts(state.db.reference(), client)
        .map_err(|error| tracing::error!(error = %error.0.message, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
    state
        .artifact_files
        .replace(files.as_slice())
        .map(|changes| {
            IsographEffect::WriteArtifacts(WriteArtifactsEffect { folder, changes }.boxed())
        })
        .into_iter()
        .collect()
}
```

`files` borrows `state.db` and `replace` writes `state.artifact_files`. They are two fields of `IsographState`, so `generate_artifacts` copies the client out of `compile_input`, which borrows the whole state, and then borrows `state.db` alone.

`ArtifactFiles::replace` takes the borrowed artifacts and copies only a text that differs from the text it holds.

Before:

```rust
// from crates/isograph_cli/src/compile.rs
impl ArtifactFiles {
    /// Records `next` as the artifact folder's files and returns how the folder must change.
    /// `None` when nothing changes.
    pub(crate) fn replace(&mut self, next: ArtifactFiles) -> Option<ArtifactChanges> {
        let previous = std::mem::replace(self, next);
        let writes: Vec<(ArtifactPath, String)> = self
            .0
            .iter()
            .filter(|(path, text)| {
                previous.0.get(path.dereference()) != text.dereference().wrap_some()
            })
            .map(|(path, text)| (path.clone(), text.clone()))
            .collect();
        let deletes: Vec<ArtifactPath> = previous
            .0
            .into_keys()
            .filter(|path| !self.0.contains_key(path))
            .collect();
        if writes.is_empty() && deletes.is_empty() {
            return None;
        }
        ArtifactChanges { writes, deletes }.wrap_some()
    }
}
```

After:

```rust
// from crates/isograph_cli/src/compile.rs
impl ArtifactFiles {
    /// Records `next` as the artifact folder's files and returns how the folder must change,
    /// with the writes and the deletes in path order. `None` when nothing changes. A text is
    /// copied only when it differs from the text `self` holds for its path.
    pub(crate) fn replace(&mut self, next: &[&(ArtifactPath, String)]) -> Option<ArtifactChanges> {
        let mut writes: Vec<(ArtifactPath, String)> = next
            .iter()
            .filter(|(path, text)| self.0.get(path) != text.wrap_some())
            .map(|artifact| artifact.dereference().clone())
            .collect();
        writes.sort_by(|(a, _), (b, _)| a.cmp(b));
        let next_paths: BTreeSet<&ArtifactPath> = next.iter().map(|(path, _)| path).collect();
        let deletes: Vec<ArtifactPath> = self
            .0
            .keys()
            .filter(|path| !next_paths.contains(path))
            .cloned()
            .collect();
        if writes.is_empty() && deletes.is_empty() {
            return None;
        }
        self.0.retain(|path, _| next_paths.contains(path));
        self.0.extend(writes.iter().cloned());
        ArtifactChanges { writes, deletes }.wrap_some()
    }
}
```

Callers: `generate_artifacts` above, and the tests of `compile.rs` that call `replace` with an `ArtifactFiles` today pass a slice of borrowed pairs. The result is the same `ArtifactChanges` as before for the same folder contents and the same artifacts.

`compile` is unchanged. It calls `generate_artifacts` only when `project_errors` is empty. `generate_artifacts` of the host collects the `Result` of every artifact memo into one `DiagnosticResult<Vec<_>>` before it returns, so `artifact_files.replace` runs only when every artifact was made. On an error no `WriteArtifacts` effect exists, and the folder keeps every file it has.

`Diagnostic` does not implement `Display`, so the log line reads the message field.

## The config is a source

Upstream keeps the config as a singleton, `CompilerConfig` with `#[derive(Singleton)]` (`../isograph/crates/isograph_config/src/compilation_options.rs:16`), and reads `config.artifact_directory.relative_path`, an interned string, when it computes an import path (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:538`). `docs-website/docs/design-docs/pico.md:44` and `:90` say the same of i2. This step adds that singleton. The user decided that the database holds the entire config, and that a memo projects each field that another memo reads.

`CompilerConfig` is not `IsographProjectConfig`. `IsographProjectConfig` is what serde reads from the config file: it holds a `PathBuf`, which `pico.md:48` keeps out of the database, and it derives neither `Clone` nor `Eq`. Upstream has the same two types. `CompilerConfig` has no `$schema`, which is a hint for the editor of the config file and not a value of the config. It lives in `isograph_compiler`, next to `DiskFile`, and not in `isograph_config`, which is in the SWC plugin's dependency chain and does not depend on pico.

```rust
// from crates/isograph_compiler/src/database.rs
/// The config file's values, as the database holds them.
#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub struct CompilerConfig {
    /// The glob patterns of the source files, relative to the config file's directory.
    pub source_files: Vec<String>,
    /// The folder the artifacts are written to, relative to the config file's directory.
    /// `None`: the config has no `output_directory`.
    pub artifact_folder: Option<RelativePathToArtifactFolder>,
}

/// The folder the artifacts are written to, relative to the config file's directory. `Err`
/// when the database has no config, or when the config has no `output_directory`.
#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    db.get_singleton::<CompilerConfig>()
        .ok_or_else(|| Diagnostic::new("The database has no config.".to_owned(), None))?
        .artifact_folder
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.".to_owned(), None))
}
```

`RelativePathToArtifactFolder` is a `string_key_newtype!` in `crates/common_lang_types/src/string_key_types.rs`: the artifact folder's path relative to the directory of the config file, interned. `RelativePathToSourceFile` is relative to the same directory.

`artifact_folder` is the projection memo. A memo that calls it depends on its result and not on the config, so a change to `source_files` does not re-invoke an artifact memo. No memo reads `source_files` today. The watcher and `ProjectGlobs` read the globs from `IsographProjectConfig` outside the database.

The name `ArtifactFolder` is taken: `crates/isograph_cli/src/state.rs` has `ArtifactFolder(pub PathBuf)`, the absolute path that `WriteArtifactsEffect` carries. That type and `IsographState.artifact_folder` stay.

The daemon sets the singleton. The config is read once, when the daemon starts (`crates/isograph_cli/src/daemon.rs:80-99`). No event carries the config, and a change to the config file does nothing while the daemon runs (`crates/isograph_cli/src/watch.rs:165`). `handle` therefore never has the config.

Before:

```rust
// from crates/isograph_cli/src/daemon.rs
    let mut state = IsographState::<TProfile>::new(globs.clone(), artifact_folder.clone());
    intern_config_directory(&mut state.db, config_path.reference());
```

After:

```rust
// from crates/isograph_cli/src/daemon.rs
    let mut state = IsographState::<TProfile>::new(globs.clone(), artifact_folder.clone());
    intern_config_directory(&mut state.db, config_path.reference());
    let relative_artifact_folder = match config.output_directory {
        Some(_) => {
            let Some(relative) = globs.artifact_folder().to_str() else {
                tracing::error!("the artifact folder's path is not UTF-8");
                return;
            };
            relative
                .intern()
                .to::<RelativePathToArtifactFolder>()
                .wrap_some()
        }
        None => None,
    };
    state.db.set(CompilerConfig {
        source_files: config.source_files,
        artifact_folder: relative_artifact_folder,
    });
```

`globs.artifact_folder()` is `<output_directory>/__isograph` relative to the config's directory (`crates/isograph_cli/src/watch.rs:209`). When the config has no `output_directory`, `CompilerConfig.artifact_folder` is `None`, `IsographState.artifact_folder` is `None`, and `compile` returns before it calls the host. A path that is not UTF-8 stops the daemon with a logged error, as an invalid glob does.

One memo reads `artifact_folder`, and every artifact memo that imports a source file calls that memo.

Before:

```rust
// from crates/typescript_artifacts/src/project.rs
    /// The specifier of the source file at `path` from `iso.ts`.
    pub(crate) fn source_from_artifact_folder(&self, path: RelativePathToSourceFile) -> String {
        let source = Path::new(path.lookup()).with_extension("");
        let relative = pathdiff::diff_paths(source.as_path(), self.artifact_folder)
            .map(|relative| relative.to_string_lossy().into_owned())
            .unwrap_or_else(|| source.to_string_lossy().trim_start_matches('/').to_owned())
            .replace('\\', "/");
        if relative.starts_with("../") {
            relative
        } else {
            format!("./{relative}")
        }
    }
```

After:

```rust
// from crates/typescript_artifacts/src/project.rs
/// The specifier of the source file at `path` from `iso.ts`. `Err` when `artifact_folder` is.
#[memo]
pub(crate) fn source_from_artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<String> {
    let artifact_folder = artifact_folder(db).clone_err()?;
    let source = Path::new(path.lookup()).with_extension("");
    let relative = pathdiff::diff_paths(source.as_path(), Path::new(artifact_folder.lookup()))
        .map(|relative| relative.to_string_lossy().into_owned())
        .unwrap_or_else(|| source.to_string_lossy().trim_start_matches('/').to_owned())
        .replace('\\', "/");
    let specifier = if relative.starts_with("../") {
        relative
    } else {
        format!("./{relative}")
    };
    specifier.wrap_ok()
}
```

The body from `let source` on is the body of `Project::source_from_artifact_folder`. It differs in where the folder comes from and in the `wrap_ok` at the end. The memo compares two relative path strings and opens no file.

## The three lists of keys

Upstream has one memo per kind of declaration that walks every literal: `entrypoint_declarations` (`../isograph/crates/isograph_schema/src/memoized/entrypoint_access.rs:18`) and `client_selectable_declaration_map_from_iso_literals` (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:24`). Each returns the declarations. i2's lists return keys only, because a reader asks a per-key memo for everything else. No memo in `schema.rs` returns such a list today: `selectables_for_entity` lists the selectables of one entity, and the other memos take a name.

These are the only memos of this step that depend on every literal, apart from the lookups that exist. Each returns a sorted `Vec` with each key once, so moving a declaration inside a file or between files does not change the result.

```rust
// from crates/isograph_compiler/src/schema.rs
/// The key of every `entrypoint` literal in the source files `client` reads, each once, in
/// key order.
#[memo]
pub fn entrypoint_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<SelectableKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration) => SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The key of every `field` literal in the source files `client` reads, each once, in key
/// order.
#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<SelectableKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The name of every `entity` literal in the source files `client` reads, each once, in name
/// order.
#[memo]
pub fn declared_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<EntityName> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => declaration.name.item.0.wrap_some(),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
```

The three `filter_map` bodies are the three walks of `source_declarations` (`crates/isograph_compiler/src/execution_plan.rs:179-217`) with the key in place of the declaration. The `BTreeSet` step is the one `source_declarations` has for entrypoints.

## The literal context of an entity

`field_declaration` returns the path and literal context of a field. Nothing returns the literal context of an entity, and `DeclaredEntity` is deleted. One memo returns it. The path of an entity is `entity_named(..)?.definition.path`.

```rust
// from crates/isograph_compiler/src/schema.rs
/// The host-language context of the `entity <entity_name>` literal.
#[memo]
pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<LiteralContextOf<TProfile>> {
    let contexts =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => {
                (declaration.name.item.0 == entity_name).then(|| source_item.context.clone())
            }
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        });
    match Definitions::count(contexts) {
        Definitions::Unique(context) => context.wrap_ok(),
        Definitions::Undefined => {
            Diagnostic::new(format!("Entity `{entity_name}` is not defined."), None).wrap_err()
        }
        Definitions::Duplicated => Diagnostic::new(
            format!("Entity `{entity_name}` is defined more than once."),
            None,
        )
        .wrap_err(),
    }
}
```

This is `field_declaration` (`crates/isograph_compiler/src/field_declaration.rs:21-55`) for the `Entity` item, with the context as the value and the two messages of `entity_named`.

## Resolving a selection

Upstream stores a selection set as parsed and looks up each selection where it is used, with `selectable_named` (`../isograph/crates/isograph_schema/src/memoized/selectable_access.rs:14`), for example at `../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:568`. This step does the same.

Resolving a selection is two questions. The first is which selectable the name refers to on the parent entity. The second, asked only when the selection has braces, is which entity the braces select on. PR 1039 answers both in three places: `resolve_selection` in `execution_plan.rs`, `validate_selection` in `validation.rs`, and `entity_for_selection_set_path` in `selectable_for_path.rs`.

After this step each question has one implementation, both in `schema.rs`:

- The lookup is `selectable_definitions`. `selectable_named` and `selectable_kind` are memos over it.
- The entity under braces is `SelectableKind::target_entity`.
- The error for braces under a field without `to` is `SelectionSetOnFieldWithoutTargetError`, which exists in `validation.rs`. Its text is "Field `X.y` has no target to select into.".

`resolve_selection`, `resolve_selection_set` and `ReaderSelectionKind` are deleted. No function returns an enum of the three cases (declared without `to`, declared with `to` and selected without braces, selected with braces). Such an enum would have to carry the braces in its third variant. The planner and the printers hold `&ReaderSelectionSet`, and validation holds `&WithSpan<SelectionSet>`, so the enum would be generic over the type of the braces. The user rejected an enum that is generic over the data it carries when `SelectableKind` was designed. An enum that carried only the target would leave each caller to pair it with its own `Option` of braces, and that pair has a state that cannot occur. Each caller instead matches on its own braces first and asks for the target in the arm that has braces.

Before:

```rust
// from crates/isograph_compiler/src/schema.rs
impl Selectable {
    /// The entity selections under a selection of this selectable select on.
    pub fn target_entity(&self) -> Option<EntityName> {
        match self.kind {
            SelectableKind::Opaque | SelectableKind::Unparsed => None,
            SelectableKind::To(entity) => entity.wrap_some(),
        }
    }
}
```

After:

```rust
// from crates/isograph_compiler/src/schema.rs
/// What a selectable points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    /// `field P.f` with no `to`: its value is what its resolver returns, and a selection of
    /// it takes no selection set.
    Opaque,
    /// `field P.f to T`: its resolver returns a link to a `T`. The entity is the first entity
    /// that the type after `to` names. `Err`: the type after `to` did not parse, so it names no
    /// entity.
    To(Result<EntityName, UnparsedTargetTypeError>),
}

impl SelectableKind {
    /// The entity selections under a selection of a selectable of this kind select on. `None`
    /// for a selectable with no `to`.
    pub fn target_entity(self) -> Option<Result<EntityName, UnparsedTargetTypeError>> {
        match self {
            SelectableKind::Opaque => None,
            SelectableKind::To(target) => target.wrap_some(),
        }
    }
}

impl Selectable {
    /// The entity selections under a selection of this selectable select on. `None` for a
    /// selectable with no `to`.
    pub fn target_entity(&self) -> Option<Result<EntityName, UnparsedTargetTypeError>> {
        self.kind.target_entity()
    }
}

/// What the selectable named `selectable_name` on the entity named `entity_name` points at.
#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> DiagnosticResult<SelectableKind> {
    selectable_named(db, client, entity_name, selectable_name)
        .clone_err()
        .map(|selectable| selectable.kind)
}

/// The entity that a selection set under a selection of `entity_name.selectable_name` selects
/// on.
#[memo]
pub fn selection_set_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> DiagnosticResult<EntityName> {
    selectable_kind(db, client, entity_name, selectable_name)
        .clone_err()?
        .target_entity()
        .ok_or_else(|| {
            Diagnostic::new(
                SelectionSetOnFieldWithoutTargetError(SelectableKey {
                    entity: entity_name,
                    selectable: selectable_name,
                })
                .to_string(),
                None,
            )
        })?
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}
```

`SelectableKind::To` holds a `Result`. `Err` is a `to` type that did not parse, and `UnparsedTargetTypeError` in `validation.rs` holds its message, "The `to` type of `X.y` did not parse.". `target_entity` returns `None` for a selectable with no `to`. `selection_set_target` returns the message of `SelectionSetOnFieldWithoutTargetError` for `None` and the message of `UnparsedTargetTypeError` for `Some(Err(..))`.

`selectable_target` in `selectable_for_path.rs` keeps its signature and its callers (`entity_for_selection_set_path`, `references.rs:201`, `isograph_lsp/src/definition.rs:237`). Its body changes so each of its two messages has one definition.

Before:

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
pub fn selectable_target(selectable: &Selectable) -> DiagnosticResult<EntityName> {
    selectable.target_entity().ok_or_else(|| {
        Diagnostic::new(
            format!(
                "Field `{}.{}` has no target to select into.",
                selectable.parent_entity, selectable.name
            ),
            None,
        )
    })
}
```

After:

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
/// The entity selections under a selection of `selectable` select on.
pub fn selectable_target(selectable: &Selectable) -> DiagnosticResult<EntityName> {
    selectable
        .target_entity()
        .ok_or_else(|| {
            Diagnostic::new(
                SelectionSetOnFieldWithoutTargetError(SelectableKey {
                    entity: selectable.parent_entity,
                    selectable: selectable.name,
                })
                .to_string(),
                None,
            )
        })?
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}
```

How each caller resolves a selection:

- `validate_selection` does not change. It calls `selectable_definitions` and not `selectable_named`, because it reports `Undefined` with the span of the name and reports nothing for `Duplicated` (the duplicate-definition check reports that on the declarations), and a `Diagnostic` does not keep that distinction. It then calls `selectable.target_entity()`. For `None` with braces it builds `ValidationError::SelectionSetOnFieldWithoutTarget` with the span of the braces. For `Some(Err(..))` it reports nothing, because the parse error of the declaration of that field reports the cause. That is the same lookup and the same classification as every other caller.
- `selectable_for_selection_parent` and `entity_for_selection_set_path` do not change. They call `selectable_named` and `selectable_target`.
- `fields_selected_by` and the `param_type.ts` printer call `selection_set_target` in the arm that has braces. The printers call `selectable_kind` in the arm that has none.
- The planner reads `declared_field(..)?.target`, a `DeclaredFieldTarget`, which is `SelectableKind` with the `Result` of `To` unwrapped. `without_braces` builds `SelectionSetOnFieldWithoutTargetError` itself for a selection with braces of a field whose target is `DeclaredFieldTarget::Opaque`. This is the one classification outside `schema.rs`. It stays there because the same match yields `Selected::Opaque` and reads the target out of `DeclaredFieldTarget::To`.

## The braces of a field

Upstream returns a field's selection set as parsed, separately from the field's other facts. `selectable_reader_selection_set` (`../isograph/crates/isograph_schema/src/memoized/selection_set_access.rs:99`) is a plain function that reads the memo `reader_selection_set_map` (`:19`), a map of every field's selection set. The value is a `MemoRef<WithEmbeddedLocation<SelectionSet>>`, with locations.

This step also keeps the braces separate, in one memo per field. The braces are not a field of `DeclaredField`, because `iso_artifact` and `output_type_artifact` read `declared_field`. With the braces in its result, every edit to any field's braces would print and format `iso.ts` again.

This step deviates from upstream in one way. The value has no spans. The planner treats two readers as having written the same braces when the values are equal, and `intern_ref` identifies a value by its hash. With spans, equal braces at two positions would be two values, and an edit that only moved the braces would change the value.

No span-free selection set exists in `isograph_parser`. `refactors/pending/spanless-parsing.md` proposes one and is undecided. `ReaderSelectionSet` exists in PR 1039 and keeps its name.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// A selection set as one reader wrote it, in written order, with each selection resolved to
/// the field it selects. Two readers wrote the same selection set when these are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelection {
    /// The name the reader reads the value under.
    pub alias: SelectionName,
    pub field: SelectableKey,
    pub kind: ReaderSelectionKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReaderSelectionKind {
    Opaque,
    WithoutSelectionSet,
    WithSelectionSet(ReaderSelectionSet),
}
```

After:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// A selection set as one reader wrote it, in written order, without spans. No selection in
/// it has been looked up. Two readers wrote the same selection set when these are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelection {
    /// The name the reader reads the value under.
    pub alias: SelectionName,
    /// The name of the selected selectable on the entity the selection set selects on.
    pub name: SelectableName,
    pub arguments: SelectionArguments,
    /// `None`: the selection has no braces.
    pub selection_set: Option<ReaderSelectionSet>,
}

/// Whether a selection passes arguments. Reader: the planner, which has no support for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectionArguments {
    NotPassed,
    Passed,
}

/// The braces of `field entity.selectable` as written. `None`: the declaration has no
/// braces. `Err` only when the field is not defined exactly once.
#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<ReaderSelectionSet>> {
    field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .clone_err()?
    .declaration
    .selection_set
    .as_ref()
    .map(|selection_set| reader_selection_set(selection_set.item.reference()))
    .wrap_ok()
}

fn reader_selection_set(selection_set: &SelectionSet) -> ReaderSelectionSet {
    ReaderSelectionSet(
        selection_set
            .0
            .iter()
            .filter_map(|slot| slot.item.item.as_ref())
            .map(|selection| reader_selection(selection.item.reference()))
            .collect(),
    )
}

fn reader_selection(selection: &Selection) -> ReaderSelection {
    ReaderSelection {
        alias: selection
            .reader_alias
            .as_ref()
            .map_or(selection.name.item.0, |alias| alias.item.0),
        name: selection.name.item.0.unchecked_conversion(),
        arguments: match selection.arguments.as_ref() {
            None => SelectionArguments::NotPassed,
            Some(_) => SelectionArguments::Passed,
        },
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| reader_selection_set(nested.item.reference())),
    }
}
```

`reader_selection_set` and `reader_selection` come from `resolve_selection_set` and `resolve_selection` (`crates/isograph_compiler/src/execution_plan.rs:296-348`). They differ from those as follows. They take no `db`, `client` or `parent`. They return no `Result`. They do not reject arguments, do not deserialize the directive list, and call no lookup. They record the name and the braces in place of the key and the kind. Both are plain, because each is called only by `selectable_reader_selection_set`, on a value inside the declaration that the memo already read.

`SelectionArguments` is an enum and not a `bool` field. Its reader is `with_selection_set`, which returns an error for `Passed`. When plans support arguments, this field holds the arguments.

## `declared_field`

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredField<TLiteralContext> {
    pub key: SelectableKey,
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
    pub target: DeclaredFieldTarget,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces. `None`: the declaration has no braces.
    pub data: Option<ReaderSelectionSet>,
}

#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<DeclaredField<LiteralContextOf<TProfile>>, DeclaredFieldError>
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The target, directive set and variables of a `field` literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredField {
    pub target: DeclaredFieldTarget,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub variables: FieldVariables,
}

/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}

/// Whether a `field` literal declares variables. Reader: the planner, which has no support
/// for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldVariables {
    NotDeclared,
    Declared,
}

/// The target, directive set and variables of `field entity.selectable`. `Err` when the
/// field is not defined exactly once, when the type after `to` did not parse, or when the
/// directive list is not a directive set.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<DeclaredField> {
    let field = EntityNameAndSelectableName {
        parent_entity_name: entity,
        selectable_name: selectable,
    };
    let target = match selectable_kind(db, client, entity, selectable)
        .clone_err()?
        .dereference()
    {
        SelectableKind::Opaque => DeclaredFieldTarget::Opaque,
        SelectableKind::To(target) => DeclaredFieldTarget::To(
            target.map_err(|error| Diagnostic::new(error.to_string(), None))?,
        ),
    };
    let directive_set = field_directive_set(db, client, field)
        .clone_err()?
        .dereference();
    let variables = match field_declaration(db, client, field)
        .clone_err()?
        .declaration
        .variable_definitions
        .as_ref()
    {
        None => FieldVariables::NotDeclared,
        Some(_) => FieldVariables::Declared,
    };
    DeclaredField {
        target,
        directive_set,
        variables,
    }
    .wrap_ok()
}
```

`DeclaredFieldTarget` is unchanged. `declared_field` unwraps the `Result` of `SelectableKind::To`, and its error for a `to` type that did not parse is the message of `UnparsedTargetTypeError`. The three removed fields have no reader: every caller holds the key as the memo's arguments, and `field_export` reads the path and the context from `field_declaration`. `FieldVariables` is an enum and not a `bool` field. Its reader is `with_selection`.

`declared_field` reads `selectable_kind` and not `selectable_named`, so an edit above the declaration does not change anything it reads.

`field_directive_set` changes its error type. `FieldDirectiveSetError` has one production reader that matches on its variants, the `map_err` in `declared_field` (`crates/isograph_compiler/src/execution_plan.rs:280-283`), and this step removes that `map_err`. The enum is deleted.

Before:

```rust
// from crates/isograph_compiler/src/directive_set.rs
) -> Result<SelectableDeclarationDirectiveSet, FieldDirectiveSetError> {
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .map_err(|diagnostic| FieldDirectiveSetError::Lookup(diagnostic.clone()))?;
    directive_set_opt(declaration.declaration.directive_set.as_ref())
        .map_err(FieldDirectiveSetError::Deserialization)
}
```

After:

```rust
// from crates/isograph_compiler/src/directive_set.rs
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let declaration = field_declaration(db, client, field).clone_err()?;
    from_directives(
        declaration
            .declaration
            .directive_set
            .iter()
            .flat_map(|list| list.item.0.iter()),
    )
    .map_err(|error| Diagnostic::new(error.to_string(), None))
}
```

The diagnostic has no location. `field_declaration` returns the list's span relative to its literal and does not return where the literal starts in the file.

`DeserializationError` stays. serde requires the error type of a `Deserializer` to implement `serde::de::Error`, which `Diagnostic` does not, and `ValidationError::DirectiveSet` holds it.

## The planner

### The plan types

`ExecutionPlan`, `PlanSelectionSet` and `PlanSelection` do not change.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces, as positions in this plan's values. `None`: it has none.
    pub data: Option<PlanSelectionSet>,
    pub kind: ExecutionPlanStepKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepKind {
    /// The field is declared without `to`. The step fills one position.
    Opaque,
    To(ToStep),
}

/// A step of a field declared with `to`. It fills one position when `without_selection_set`
/// is `Selected`, then one per entry of `nested.selection_sets`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep {
    pub without_selection_set: WithoutSelectionSet,
    /// `None`: no reader wrote braces under the field.
    pub nested: Option<NestedPlan>,
}

/// Whether some reader selected a field declared with `to` without braces.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WithoutSelectionSet {
    Selected,
    NotSelected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    /// The plan for each record the field leads to.
    pub steps: ExecutionPlan,
    /// The distinct braces readers wrote under the field, as positions in `steps`' values.
    pub selection_sets: Vec<PlanSelectionSet>,
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces, as positions in this plan's values. `None`: it has none.
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

/// What the field of a step points at, as `DeclaredFieldTarget` says it, with how readers
/// select it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget {
    /// The field is declared without `to`. The step fills one position.
    Opaque,
    To(ToStep),
}

/// How the selection sets read on the record select a field declared with `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToStep {
    /// Only without braces. The step fills one position.
    WithoutSelectionSet,
    /// Only with braces. The step fills one position per selection set.
    WithSelectionSets(NestedPlan),
    /// Both. The step fills one position for the selection without braces, then one per
    /// selection set.
    WithAndWithoutSelectionSets(NestedPlan),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    /// The plan for each record the field leads to.
    pub steps: ExecutionPlan,
    /// The distinct braces readers wrote under the field, as positions in `steps`' values.
    pub selection_sets: NonEmpty<PlanSelectionSet>,
}
```

`ExecutionPlanStepTarget` says what the field of a step points at, as `DeclaredFieldTarget` does, so the enum is named after the target and the field `kind` is named `target`.

`ToStep` is an enum of the three ways in which the selection sets read on a record select a field declared with `to`. The struct of PR 1039 can also hold `NotSelected` with `nested: None`, which is a field that no selection selects. The planner makes a step only for a field that a selection selects, so that value is never made. `WithoutSelectionSet` is deleted.

`NestedPlan.selection_sets` is a `nonempty::NonEmpty`, because a nested plan exists only when braces are written under the field. `nonempty` is a workspace dependency, and `isograph_compiler` gains it.

### `record_plan`

Upstream has no execution plan. It builds a merged selection set per entrypoint in plain functions (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`). This step makes the plan of one record a memo, by the user's rule that a function is a memo by default.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    readers: &[Reader<'_>],
) -> Result<(ExecutionPlan, Vec<PlanSelectionSet>), ExecutionPlanError>
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The plan for one record of `entity`, and each of `readers`, the selection sets read on
/// the record, as positions in the plan's values.
#[memo]
fn record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    readers: NonEmpty<MemoRef<ReaderSelectionSet>>,
) -> DiagnosticResult<NestedPlan> {
    let readers = readers.map(|reader| reader.lookup(db));
    let fields = readers
        .iter()
        .copied()
        .try_fold(IndexMap::new(), |fields, reader| {
            with_selection_set(db, client, entity, fields, reader)
        })?;
    let positions = ValuePositions::of(fields.reference());
    NestedPlan {
        steps: execution_plan(db, client, fields, positions.reference())?,
        selection_sets: readers.map(|reader| positions.selection_set(entity, reader)),
    }
    .wrap_ok()
}
```

The result type is `NestedPlan`: the steps, and the readers as positions.

`record_plan` is called for the records under a field, with the braces written under the field. The record that an entrypoint is on has no reader with braces, and `entrypoint_execution_plan` plans it.

The key is `entity` and `readers`. `entity` is the record's entity. PR 1039 does not pass it, because each `ReaderSelection` holds a resolved `SelectableKey`. After this step a selection holds a name, and its key is `(entity, selection.name)`. `readers` is a `NonEmpty` of `MemoRef`s, because the records under a field are planned only when braces are written under the field. Two calls with equal braces in the same order on the same entity are one derived node, whichever entrypoint or field they come from. The `NonEmpty` is an owned param. pico hashes it when the memo is called and clones it when the body runs.

`reader.lookup(db)` records no dependency. The identity of an `intern_ref` `MemoRef` is the hash of its value, so the value behind one identity never changes, and there is nothing to depend on.

### `entrypoint_execution_plan`

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, ExecutionPlanError>
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The plan that constructs `entrypoint entity.selectable`. Its last step is the entrypoint's
/// field, which the entrypoint reads without braces.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<ExecutionPlan> {
    let fields = with_selection(
        db,
        client,
        IndexMap::new(),
        SelectableKey { entity, selectable },
        None,
    )?;
    let positions = ValuePositions::of(fields.reference());
    execution_plan(db, client, fields, positions.reference())
}
```

It is a memo, and its result is an owned `ExecutionPlan`. It runs the walk for one selection, of the entrypoint's field and without braces, so the entrypoint's field is the last step. It makes the steps itself and does not call `record_plan` for the record the entrypoint is on. It builds no `ReaderSelectionSet` and interns no value. A reader borrows the plan from the memo's result with `clone_err`.

It no longer calls `selectable_named`. `with_selection` calls `declared_field` for the entrypoint's field, and an entrypoint on a field that is not defined returns that lookup's diagnostic.

### The walk

The fields of a record, and how each field is selected, are collected in one walk of the selections read on the record. `fields` is an `IndexMap` from the key of a field to its `StepField`, in step order. The entry of a field is made from the first selection of the field that the walk meets, so no entry exists without a selection.

`with_selection_set`, `with_selection`, `execution_plan`, `step_target`, `to_step`, `ValuePositions::of` and `ValuePositions::selection_set` are plain functions. The reason is the same for each. Each is called only from the bodies of `record_plan` and `entrypoint_execution_plan`, with values that the memo holds, so as a memo it would have that memo's key. The body of each is memo reads and inserts into a map. pico checks a memo by checking each of its dependencies, which is one check per memo read, so checking such a memo costs what running it costs. Each would also need an owned result, where the plain function returns borrows of memo results.

`InProgress` and `Reader` are deleted. A reader is a `&ReaderSelectionSet`, and what a selection reads is a `SelectedValue`.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
struct SelectedValue<'a> {
    field: SelectableKey,
    /// `None`: the selection has no braces.
    selection_set: Option<&'a ReaderSelectionSet>,
}

impl<'a> SelectedValue<'a> {
    fn of(selection: &'a ReaderSelection) -> Self {
        SelectedValue {
            field: selection.field,
            selection_set: match selection.kind.reference() {
                ReaderSelectionKind::Opaque | ReaderSelectionKind::WithoutSelectionSet => None,
                ReaderSelectionKind::WithSelectionSet(selection_set) => selection_set.wrap_some(),
            },
        }
    }
}

struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    target: DeclaredFieldTarget,
    /// The field's own braces. `None`: the declaration has none.
    data: Option<&'db ReaderSelectionSet>,
    /// The fields whose own braces the first selection of the field is inside, then the field.
    in_progress: InProgress,
}

struct ToSelections<'a> {
    without_selection_set: WithoutSelectionSet,
    /// The distinct braces readers wrote under the field, in the order they first wrote them,
    /// each with the fields whose own braces its first reader is inside.
    written: IndexMap<&'a ReaderSelectionSet, &'a InProgress>,
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// What a selection reads: the value of `field`, as the field's step constructs it or through
/// braces a reader wrote under the field. A plan has one position for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SelectedValue<'a> {
    field: SelectableKey,
    /// `None`: the selection has no braces.
    selection_set: Option<&'a ReaderSelectionSet>,
}

impl<'a> SelectedValue<'a> {
    /// What `selection`, in a selection set on `entity`, reads.
    fn of(entity: EntityName, selection: &'a ReaderSelection) -> Self {
        SelectedValue {
            field: SelectableKey {
                entity,
                selectable: selection.name,
            },
            selection_set: selection.selection_set.as_ref(),
        }
    }
}

/// A field that one record's plan has a step for.
struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces. `None`: the declaration has none.
    data: Option<&'db ReaderSelectionSet>,
    selected: Selected<'db>,
}

/// How the selections read on one record select one field.
enum Selected<'db> {
    /// The field is declared without `to`.
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    /// The entity of the records the field leads to.
    target: EntityName,
    braces: SelectedBraces<'db>,
}

/// The distinct braces written under a field, in the order the walk first meets them.
enum SelectedBraces<'db> {
    WithoutSelectionSet,
    WithSelectionSets(NonEmpty<&'db ReaderSelectionSet>),
    WithAndWithoutSelectionSets(NonEmpty<&'db ReaderSelectionSet>),
}
```

`StepField.selected` holds what `StepField.target` held, with how the field is selected. `Selected::Opaque` and `Selected::To` are the two cases of `DeclaredFieldTarget`, and `SelectedBraces` has the three cases of `ToStep`. No value of these types is a field declared with `to` that no selection selects, and no value is an empty list of braces.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn with_fields_of<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    fields: IndexMap<SelectableKey, StepField<'db>>,
    reader: Reader<'_>,
) -> Result<IndexMap<SelectableKey, StepField<'db>>, ExecutionPlanError> {
    reader
        .selection_set
        .0
        .iter()
        .try_fold(fields, |fields, selection| {
            let key = selection.field;
            if fields.contains_key(key.reference()) {
                return fields.wrap_ok();
            }
            let in_progress = reader.in_progress.with(key)?;
            let declared = declared_field(db, client, key.entity, key.selectable)
                .as_ref()
                .map_err(|error| ExecutionPlanError::Field(error.clone()))?;
            let field = StepField {
                directive_set: declared.directive_set,
                target: declared.target,
                data: declared.data.as_ref(),
                in_progress,
            };
            let mut fields = match field.data() {
                Some(data) => with_fields_of(db, client, fields, data)?,
                None => fields,
            };
            fields.insert(key, field);
            fields.wrap_ok()
        })
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// `fields` after the selections of `selection_set`, a selection set on `entity`, in
/// order.
fn with_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    fields: IndexMap<SelectableKey, StepField<'db>>,
    selection_set: &'db ReaderSelectionSet,
) -> DiagnosticResult<IndexMap<SelectableKey, StepField<'db>>> {
    selection_set
        .0
        .iter()
        .try_fold(fields, |fields, selection| {
            let key = SelectableKey {
                entity,
                selectable: selection.name,
            };
            without_arguments(key, selection.arguments)?;
            with_selection(db, client, fields, key, selection.selection_set.as_ref())
        })
}

/// `fields` after one selection of `key` with `braces`. When `fields` has `key`, the
/// selection is added to how `key` is selected. Otherwise `key` is added after the fields
/// that its own braces select.
fn with_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    mut fields: IndexMap<SelectableKey, StepField<'db>>,
    key: SelectableKey,
    braces: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<IndexMap<SelectableKey, StepField<'db>>> {
    if let Some(field) = fields.get_mut(key.reference()) {
        field.selected.select(key, braces)?;
        return fields.wrap_ok();
    }
    let declared = declared_field(db, client, key.entity, key.selectable).clone_err()?;
    without_variables(key, declared.variables)?;
    let data = selectable_reader_selection_set(db, client, key.entity, key.selectable)
        .clone_err()?
        .as_ref();
    let mut fields = match data {
        Some(data) => {
            field_does_not_select_itself(db, client, key.entity, key.selectable).clone_err()?;
            with_selection_set(db, client, key.entity, fields, data)?
        }
        None => fields,
    };
    fields.insert(
        key,
        StepField {
            directive_set: declared.directive_set,
            data,
            selected: Selected::by_one_selection(key, declared.target, braces)?,
        },
    );
    fields.wrap_ok()
}

/// `Err` when a selection of `field` passes arguments.
fn without_arguments(field: SelectableKey, arguments: SelectionArguments) -> DiagnosticResult<()> {
    match arguments {
        SelectionArguments::NotPassed => ().wrap_ok(),
        SelectionArguments::Passed => Diagnostic::new(
            format!(
                "A selection of `{field}` passes arguments, which execution plans do not support yet."
            ),
            None,
        )
        .wrap_err(),
    }
}

/// `Err` when `field` declares variables.
fn without_variables(field: SelectableKey, variables: FieldVariables) -> DiagnosticResult<()> {
    match variables {
        FieldVariables::NotDeclared => ().wrap_ok(),
        FieldVariables::Declared => Diagnostic::new(
            format!("`{field}` declares variables, which execution plans do not support yet."),
            None,
        )
        .wrap_err(),
    }
}
```

`with_selection` takes one selection of `key`. `braces` are the braces of the selection, and `None` is a selection without braces.

- When `fields` has `key`, `Selected::select` adds the selection to how the field is selected.
- Otherwise `with_selection` reads `declared_field`, rejects declared variables, and reads `selectable_reader_selection_set`. When the field has its own braces, it runs `field_does_not_select_itself` and then walks those braces, which adds the fields they select before `key`. It then inserts `key`, selected as `Selected::by_one_selection` returns for this one selection.

The two messages are the texts of `DeclaredFieldError::Arguments` and `DeclaredFieldError::Variables`. The check for arguments runs before the check for a field that already has a step, so a second selection of one field that passes arguments is still an error.

`Selected` is where braces under a field without `to` become an error. In PR 1039 `resolve_selection` rejects them before the planner runs.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn step_selections<'a>(
    key: SelectableKey,
    target: DeclaredFieldTarget,
    selections: &[Selected<'a>],
) -> StepSelections<'a>
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
impl<'db> Selected<'db> {
    /// How one selection with `braces` selects `key`, a field that points at `target`.
    /// `Err` when the field is declared without `to` and the selection has braces.
    fn by_one_selection(
        key: SelectableKey,
        target: DeclaredFieldTarget,
        braces: Option<&'db ReaderSelectionSet>,
    ) -> DiagnosticResult<Self> {
        match target {
            DeclaredFieldTarget::Opaque => without_braces(key, braces).map(|()| Selected::Opaque),
            DeclaredFieldTarget::To(target) => Selected::To(ToSelected {
                target,
                braces: SelectedBraces::by_one_selection(braces),
            })
            .wrap_ok(),
        }
    }

    /// Adds one selection with `braces` of `key`, the field that `self` is of. `Err` when
    /// the field is declared without `to` and the selection has braces.
    fn select(
        &mut self,
        key: SelectableKey,
        braces: Option<&'db ReaderSelectionSet>,
    ) -> DiagnosticResult<()> {
        match self {
            Selected::Opaque => without_braces(key, braces),
            Selected::To(to) => {
                to.braces.select(braces);
                ().wrap_ok()
            }
        }
    }

    /// The values that the field's step fills, in the order of their positions. `None`: the
    /// value as the step constructs it. `Some`: that value read through those braces.
    fn values(&self) -> impl Iterator<Item = Option<&'db ReaderSelectionSet>> + '_ {
        let (without_braces, written) = match self {
            Selected::Opaque => (None.wrap_some(), None),
            Selected::To(to) => (to.braces.value_without_braces(), to.braces.written()),
        };
        without_braces.into_iter().chain(
            written
                .into_iter()
                .flatten()
                .map(|braces| braces.dereference().wrap_some()),
        )
    }
}

impl<'db> SelectedBraces<'db> {
    fn by_one_selection(braces: Option<&'db ReaderSelectionSet>) -> Self {
        match braces {
            None => SelectedBraces::WithoutSelectionSet,
            Some(braces) => SelectedBraces::WithSelectionSets(NonEmpty::new(braces)),
        }
    }

    /// Adds one selection with `braces`.
    fn select(&mut self, braces: Option<&'db ReaderSelectionSet>) {
        match braces {
            None => self.select_without_braces(),
            Some(braces) => self.select_with_braces(braces),
        }
    }

    fn select_without_braces(&mut self) {
        *self = match std::mem::replace(self, SelectedBraces::WithoutSelectionSet) {
            SelectedBraces::WithoutSelectionSet => SelectedBraces::WithoutSelectionSet,
            SelectedBraces::WithSelectionSets(written)
            | SelectedBraces::WithAndWithoutSelectionSets(written) => {
                SelectedBraces::WithAndWithoutSelectionSets(written)
            }
        };
    }

    fn select_with_braces(&mut self, braces: &'db ReaderSelectionSet) {
        match self {
            SelectedBraces::WithoutSelectionSet => {
                *self = SelectedBraces::WithAndWithoutSelectionSets(NonEmpty::new(braces));
            }
            SelectedBraces::WithSelectionSets(written)
            | SelectedBraces::WithAndWithoutSelectionSets(written) => {
                if !written.contains(&braces) {
                    written.push(braces);
                }
            }
        }
    }

    /// `Some` when a selection without braces selects the field. The value in it is the
    /// field's value as the step constructs it, which is `None`.
    fn value_without_braces(&self) -> Option<Option<&'db ReaderSelectionSet>> {
        match self {
            SelectedBraces::WithoutSelectionSet
            | SelectedBraces::WithAndWithoutSelectionSets(_) => None.wrap_some(),
            SelectedBraces::WithSelectionSets(_) => None,
        }
    }

    /// The braces written under the field. `None`: no selection of the field has braces.
    fn written(&self) -> Option<&NonEmpty<&'db ReaderSelectionSet>> {
        match self {
            SelectedBraces::WithoutSelectionSet => None,
            SelectedBraces::WithSelectionSets(written)
            | SelectedBraces::WithAndWithoutSelectionSets(written) => written.wrap_some(),
        }
    }
}

/// `Err` when `braces`, the braces of a selection of `field`, which is declared without
/// `to`, are `Some`.
fn without_braces(
    field: SelectableKey,
    braces: Option<&ReaderSelectionSet>,
) -> DiagnosticResult<()> {
    match braces {
        None => ().wrap_ok(),
        Some(_) => Diagnostic::new(
            SelectionSetOnFieldWithoutTargetError(field).to_string(),
            None,
        )
        .wrap_err(),
    }
}
```

The braces under one field are in the order in which the walk first meets each of them, and braces that are already recorded are not recorded twice. In PR 1039 the braces of every reader come before the braces that the own braces of a field write. For the reader `{ Card, bestFriend { name } }` on a `User` record, where `Card` is `field User.Card { bestFriend { email } }`, the walk enters the braces of `Card` before it meets the reader's second selection, so the selection sets under `bestFriend` are `{ email }` and then `{ name }`. The order of the steps does not change.

`select_without_braces` moves the braces out of `WithSelectionSets` and into `WithAndWithoutSelectionSets`. `std::mem::replace` puts `WithoutSelectionSet` in `self` while that match runs.

`Selected::values` returns an iterator and allocates nothing. It is one chain: the value of a selection without braces, when the step fills one, and then one value for each braces written under the field. `value_without_braces` returns `Option<Option<&ReaderSelectionSet>>`. The outer `Option` says whether the step fills that value, and the value itself is `None`, the field's value as the step constructs it.

### The steps

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
fn nested_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    written: &IndexMap<&ReaderSelectionSet, &InProgress>,
) -> Result<Option<NestedPlan>, ExecutionPlanError> {
    if written.is_empty() {
        return None.wrap_ok();
    }
    let readers: Vec<Reader<'_>> = written
        .iter()
        .map(|(selection_set, in_progress)| Reader {
            selection_set,
            in_progress,
        })
        .collect();
    let (steps, selection_sets) = record_plan(db, client, readers.as_slice())?;
    NestedPlan {
        steps,
        selection_sets,
    }
    .wrap_some()
    .wrap_ok()
}
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// One step for each of `fields`, the fields of one record's plan in step order.
/// `positions` are the positions of that plan's values.
fn execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    fields: IndexMap<SelectableKey, StepField<'_>>,
    positions: &ValuePositions<'_>,
) -> DiagnosticResult<ExecutionPlan> {
    fields
        .into_iter()
        .map(|(key, field)| {
            ExecutionPlanStep {
                field: key,
                directive_set: field.directive_set,
                data: field
                    .data
                    .map(|data| positions.selection_set(key.entity, data)),
                target: step_target(db, client, field.selected)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(ExecutionPlan)
}

fn step_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: Selected<'_>,
) -> DiagnosticResult<ExecutionPlanStepTarget> {
    match selected {
        Selected::Opaque => ExecutionPlanStepTarget::Opaque.wrap_ok(),
        Selected::To(to) => to_step(db, client, to).map(ExecutionPlanStepTarget::To),
    }
}

/// `to` as a step says it, with the plan for the records the field leads to when braces are
/// written under the field.
fn to_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    to: ToSelected<'_>,
) -> DiagnosticResult<ToStep> {
    let nested = |written: NonEmpty<&ReaderSelectionSet>| {
        record_plan(
            db,
            client,
            to.target,
            written.map(|braces| pico::intern_ref(db, braces)),
        )
        .clone()
    };
    match to.braces {
        SelectedBraces::WithoutSelectionSet => ToStep::WithoutSelectionSet.wrap_ok(),
        SelectedBraces::WithSelectionSets(written) => {
            nested(written).map(ToStep::WithSelectionSets)
        }
        SelectedBraces::WithAndWithoutSelectionSets(written) => {
            nested(written).map(ToStep::WithAndWithoutSelectionSets)
        }
    }
}
```

`execution_plan` makes one step for each entry of `fields`. `step_target` makes the step's target from the entry's `Selected`, and `Selected::values` returns the values the step fills from the same `Selected`, so a step's target and its number of positions cannot disagree. `to_step` checks for no empty list. `WithSelectionSets` and `WithAndWithoutSelectionSets` hold a `NonEmpty`, and `to_step` interns each of its braces to make the key of `record_plan`.

Each of those braces is a value inside the result of `selectable_reader_selection_set` of some field, so `intern_ref` applies. The memo that takes the reference is the memo that read that result in the same invocation, or received the value from the memo above it.

`ValuePositions::of` numbers the values of every step, in step order, from zero. `ValuePositions::selection_set` takes the entity, because `SelectedValue::of` does.

Before:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
    fn selection_set(&self, selection_set: &ReaderSelectionSet) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|selection| PlanSelection {
                    alias: selection.alias,
                    value_index: self.0[SelectedValue::of(selection).reference()],
                })
                .collect(),
        )
    }
```

After:

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The position of each value of one record's plan in the plan's values.
struct ValuePositions<'db>(HashMap<SelectedValue<'db>, usize>);

impl<'db> ValuePositions<'db> {
    /// The positions of the values that the steps of `fields`, in order, fill.
    fn of(fields: &IndexMap<SelectableKey, StepField<'db>>) -> Self {
        ValuePositions(
            fields
                .iter()
                .flat_map(|(key, field)| {
                    let field_key = key.dereference();
                    field
                        .selected
                        .values()
                        .map(move |selection_set| SelectedValue {
                            field: field_key,
                            selection_set,
                        })
                })
                .enumerate()
                .map(|(position, value)| (value, position))
                .collect(),
        )
    }

    /// `selection_set`, one of the selection sets on `entity` the plan was made for, as
    /// positions.
    fn selection_set(
        &self,
        entity: EntityName,
        selection_set: &ReaderSelectionSet,
    ) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|selection| PlanSelection {
                    alias: selection.alias,
                    value_index: self.0[SelectedValue::of(entity, selection).reference()],
                })
                .collect(),
        )
    }
}
```

The index on the `HashMap` stays, and it can panic. The user approved this panic. The invariant is that every selection `selection_set` is asked about has a position. `ValuePositions::of` builds the map from the values of every entry of `fields`. `selection_set` is called only with the readers of the record and with the own braces of the entries of `fields`, and the walk met each selection of those, so the selected field has an entry. A selection without braces has a position, because `Selected::Opaque`, `WithoutSelectionSet` and `WithAndWithoutSelectionSets` each have the value without braces, and the walk made the entry one of those three when it met the selection. A selection with braces has a position, because the walk recorded its braces or returned an error. The type system does not express this because the map is keyed by a value computed from the selection.

### The cycle check

A field can select itself through its own braces: `field User.Card { bestFriend { Card } }`. A plan for such a field does not exist, because the step of `Card` on a `User` record nests a plan that has the step of `Card` on a `User` record. Upstream has no such check and no plan.

PR 1039 passes, with each reader, the list of fields whose own braces the reader is inside (`InProgress`), and returns `ExecutionPlanError::Cycle` when a field is selected inside its own braces. With `record_plan` a memo, that list would have to be part of the key. The same braces on the same entity, reached from two entrypoints or through two fields, would then be two derived nodes, and the memo would share nothing across them. Without the list, a cycle makes `record_plan` call itself with the same key, and pico panics.

The check is therefore its own pair of memos, and `with_selection` runs it before it enters a field's own braces.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The fields that the braces of `field entity.selectable` select, at every depth, each
/// once.
#[memo]
fn fields_selected_by<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<SelectableKey>> {
    let mut selected = IndexSet::new();
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .try_for_each(|selection_set| {
            push_selected_fields(db, client, entity, selection_set, &mut selected)
        })?;
    selected.into_iter().collect::<Vec<_>>().wrap_ok()
}

/// Pushes to `selected` each field that `selection_set`, a selection set on `parent`,
/// selects at any depth.
fn push_selected_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &ReaderSelectionSet,
    selected: &mut IndexSet<SelectableKey>,
) -> DiagnosticResult<()> {
    selection_set.0.iter().try_for_each(|selection| {
        selected.insert(SelectableKey {
            entity: parent,
            selectable: selection.name,
        });
        match selection.selection_set.as_ref() {
            None => ().wrap_ok(),
            Some(nested) => push_selected_fields(
                db,
                client,
                selection_set_target(db, client, parent, selection.name)
                    .clone_err()?
                    .dereference(),
                nested,
                selected,
            ),
        }
    })
}

/// `Err` when the braces of `field entity.selectable` select the field, directly or through
/// the braces of the fields they select.
#[memo]
fn field_does_not_select_itself<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<()> {
    let field = SelectableKey { entity, selectable };
    let mut reached = fields_selected_by(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    let mut visited = 0;
    while let Some(next) = reached.get_index(visited).copied() {
        if next == field {
            return Diagnostic::new(
                format!("`{field}` selects itself, directly or through other fields."),
                None,
            )
            .wrap_err();
        }
        reached.extend(
            fields_selected_by(db, client, next.entity, next.selectable)
                .clone_err()?
                .iter()
                .copied(),
        );
        visited += 1;
    }
    ().wrap_ok()
}
```

The message is the text of `ExecutionPlanError::Cycle`. The `while` loop is a worklist, because `reached` grows while the loop reads it. `push_selected_fields` is plain, because it pushes to its caller's set and is called only by `fields_selected_by` and itself.

`field_does_not_select_itself` does not call itself, so a cycle in the user's fields cannot make these memos cycle.

Why this prevents the pico panic. `record_plan` for a record calls `record_plan` only for braces written under a field of that record. Those braces are text nested inside one of its readers, or inside the own braces of one of its step fields. If `record_plan` reached its own key again, the calls would repeat without end, and because nesting of text inside one declaration is finite, some field with own braces would be a step field at two depths of one chain, with the second reached through the braces of the first. `fields_selected_by` contains every field that the braces of a field select at any depth, so that field reaches itself, and `with_selection` returned the error at the first of the two depths, before `record_plan` made any call below it.

What the check needs is what the plan needs. Every field that `field_does_not_select_itself` reads is a field that the plan of the checked field has a step for, so the check returns no error for a field that the plan does not reach.

## `typescript_artifacts`

### Which crate holds the memos

The artifact memos read the exported const name of a literal, which is `TypeScriptLiteralContext::const_export_name`. That type lives in `isograph_extract_typescript`, and `isograph_extract_typescript` depends on `typescript_artifacts` (it is the only crate that does). A memo in `typescript_artifacts` cannot name the type. The options are:

1. The memos live in `isograph_extract_typescript`, and `typescript_artifacts` keeps printers that take plain values. Each memo would first build, for its one artifact, the resolved tree that `SourceDeclarations` holds today for the whole project. That brings back the types this step deletes.
2. `typescript_artifacts` depends on `isograph_extract_typescript`. The `impl HostLanguage for TypeScriptHostLanguage` must call the artifact memos, so the two crates would depend on each other.
3. `TypeScriptLiteralContext`, `IsoCall` and `AssociatedJsFunction` move to `typescript_artifacts`, and the memos have the bound `TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>`. No trait is added. `isograph_extract_typescript` re-exports the three types.
4. The two crates become one.

This step does option 3. Option 4 also works and moves more code.

```rust
// from crates/typescript_artifacts/src/lib.rs
/// What the TypeScript host records about the call around one iso literal.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptLiteralContext {
    pub const_export_name: Option<ConstExportName>,
    pub call: IsoCall,
    pub associated_js_function: AssociatedJsFunction,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IsoCall {
    FunctionCall,
    TaggedTemplate,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AssociatedJsFunction {
    Present,
    Absent,
}
```

The three definitions are copied from `crates/isograph_extract_typescript/src/lib.rs:34-51`. The only difference is the doc comment on the struct.

```rust
// from crates/isograph_extract_typescript/src/lib.rs
pub use typescript_artifacts::{AssociatedJsFunction, IsoCall, TypeScriptLiteralContext};
```

`pub use typescript_artifacts::{ArtifactError, ArtifactFormatError};` is deleted from that file.

### `project.rs`

`Project` is deleted. It indexed `SourceDeclarations` by entity name and by field key. A memo is called with the name or the key.

```rust
// from crates/typescript_artifacts/src/project.rs
/// A const that a source file exports and an artifact imports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceExport {
    pub name: ConstExportName,
    pub path: RelativePathToSourceFile,
}

/// The exported const of the `entity <entity>` literal. `Err` when the entity is not defined
/// exactly once, or when its literal is not assigned to an exported const.
#[memo]
pub(crate) fn entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let path = entity_named(db, client, entity)
        .clone_err()?
        .definition
        .path;
    let name = entity_literal_context(db, client, entity)
        .clone_err()?
        .const_export_name
        .ok_or_else(|| {
            Diagnostic::new(
                format!("The `entity {entity}` literal is not assigned to an exported const."),
                None,
            )
        })?;
    SourceExport { name, path }.wrap_ok()
}

/// The exported const of the `field entity.selectable` literal. `Err` when the field is not
/// defined exactly once, or when its literal is not assigned to an exported const.
#[memo]
pub(crate) fn field_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let declaration = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .clone_err()?;
    let name = declaration.context.const_export_name.ok_or_else(|| {
        Diagnostic::new(
            format!(
                "The `field {entity}.{selectable}` literal is not assigned to an exported const."
            ),
            None,
        )
    })?;
    SourceExport {
        name,
        path: declaration.path,
    }
    .wrap_ok()
}
```

The two "not assigned to an exported const" messages are the texts of `TypeScriptGenerationError::EntityNotExported` and `FieldNotExported`. `SourceExport` replaces what the printers read from `DeclaredEntity<ConstExportName>` and from `DeclaredField<ConstExportName>`: a name and a path.

Both memos read results that hold a span or a parsed declaration, and return a result that holds neither. An edit that moves the literal re-invokes them and does not re-invoke the artifact memos that read them.

### Printing

`printed` and `formatted` return `DiagnosticResult`. `ArtifactFormatError` is a struct, and no production code reads its fields. It is deleted. dprint's `FormatError` is neither `Clone` nor `PartialEq`, so a memo result could not hold it.

Before:

```rust
// from crates/typescript_artifacts/src/format.rs
    .map_err(|error| {
        ArtifactFormatError {
            path: path.clone(),
            error,
        }
        .boxed()
    })
    .map(|formatted| formatted.unwrap_or(text))
```

After:

```rust
// from crates/typescript_artifacts/src/format.rs
    .map_err(|error| {
        Diagnostic::new(
            format!(
                "The generated artifact `{}` could not be formatted: {error}",
                path.0
            ),
            None,
        )
    })
    .map(|formatted| formatted.unwrap_or(text))
```

The message is the text of `ArtifactFormatError`.

Before:

```rust
// from crates/typescript_artifacts/src/lib.rs
fn printed(
    configuration: &Configuration,
    module: TypeScriptModule,
) -> Result<(ArtifactPath, String), Box<ArtifactFormatError>>
```

After:

```rust
// from crates/typescript_artifacts/src/lib.rs
/// The path of `module` and its text, printed by swc and formatted by dprint.
fn printed(module: TypeScriptModule) -> DiagnosticResult<(ArtifactPath, String)> {
    let text = format::formatted(
        format::configuration().reference(),
        module.path.reference(),
        swc::print(module.reference()),
    )?;
    (module.path, text).wrap_ok()
}
```

`printed` builds the dprint configuration on each call. In PR 1040 one configuration is built per compile. `printed` is plain, because each caller is a memo that calls it once, on a module that only that memo builds.

### The artifact memos

Each artifact memo is its module builder followed by `printed`. Each builder keeps its name and its place, takes `db`, `client` and the key in place of `project` and a declaration, and is plain, because it has one caller, the memo, with the memo's arguments.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
/// `<E>/<f>/execution_plan.ts` of `entrypoint entity.selectable`.
#[memo]
pub(crate) fn execution_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(execution_plan_module(
        db,
        client,
        SelectableKey { entity, selectable },
    )?)
}
```

`entrypoint_artifact` in `entrypoint.rs`, `param_type_artifact` in `param_type.rs` and `output_type_artifact` in `output_type.rs` have the same signature, bound and body, with `entrypoint_module`, `param_type_module` and `output_type_module`. `iso_artifact` in `iso.rs` takes `db` and `client` and calls `iso_module(db, client)`.

The builders' signatures.

Before:

```rust
// from crates/typescript_artifacts/src/
pub(crate) fn iso_module(project: &Project<'_>) -> Result<TypeScriptModule, ArtifactError>
pub(crate) fn param_type_module(project: &Project<'_>, field: &DeclaredField<ConstExportName>) -> Result<TypeScriptModule, ArtifactError>
pub(crate) fn output_type_module(project: &Project<'_>, field: &DeclaredField<ConstExportName>) -> TypeScriptModule
pub(crate) fn execution_plan_module(project: &Project<'_>, entrypoint: &DeclaredEntrypoint) -> Result<TypeScriptModule, ArtifactError>
pub(crate) fn entrypoint_module(project: &Project<'_>, entrypoint: &DeclaredEntrypoint) -> Result<TypeScriptModule, ArtifactError>
```

After, each with `<TProfile: CompilationProfile>` and the bound on `LiteralContext`:

```rust
// from crates/typescript_artifacts/src/
pub(crate) fn iso_module(db: &IsographDb<TProfile>, client: ClientId) -> DiagnosticResult<TypeScriptModule>
pub(crate) fn param_type_module(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<TypeScriptModule>
pub(crate) fn output_type_module(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<TypeScriptModule>
pub(crate) fn execution_plan_module(db: &IsographDb<TProfile>, client: ClientId, entrypoint: SelectableKey) -> DiagnosticResult<TypeScriptModule>
pub(crate) fn entrypoint_module(db: &IsographDb<TProfile>, client: ClientId, entrypoint: SelectableKey) -> DiagnosticResult<TypeScriptModule>
```

What each builder reads, in place of what it reads from `project` today. Every expression below ends in `.clone_err()?`, and a `Copy` result is then copied out of the reference with `.dereference()`.

`iso_module`:

- `declarations.fields` becomes `declared_field_keys(db, client)`, and each field's `target` and `directive_set` come from `declared_field(db, client, key.entity, key.selectable)`.
- `declarations.entities` becomes `declared_entity_names(db, client)`.
- `declarations.entrypoints` becomes `entrypoint_keys(db, client)`.
- `project.entity(target)` becomes `entity_export(db, client, target)`. `entity.context.lookup()` becomes `export.name.lookup()`, and `entity.name` is `target`.
- `project.source_from_artifact_folder(entity.path)` becomes `source_from_artifact_folder(db, export.path)`.
- `field_return_type(project, field)` becomes `field_return_type(key, declared)`, with `key: SelectableKey` and `declared: &DeclaredField`. It no longer returns a `Result`, because it wrote `entity_alias(project.entity(target)?.name)`, and that name is `target`. The import of the target's entity still fails when the entity is not declared or not exported.

`output_type_module`:

- `field.context` and `field.path` become `field_export(db, client, field.entity, field.selectable)`.
- `field.directive_set` and `field.target` become `declared_field(db, client, field.entity, field.selectable)`.
- `field.key` is the argument `field`.

`execution_plan_module`:

- `entrypoint.plan` becomes `entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable).clone_err()?`, a `&ExecutionPlan`.
- `project.field(key)` for the resolver import of each step becomes `field_export(db, client, key.entity, key.selectable)`.
- `plan_expression`, `step_expression`, `to_properties` and `nested_expression` take the plan and nothing else. They do no lookup and return no `Result`, because the generated plan has no comments and so nothing in them reads a field's braces. `selection_in_step`, `steps_at_any_depth`, `nested_of` and `selection_set_expression` also read only the plan. ["The printer"](04-execution-plan-model.md#the-printer) has them.

`entrypoint_module`:

- `project.entity(entrypoint.field.entity)` becomes `entity_export`.
- `project.field(entrypoint.field)?.target` becomes `selectable_kind(db, client, entrypoint.entity, entrypoint.selectable)`.

`param_type_module` is in the next section.

### How the printers resolve a selection

The `param_type.ts` printer walks the field's braces and needs, for each selection, the type the reader gets. It needs the kind of the selected field, and for braces the entity they select on. It does not need the selected field's directive set, so it does not call `declared_field` for it.

Before:

```rust
// from crates/typescript_artifacts/src/param_type.rs
pub(crate) fn selected_output_type_name(
    field: SelectableKey,
    kind: &ReaderSelectionKind,
) -> String {
    match kind {
        ReaderSelectionKind::Opaque => output_type_name(field),
        ReaderSelectionKind::WithoutSelectionSet | ReaderSelectionKind::WithSelectionSet(_) => {
            constructed_field_name(field)
        }
    }
}

pub(crate) fn selected_type(field: SelectableKey, kind: &ReaderSelectionKind) -> TypeScriptType
fn object_type(selection_set: &ReaderSelectionSet) -> TypeScriptType
fn selections_at_any_depth(
    selection_set: &ReaderSelectionSet,
) -> Box<dyn Iterator<Item = &ReaderSelection> + '_>
```

After:

```rust
// from crates/typescript_artifacts/src/param_type.rs
/// The name that `<E>/<f>/output_type.ts` exports and a selection of `field`, a selectable
/// of this `kind`, reads its type from.
pub(crate) fn selected_output_type_name(field: SelectableKey, kind: SelectableKind) -> String {
    match kind {
        SelectableKind::Opaque => output_type_name(field),
        SelectableKind::To(_) => constructed_field_name(field),
    }
}

/// The type a reader gets for a selection without braces of `field`, a selectable of this
/// `kind`.
pub(crate) fn type_without_selection_set(
    field: SelectableKey,
    kind: SelectableKind,
) -> TypeScriptType {
    match kind {
        SelectableKind::Opaque => TypeScriptType::reference(output_type_name(field).as_str()),
        SelectableKind::To(_) => return_type(TypeScriptType::typeof_query(
            constructed_field_name(field).as_str(),
            &["noSelectionSet"],
            Vec::new(),
        )),
    }
}

/// The type a reader gets for `selection`, in a selection set on `parent`.
fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &ReaderSelection,
) -> DiagnosticResult<TypeScriptType> {
    let field = SelectableKey {
        entity: parent,
        selectable: selection.name,
    };
    match selection.selection_set.as_ref() {
        None => type_without_selection_set(
            field,
            selectable_kind(db, client, parent, selection.name)
                .clone_err()?
                .dereference(),
        )
        .wrap_ok(),
        Some(nested) => return_type(TypeScriptType::typeof_query(
            constructed_field_name(field).as_str(),
            &["readerSelectionSet"],
            vec![
                TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                object_type(
                    db,
                    client,
                    selection_set_target(db, client, parent, selection.name)
                        .clone_err()?
                        .dereference(),
                    nested,
                )?,
            ],
        ))
        .wrap_ok(),
    }
}

/// One `readonly <alias>: <type>` per selection of `selection_set`, a selection set on
/// `parent`, in written order, or `Record<PropertyKey, never>` for an empty selection set.
fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &ReaderSelectionSet,
) -> DiagnosticResult<TypeScriptType>

/// Pushes to `imports`, for each selection of `selection_set`, a selection set on `parent`,
/// at any depth, the specifier of the selected field's `output_type.ts` and the name the
/// selection reads from it.
fn push_output_type_imports<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &ReaderSelectionSet,
    imports: &mut BTreeMap<String, String>,
) -> DiagnosticResult<()>
```

`object_type` maps each selection with `selected_type` and collects into a `DiagnosticResult<Vec<_>>`. `push_output_type_imports` replaces `selections_at_any_depth`, because the walk needs the parent entity of each nested selection set, which it gets from `selection_set_target`, and that lookup can fail. For a selection without braces it inserts `selected_output_type_name(field, selectable_kind(..)?)`. For a selection with braces it inserts `constructed_field_name(field)` and walks the braces on the target. The check `project.field(selection.field)?` is removed, because `selectable_kind` returns the lookup error for a selected field that is not defined.

The `To(_)` arm does not read the `Result` that `SelectableKind::To` holds. A selection without braces of a field whose `to` type did not parse reads the constructed field's type, as `resolve_selection` classified it in PR 1039. That field's own `output_type.ts` fails in `declared_field`, so the compile writes nothing.

`param_type_module` reads `entity_export(db, client, field.entity)` for the `self` import, and `selectable_reader_selection_set(db, client, field.entity, field.selectable)` for `data`. It calls `push_output_type_imports` and `object_type` with `field.entity` as the parent.

`entrypoint_module` calls `selected_output_type_name(entrypoint, kind)` and `type_without_selection_set(entrypoint, kind)`, with `kind` from `selectable_kind`.

### `generate_artifacts`

Before:

```rust
// from crates/typescript_artifacts/src/lib.rs
pub fn generate_artifacts(
    artifact_folder: &Path,
    declarations: &SourceDeclarations<ConstExportName>,
) -> Result<Vec<(ArtifactPath, String)>, ArtifactError>
```

After:

```rust
// from crates/typescript_artifacts/src/lib.rs
/// The path and text of every artifact: `iso.ts`, then two files per field, then two files
/// per entrypoint, then `tsconfig.json`, each borrowed from the result of the memo that made
/// it. `Err` when any one artifact cannot be made.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        [
            param_type::param_type_artifact(db, client, key.entity, key.selectable),
            output_type::output_type_artifact(db, client, key.entity, key.selectable),
        ]
    });
    let entrypoints = entrypoint_keys(db, client).iter().flat_map(|key| {
        [
            execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable),
            entrypoint::entrypoint_artifact(db, client, key.entity, key.selectable),
        ]
    });
    std::iter::once(iso::iso_artifact(db, client))
        .chain(fields)
        .chain(entrypoints)
        .map(|artifact| artifact.clone_err())
        .chain(std::iter::once(tsconfig_artifact(db).wrap_ok()))
        .collect()
}

/// `tsconfig.json`. A memo so that `generate_artifacts` can borrow it from the database like
/// every other artifact.
#[memo]
fn tsconfig_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> (ArtifactPath, String) {
    (
        ArtifactPath("tsconfig.json".to_owned()),
        TSCONFIG_JSON.to_owned(),
    )
}
```

It is plain for the reason given under "`HostLanguage::generate_artifacts`": its result borrows from memo results. `collect` into a `Result` stops at the first `Err`, and no caller writes anything before this function returns. `compile` collects the paths into a set and `ArtifactFiles` is a `BTreeMap`, so the position of `tsconfig.json` in the list changes no file.

`ArtifactError` is deleted. `Format` is the diagnostic of `formatted`. `EntityNotDeclared` and `FieldNotDeclared` are the diagnostics of `entity_named`, `entity_literal_context`, `field_declaration` and `selectable_named`.

## Where each error goes

Every one is a `Diagnostic` with `location: None`. None of the functions below holds a file-absolute span.

- `DeclaredFieldError::Lookup` and `ExecutionPlanError::Lookup`: the diagnostic of the lookup that failed, returned by the memo that called it.
- `DeclaredFieldError::Variables`: `without_variables`, called by `with_selection`. A plan error.
- `DeclaredFieldError::Arguments`: `without_arguments`, called by `with_selection_set`. A plan error.
- `DeclaredFieldError::SelectionSetOnFieldWithoutTarget`: `without_braces` in the planner, and `selection_set_target` for `fields_selected_by` and the `param_type.ts` printer. The text is `SelectionSetOnFieldWithoutTargetError`'s.
- `DeclaredFieldError::UnparsedTarget`: `declared_field`, and `selection_set_target` for braces under a selection of the field. The text is `UnparsedTargetTypeError`'s.
- `DeclaredFieldError::DirectiveSet` for a field's own directives: `field_directive_set`. For a selection's directives: validation only.
- `ExecutionPlanError::Cycle`: `field_does_not_select_itself`.
- `TypeScriptGenerationError::EntityNotExported`, `FieldNotExported`: `entity_export`, `field_export`.
- `ArtifactError::Format`: `formatted`.

`ValidationError` and the structs it holds stay. `TypeScriptHostError` stays. Both are reported with spans by `compiler_errors_in_file`.

The cost is that a reader that needs to branch on the kind of one of these errors cannot. No production code does today.

## Each memo against the rule on failure

- `selectable_reader_selection_set` fails only when the field is not defined exactly once.
- `declared_field` fails for the field's own target and own directive list. It does not read the braces.
- `selectable_kind` and `selection_set_target` fail for the one selectable they are asked about.
- `fields_selected_by` fails when a selection with braces has no target. It needs the target to name the fields under the braces.
- `field_does_not_select_itself` fails for a field the braces reach, and the plan has a step for each such field.
- `record_plan` and `entrypoint_execution_plan` fail for the fields that have a step on the record and for the records below it. Neither reads a field that no selection on the record selects.
- `entity_export` and `field_export` fail for the one literal.
- `iso_artifact` fails when any field's `declared_field` fails. `iso.ts` has an overload for every field, and the overload's return type needs the target and the directive set.
- `param_type_artifact` fails for the kind of a field its braces select. It does not fail for that field's directive set, variables or braces.
- `output_type_artifact` fails for its own field only.
- `execution_plan_artifact` fails when the plan fails, or when a field with a step is not exported.
- `entrypoint_artifact` fails for its field's kind and its entity's export.

## Tests

Tests assert the message of a `Diagnostic`. No test matches an error variant.

`crates/isograph_compiler/src/execution_plan.rs`:

- `plan_of` and `page_plan` return `DiagnosticResult<ExecutionPlan>`: they call `entrypoint_execution_plan` and clone the memo's result.
- `the_construction_demo_plan`, the six shape tests, the alias test and the two entrypoint tests keep their assertions, stated with `ExecutionPlanStepTarget` and the three variants of `ToStep`. The plans do not change.
- New tests cover the three variants of `ToStep`. A field declared with `to` that is selected only with braces is `WithSelectionSets`. One that is selected with and without braces is `WithAndWithoutSelectionSets`, and the position of the selection without braces is first, whichever selection is written first.
- A new test covers the order of the selection sets under one field. A reader and the own braces of a field that the reader selects write different braces under one field, and the two selection sets are in the order in which the walk meets them, for both orders of the reader's selections.
- `a_record_plan_has_one_selection_set_for_each_reader` calls `record_plan` with a `NonEmpty` of two `MemoRef`s from `intern_ref`, and asserts the steps and one selection set for each reader.
- `a_field_that_reaches_itself_is_a_cycle` asserts the message "`User.Card` selects itself, directly or through other fields.".
- `unsupported_constructs_are_field_errors` asserts the two messages of `without_variables` and `without_arguments`, with the keys `Query.Page` and `Query.user`.
- `an_unknown_directive_on_a_selection_is_a_directive_set_error` is deleted. The plan no longer reads a selection's directives. Validation's tests cover the directive.
- `field_directive_set_reads_the_field_declaration` asserts `Ok` values as today, and for the two errors asserts that the message starts with "Error when deserializing." and equals "Field `Query.missing` is not defined.".
- `an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error` asserts the message "Field `Query.nope` is not defined.".
- `source_declarations_of_the_demo` and `an_entrypoint_written_in_two_files_is_one_entrypoint` are deleted with `source_declarations`. Three tests in `schema.rs` replace them: on the demo, `declared_entity_names` has 4 names, `declared_field_keys` has 10 keys, and `entrypoint_keys` is `[Query.HomePage]`; an entrypoint written in two files is one key.
- New tests cover the rule on failure. `declared_field` of a field whose braces select a field that is not defined is `Ok`. The plan of an entrypoint is `Ok` when another field, which the entrypoint does not reach, has an unknown directive, declares variables, or selects a field that is not defined. The plan of an entrypoint whose field has braces under a field without `to` is the `SelectionSetOnFieldWithoutTargetError` message. A cycle that the entrypoint reaches only through a second field names the first field in step order that selects itself. An empty project has three empty lists.
- New tests cover `selectable_reader_selection_set`. A field without braces is `Ok(None)`. Empty braces are an empty selection set. Two fields whose braces have the same text at different positions return equal values.

`crates/typescript_artifacts/tests/generate_artifacts.rs`. The tests of `crates/typescript_artifacts/src/lib.rs` move to this integration test file. They build a database from source text and call `TypeScriptHostLanguage::generate_artifacts(db, CLIENT)`, so they run the real extraction. `typescript_artifacts` gains the dev-dependency `isograph_extract_typescript`. `isograph_extract_typescript` depends on `typescript_artifacts`, and Cargo allows that cycle through a dev-dependency. The tests must be an integration test for it to work: an integration test links the same build of `typescript_artifacts` that `isograph_extract_typescript` links, and a unit test inside `src/` would link a second build whose types do not unify with the first. The file defines `struct TestProfile;` with `impl CompilationProfile for TestProfile { type HostLanguage = TypeScriptHostLanguage; }`. No test host and no second extractor exist. A test that needs a private function of `typescript_artifacts` stays in `src/` under `#[cfg(test)]` and calls that function with plain values.

- The helpers `entity`, `entity_at`, `field`, `reader`, `step`, `select`, `selected_without_braces` and `empty` are deleted. `four_kinds` becomes a source text. `generated` takes `&[(&str, &str)]`, pairs of path and contents, inserts each with `insert_disk_file`, sets a `CompilerConfig` whose artifact folder is `src/__isograph`, and returns the artifacts. `text_at` and `position` stay.
- Every existing test keeps its assertions on the generated text and states its project as source text. `a_source_file_is_imported_relative_to_each_artifact` puts the `Pet` literals in `src/pages/Home.tsx`.
- Five tests are new, and each asserts the message that `generate_artifacts` returns. A field whose parent has no `entity` literal returns "Entity `Query` is not defined.". An `entity` literal that is not exported returns "The `entity Query` literal is not assigned to an exported const.". A `field` literal that is not exported returns "The `field Query.Only` literal is not assigned to an exported const.". A database without a `CompilerConfig` returns "The database has no config.", and one whose config has no artifact folder returns "The config has no `output_directory`.". A field that selects a field that is not defined returns "Field `X.y` is not defined.".
- The helpers `sources`, `project` and `error_message` build a database from pairs of path and contents, set the artifact folder, and return the message of the error.

`crates/isograph_cli/src/compile.rs`. `state_of` sets a `CompilerConfig` whose artifact folder is `src/__isograph` when it is given a folder, and `None` otherwise. Every generation test keeps its assertions. `a_project_whose_field_selects_itself_has_no_errors_and_writes_nothing` still passes: `execution_plan_artifact` returns the cycle diagnostic.

`crates/isograph_compiler/src/selectable_for_path.rs` and `validation.rs` tests do not change.

## Costs

- pico keeps every past result of every memo. Each time an artifact's text changes, the old text stays allocated. Each time a record's plan changes, the old plan stays allocated. This is true of every memo in i2 and is the cost of having no garbage collection.
- `record_plan` returns an owned `NestedPlan`, and `entrypoint_execution_plan` an owned `ExecutionPlan`, that contains a clone of the plan of each record below it. The plan of a record under a field is stored once in the result of its own `record_plan`, and once in the result of each memo above it. The printer and the tests read one nested value.
- `fields_selected_by` and `field_does_not_select_itself` are two more memos per field that has braces and a step. They walk the braces a second time.
- A memo call costs a hash of its arguments and a map lookup. `param_type_module` calls `selectable_kind` or `selection_set_target` once per selection in each of its two walks.
- The `NonEmpty<MemoRef<ReaderSelectionSet>>` key of `record_plan` is hashed on each call and cloned on each run of the body.

## Order of the changes

Each numbered item is one commit while the work is local. Each PR is squashed to one commit before it is pushed.

Into PR 1039 (`epg/04-execution-plan-model`):

1. `schema.rs`: `SelectableKind::target_entity`, `selectable_kind`, `selection_set_target`, `entrypoint_keys`. `selectable_for_path.rs`: the body of `selectable_target`.
2. `field_declaration.rs`: `ReaderSelectionSet`, `ReaderSelection`, `SelectionArguments`, `selectable_reader_selection_set`. They are written here from the start, and never in `execution_plan.rs`.
3. `directive_set.rs`: `field_directive_set` returns `DiagnosticResult`. `FieldDirectiveSetError` is not added.
4. `execution_plan.rs`: `DeclaredField`, `FieldVariables`, `declared_field`, `fields_selected_by`, `field_does_not_select_itself`, `record_plan`, `entrypoint_execution_plan` and the helpers, as in this doc. `DeclaredFieldError`, `ExecutionPlanError`, `SourceDeclarations`, `DeclaredEntity`, `DeclaredEntrypoint`, `source_declarations`, `resolve_selection`, `resolve_selection_set`, `ReaderSelectionKind`, `InProgress` and `Reader` are not added. `lib.rs` exports what remains. `Cargo.toml` gains `nonempty`.
5. `common_lang_types`: `RelativePathToArtifactFolder`. `isograph_compiler`: `CompilerConfig` and `artifact_folder`. `isograph_cli`: the `db.set` in `daemon.rs` and in the tests' `state_of`.
6. `host_language.rs`: the new `generate_artifacts`, without `GenerationError`. `test_profile.rs` and the `InHost` of `watch.rs`.
7. `typescript_artifacts`: the three context types move in. `Cargo.toml` gains `pico`, `pico_macros` and `tracing`. `project.rs` has `SourceExport`, `field_export` and `source_from_artifact_folder`. `format.rs` and `printed` return `DiagnosticResult`. `execution_plan.rs` has `execution_plan_artifact`. `iso_artifact(db)` takes no client in this PR, because `iso.ts` is a constant module here. `generate_artifacts(db, client)` returns `iso.ts`, `tsconfig.json` and one `execution_plan.ts` per entrypoint. `tests/generate_artifacts.rs`, with the dev-dependency on `isograph_extract_typescript`.
8. `isograph_extract_typescript`: the re-export, the one-line `generate_artifacts`. `TypeScriptGenerationError` is not added.
9. `compile.rs`: `generate_artifacts` and `ArtifactFiles::replace` as in this doc.
10. `04-execution-plan-model.md` is brought in line with this doc.

Into PR 1040 (`epg/05-typescript-artifacts`):

1. `schema.rs`: `declared_field_keys`, `declared_entity_names`, `entity_literal_context`. Their first readers are in this PR.
2. `project.rs`: `entity_export`.
3. `param_type.rs`, `output_type.rs`, `entrypoint.rs`: the builders and their memos.
4. `iso.rs`: `iso_module(db, client)` and `iso_artifact(db, client)`.
5. `generate_artifacts` adds the two files per field and `entrypoint.ts`.
6. The tests of `typescript_artifacts` and of `compile.rs` for those files.
7. `05-typescript-artifacts.md` is brought in line with this doc.

PR 1041 and PR 1042 are rebased. The demo's generated files are regenerated, and the expected diff is empty.

## Checks

`cargo clippy --workspace --all-targets` and `cargo test --workspace` pass at each PR. The generated files of `demos/construction` do not change.

## Open decisions

- The braces of a field are the result of `selectable_reader_selection_set` and not the field `DeclaredField.data`, because `iso_artifact` and `output_type_artifact` read `declared_field`.
- No function returns an enum of the three cases of a selection, and `validate_selection` and `selectable_for_selection_parent` are unchanged, because they already share `selectable_definitions` and `target_entity` with every other caller.
- The cycle check is the two memos `fields_selected_by` and `field_does_not_select_itself` and not a list of fields in the key of `record_plan`, and this changes which field a cycle error names.
- `entrypoint_execution_plan` is a memo that plans the record the entrypoint is on, and `record_plan` plans only the records under a field.
- The selection sets under one field are in the order in which the walk first meets each braces.
- `TypeScriptLiteralContext`, `IsoCall` and `AssociatedJsFunction` move into `typescript_artifacts`, where the alternative is to merge that crate with `isograph_extract_typescript`.
- The artifact folder is set when the daemon starts and not in `handle`, because no event carries the config.
- `SelectionArguments` and `FieldVariables` are new two-variant enums whose only reader is the planner's rejection.
- A memo argument of type `MemoRef<T>` made by `intern_ref` panics on `lookup`, this design avoids it with `NonEmpty<MemoRef<T>>`, and whether to fix `#[memo]` in pico is undecided.
- `declared_field` returns an error for a `to` type that did not parse, so `iso.ts` fails for such a field, which validation also reports.
