# Working with pico

pico is incremental memoization. The compiler state is a pico database. Facts from outside the process are sources. Everything derived from those facts is a memo.

A memo is a deterministic function of its arguments and of the sources and memos it reads while running. pico records those reads. When a source changes, pico re-invokes a memo only if a recorded read changed. If the new value `==` the old value, dependents do not re-invoke.

The parser is not in pico. `parse_iso_literal` is a function over `&str`. Memoization sits above the parser: which files exist, which literals were extracted, which text was parsed.

The original pico writeup used hover as the example:

```text
hover(fileA, row: 1, column: 1) -> parse(fileA) -> file_text(fileA)
hover(fileA, row: 1, column: 2) -> parse(fileA) -> file_text(fileA)
```

Two hovers reuse one parse. The cursor function may run twice. Parse does not. In i2 the parse is keyed by the literal text, not the file, and the cursor function is a plain function, not a memo (see Structuring functions and memos).

The building blocks are `Database`, `Source`, `Memo`, and `Key`.

## Database

```rust
#[derive(Db)]
struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    /// A memo can read this field, although Pico does not track it, because
    /// its value never changes after the database is created.
    plugins: Plugins<TProfile>,
}
```

`IsographDb` is the database. `handle` writes sources into it. Memos read from it. Tests construct the same type, intern a `RelativePathToSourceFile`, call `insert_disk_file`, and call memos. The paths of a `DiskScanEvent` are already relative to the config directory, so `handle` passes each of them with its text to `set_disk_file`.

Memos take `&IsographDb<TProfile>`. `set` and `remove` take `&mut` and panic if a memo is on the stack. Derived data is a return value. A `&mut Entity` that you write selectables into cannot sit behind a memo. isograph had to delete `server_object_entity_mut` before those reads could be memos.

## Source

A source is an input fact. Disk contents and open editor buffers are sources. The config is a singleton source.

The inner model does not know about the filesystem. A `DiskFile` is a row in the database, not a path the compiler opens. The watcher and the editor adapter observe the OS and intern facts. Memos read those facts. They do not open a path. Only `artifact_folder`, `built_ins_path`, `source_file_paths`, `config_errors` and `file_reports` read where the config file is.

`PathBuf` and `AbsolutePath` are OS paths. They belong on events and in the outer process. One of them on a source key, a tracked map, or a memo argument is a leak of the filesystem into the inner model.

The identity of a source file is `RelativePathToSourceFile`: a private interned UTF-8 string, `Copy`. The string is the path relative to the directory that contains the config file. It has no `.`, and `..` only at the start, so `src/a.ts` and `src/./a.ts` are the same key. `relative_path_from_absolute_and_working_directory` makes it from an `AbsolutePath` and returns an error for a path that is not UTF-8. The watcher converts each path of the OS with this function against the config directory. `handle` receives the converted paths in a `DiskScanEvent`, and `set`s or removes `DiskFile`s. Compiler tests call `source_path("src/a.ts")` and `insert_disk_file`.

```rust
pub struct RelativePathToSourceFile(StringKey);

#[derive(Clone, PartialEq, Eq, Source)]
struct DiskFile {
    #[key]
    path: RelativePathToSourceFile,
    /// The text, or the error of the last attempt to read it.
    contents: DiagnosticResult<String>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct EditorBufferKey {
    client: ClientId,
    path: RelativePathToSourceFile,
}

#[derive(Clone, PartialEq, Eq, Source)]
struct EditorBuffer {
    #[key]
    key: EditorBufferKey,
    contents: String,
}

#[derive(Clone, PartialEq, Eq, Source)]
struct EditorBufferLanguage {
    #[key]
    key: EditorBufferKey,
    language: DocumentLanguage,
}
```

`didOpen` sets the `EditorBufferLanguage` of a buffer, which is `Markdown` or `HostLanguage`. The memo `document_language` reads it.

The `#[key]` field is the identity of the source. Under the hood that identity is a `Key`: the hash of `TypeId<T>` plus the `#[key]` field. Two `DiskFile` values with the same path are the same source. `db.set` of a `DiskFile` with that path replaces the previous one.

If the new value `==` the old value, the epoch does not advance and dependents do not re-invoke.

`db.set` stores the value in a `SourceNode` (`time_updated` plus `Option<Box<dyn DynEq>>`) in a `HashMap<Key, SourceNode>` and returns `SourceId<T>`. Inserting a new key and replacing a value with an unequal one each advance the epoch. That id is `Copy`: a `Key` plus `PhantomData<T>`. It is a type-level proof that a `T` exists in the database. `db.get(id)` takes that proof, looks up the `Key`, downcasts the node to `T`, records a read, and returns `&T`. There is no `Option`. A `SourceId<T>` whose source is missing is a false proof. pico panics. That panic is allowed.

The type system does not stop you from holding a `SourceId` after `remove`. `remove` keeps the key's `SourceNode`, `take`s its value, and stamps it with an incremented epoch. Dependents that read that source see it as changed (`source_node_changed_since` compares the node's newer `time_updated`). The next `get` of the stale id panics. A memo that returns a `SourceId` after the source was removed is handing out a false proof.

A path is not a proof. Looking up by path can miss and return `None`. `#[derive(Source)]` gives `DiskFile::id_for_key(&path)`, the `SourceId<DiskFile>` that `db.set` returns for a `DiskFile` with that path, computed whether or not one is set. `db.try_get(id)` returns `Option<&DiskFile>`. Call sites that have a path and not a `SourceId` intern a `RelativePathToSourceFile` and call `try_get(DiskFile::id_for_key(&path))`.

`get_singleton<T>()` returns `Option<&T>`. A singleton has no `SourceId` you hold as a proof of presence. You ask by type. The config may not have been set.

A path may have a `DiskFile`, one `EditorBuffer` per client that has it open, both, or neither. A read of file text through `file_contents(db, client, path)` reads client `c`'s `EditorBuffer` if present, otherwise `DiskFile`. The path of `built_ins.iso`, which the memo `built_ins_path` returns, is the exception: its text is a constant of the compiler, whatever is on disk or in a buffer. The compiler is another client, `IsographState.compiler_client`.

A singleton has no key field. There is at most one. `ConfigFile` and `CurrentWorkingDirectory` are singletons. `ConfigFile` holds the text of the config, or the message of the error that reading or checking it gave. `handle` sets it again after each edit of the config. The memos `compiler_config`, `project_globs` and `artifact_folder` derive the settings from it. Each of them returns the error of an invalid config. The memo `config_errors` returns that error, the errors of the section `plugins`, an error for each file of a plugin that cannot be read from disk, the errors in the targets of the fields of plugins, and the conflicts between these fields. An unsaved text in an editor does not remove the error about a file. `config_errors` receives a `ClientId`, because `plugin_target_errors` and the memo `plugin_conflicts` ask the plugins about each entity that the client declares. The memo `plugin_field` asks one plugin about one name on one entity, or on every type, and `plugin_field_names` asks it about all names there. Both pass the database and the client to the plugin. Both read the config through the memo `plugin_config`, which returns the value of one plugin and the paths of its files, so a change of the config runs them again only for the plugins whose value changed. The memo `plugin_errors` asks every plugin for the errors in its files. Its readers are `checked_files` and `compiler_errors_in_file`, so a plugin can look up fields to find errors, and no lookup of a field reads `plugin_errors`. `CurrentWorkingDirectory` is the parent directory of the config file, interned at process start. `handle` reads it to convert the `AbsolutePath` of an event. Six memos read it. `artifact_folder` joins it with the output directory of the config. `built_ins_path` computes the path of `built_ins.iso` relative to it. `source_file_paths` matches each path with the globs of the config. `config_errors` and `plugin_config` resolve the paths of the files of the plugins. `file_reports` in `isograph_cli` makes the absolute path of each file with an error. A memo that calls a plugin reads `CurrentWorkingDirectory` too when the plugin calls `plugin_file`. The `ArtifactFolder` that `artifact_folder` returns also holds the config directory. `source_from_artifact_folder` in `typescript_artifacts` takes the directory from there to compute the import of a source file. If the artifact folder is outside of the config directory, that import contains the name of the config directory. The other memos receive `RelativePathToSourceFile` as an argument.

## Memo

```rust
#[memo]
fn extract_iso_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<ExtractedIsoLiterals<TProfile::HostLanguage>> {
    let contents = file_contents(db, client, path).as_ref()?;
    let path = Path::new(path.lookup());
    match IsoSourceKind::of_path(path) {
        IsoSourceKind::Embedded => {
            TProfile::HostLanguage::extract_iso_literals_from_text(path, contents)
        }
        // A `.iso` file. Each declaration is a literal.
        IsoSourceKind::Standalone => { ... }
    }
    .wrap_some()
}
```

pico rewrites the return to `&T`. First argument is `&Database`. There is no `&self`. `HostLanguage::extract_iso_literals_from_text(path: &Path, contents: &str)` is a plain associated function, not a memo; the memo is generic over the profile and calls the profile's host language.

The first argument is `&Database`. The rest are the key, at most eight of them. pico hashes the function identity (the signature text at expansion) plus those arguments. That tuple (`DerivedNodeDescriptor`) identifies the memo's derived node. A type parameter is not an argument. `IsographDb<TProfile>` is a different database type per profile, same as isograph `IsographDatabase<TCompilationProfile>`.

The body must be a pure function of `db` reads and the arguments. No filesystem, no clock, no LSP. Reading the world is `handle` interning a source.

What the body reads becomes a dependency. `db.get(source_id)` is a dependency on that source. Calling another `#[memo]` function from inside the body is a dependency on that memo. That is the edge pico records. A memo records what its own body reads, and nothing that pico executes while it checks a stored memo that the body called. A `MemoRef` passed in as an argument is a key. Reading its contents with `lookup` does not record a dependency; `lookup_tracked` does. isograph shipped a test where a parent took a `MemoRef`, used `lookup`, and kept a stale value when the pointed-to node changed.

pico changes the written return type `T` to `&T`. The value lives in the database. The caller does not clone it. `T` must be `PartialEq` so pico can compare a re-invocation to the stored value.

The result is owned. A memo cannot return a `&str` into a `DiskFile` or an `EditorBuffer`. The source can be replaced; the stored result has to survive that. `IsoLiteral.iso_literal_text` is a `String`. isograph made `IsoLiteralExtraction` owned for this reason.

`#[memo(raw)]` returns `MemoRef<T>` instead of `&T`. Pass that `MemoRef` as an argument to another memo when the identity of the result is the key, not a copy of the value.

A memo that does not return every time it is called with the same key is a bug. Cycles panic.

A memo that returns the whole project schema is one derived node. A change to one file invalidates it. `entity_definition(db, client, name)` is keyed by the name the caller already has. isograph inlined a memo that returned a `Schema`.

## Key

A memo is looked up by the arguments you pass. There is no query that searches the database for "the parse of the literal under the cursor." The caller computes the arguments it already has, and calls the memo with those arguments.

Public APIs take one of:

- `client` and `path`
- `client`, `path`, and a position
- `client` and `EntityName`
- `client` and `SelectableKey`, which holds the parent of a selectable and its `SelectableName`

The APIs that read file text take `client`: semantic tokens and file diagnostics take `client` and `path`; hover, goto definition, and completion take `client`, `path`, and a position. The hover chain takes `lsp_types::Position`. Entity lookup takes `client` and `EntityName`. Selectable lookup takes `client` and `SelectableKey`.

The literal text as a parse intern is how those public functions share a parse. `LiteralId` is the client, the path and the index of a literal in its file. The compiler and the editor pass it between functions. A request still has a path and a position. A literal inserted above changes the `LiteralId` of each later literal in the file, so `declaration_index` runs again, and `literals_declaring_entity` and `definitions_of_name` run again for every name. Parse is interned on the literal text, not on `LiteralId`.

Arguments that are `SourceId<T>` or `MemoRef<T>` are identities already. They are `Copy`. pico never clones them. `RelativePathToSourceFile` is an interned string and `Copy`. Everything else (`String`, interned names) is hashed and interned as a param. A `PathBuf` param is the filesystem leak: pico would hash and clone an OS path on every execute.

An interned owned param is cloned into the param store the first time that value is seen, and cloned out of the param store on every execute of the memo body. A borrowed param (`&T`) is cloned once when interned, not on execute. pico's own tests pin this.

A memo result `T` is stored once in that derived node and returned as `&T`.

A value read from the database is not an argument to another function that has `db`. The argument is the identity the caller already has (`client` and `path`, `LiteralId`, `EntityName`). The inner function reads again.

Source text is `file_contents(db, client, path)`. A function that needs the file takes `client` and `path` and calls `file_contents`. Memos get the text only from `file_contents`. It calls `read_file`, which reads `DiskFile.contents` and `EditorBuffer.contents`, and returns a constant for the path of `built_ins.iso`. The caller does not read the file and pass `contents`. Hover is `client`, `path`, and a position. Semantic tokens for a file is `client` and `path`. Neither takes the file text. `iso_literal_line_index` and `extract_iso_literals` read the file. `iso_literal_line_index` stores the `LineIndex` of the text from the start of the file through the end of the last iso literal or, in a `.iso` file, the last comment. A helper they call that also takes `db` takes `client` and `path` and reads the file itself.

File text as a `String` memo argument is an interned owned param: a new intern per unique file, cloned on every execute. `path` is `Copy`. `db.get` records the source on the memo that uses the text. If the parent reads the file and passes the string, the child's key is the whole file (every edit is a new derived node) and the child does not record a dependency on `file_contents`.

The same for a memo result. The caller has the key. It calls the memo. It does not clone `&T` out of the database to pass as an argument. `document_iso_literal` takes `LiteralId` and reads `document_iso_literals`. `iso_literal_at_lsp_position` returns `LiteralId`, not a cloned parse tree.

`parsed_iso_literal(iso_literal_text: String)` is keyed on the literal interior so two files share a parse. That string is the intern key, not file text forwarded from a parent. File text is never a memo argument.

A function with no `db` is not in pico. `parse_iso_literal` takes `&str`. `LineIndex::new` takes `&str`, and `lsp_semantic_tokens` takes a `&LineIndex`. The memo that has `client` and `path` reads the file and calls that function.

## Iso literals

File text is a source. Extracting the literals in a file is a memo. The literals of an open document are a memo: for a host file they are the extracted literals without `context`, and for a Markdown document they are the literals of its fenced code blocks. The `LiteralId` at a position is a plain function. The literal at a `LiteralId` is a memo. Parsing the literal's text is a memo. There is no memo keyed on a position.

```text
extract_iso_literals(client, path)
  -> file_contents(client, path)
  + TProfile::HostLanguage::extract_iso_literals_from_text(&Path, &str) for a host file
  + standalone_items(&str) for a .iso file

document_iso_literals(client, path)
  -> document_language(client, path)
  + iso_literals_in_file(client, path) for a host file
  + iso_literal_starts_in_file(client, path) for a host file
  + file_contents(client, path) for a Markdown document

iso_literal_at_lsp_position(client, path, Position)
  -> byte_offset_at_lsp_position(client, path, Position)
    -> iso_literal_line_index(client, path)
      -> document_iso_literals(client, path)
      + comment_tokens(client, path)
      + file_contents(client, path)
  + document_iso_literals(client, path)
  + the literal whose text contains the offset

document_iso_literal(LiteralId)
  -> document_iso_literals(client, path)
  + vec[index]

parsed_iso_literal(text)
  -> parse_iso_literal(&str)
```

Semantic tokens for a file (file-semantic-tokens.md):

```text
lsp_semantic_tokens_for_file(client, path)
  -> document_iso_literals(client, path)
  + parsed_iso_literal(text) for each literal
  + selectable_kinds_in_literal(client, text) for each literal
  + comment_tokens(client, path)
  + iso_literal_line_index(client, path)

iso_literal_line_index(client, path)
  -> document_iso_literals(client, path)
  + comment_tokens(client, path)
  + file_contents(client, path)

comment_tokens(client, path)
  -> document_language(client, path)
  + file_contents(client, path) for a .iso file
```

Formatting and `willSaveWaitUntil` (`format_iso_literals(db, client, path)`) read the same memos.

```text
iso_literals_in_file(client, path)
  -> extract_iso_literals(client, path)
  + the text and the context of each literal

iso_literal_starts_in_file(client, path)
  -> extract_iso_literals(client, path)
  + the start of each literal

iso_literal(LiteralId)
  -> iso_literals_in_file(client, path)
  + vec[index]
```

The compile reads `iso_literals_in_file`, which has the `context` that the schema and the host-language errors need. A function whose answer has a position in the file also reads `iso_literal_starts_in_file`, and no other function does. The document-scoped LSP methods read `DocumentIsoLiteral`, which has no `context`.

```rust
struct IsoLiteralStartIndex(pub usize);

#[derive(Clone, PartialEq, Eq)]
struct IsoLiteralExtraction<THostLanguage: HostLanguage> {
    literal: IsoLiteral<THostLanguage::LiteralContext>,
    iso_literal_start_index: IsoLiteralStartIndex,
}

#[derive(Clone, PartialEq, Eq)]
struct IsoLiteral<TLiteralContext> {
    iso_literal_text: String,
    context: Option<TLiteralContext>,
}

#[derive(Clone, PartialEq, Eq)]
struct DocumentIsoLiteral {
    iso_literal_text: String,
    iso_literal_start_index: IsoLiteralStartIndex,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct LiteralId {
    client: ClientId,
    path: RelativePathToSourceFile,
    index: usize,
}

/// The literals of a file in source order, and the errors of the text around
/// them, such as a syntax error.
type ExtractedIsoLiterals<THostLanguage> = (
    Vec<IsoLiteralExtraction<THostLanguage>>,
    Vec<Diagnostic<FileSpan>>,
);

trait HostLanguage {
    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self>;
}

fn iso_literal_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, LiteralSpan)> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    iso_literal_at_file_offset(db, client, path, offset)
}

fn iso_literal_at_file_offset<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    offset: FileOffset,
) -> Option<(LiteralId, LiteralSpan)> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    literals.iter().enumerate().find_map(|(index, literal)| {
        let character = offset
            .in_literal(literal.iso_literal_start_index)?
            .char_after(literal.iso_literal_text.as_str())?;
        (
            LiteralId {
                client,
                path,
                index,
            },
            character,
        )
            .wrap_some()
    })
}

#[memo]
fn document_iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
) -> Option<DocumentIsoLiteral> {
    let literals = document_iso_literals(db, literal_id.client, literal_id.path).as_ref()?;
    literals.get(literal_id.index).cloned()
}

#[memo]
fn parsed_iso_literal(db: &IsographDb, iso_literal_text: String) -> ParsedIsoLiteral {
    parse_iso_literal(iso_literal_text.as_str())
}
```

`HostLanguage::extract_iso_literals_from_text` is not a memo. The function for TypeScript parses the file and finds the calls with the crate `iso_calls`, which the SWC plugin uses too. `compiler_errors_in_file` includes the errors that it returns. The memo `extract_iso_literals` reads `file_contents` and calls `extract_iso_literals_from_text`. `parse_iso_literal` is a plain function over `&str` in the parser crate. `iso_literal_at_lsp_position` is a plain function over a position; it returns the vec index of the literal whose interior contains that position, and the span of the char under it relative to the interior. isograph moved `parse_iso_literal` out of the database crate so the parser would not know about `IsographDatabase`.

`None` from extract is no text for that client (no buffer and no `DiskFile`). `Some(vec![])` is text with no literals. `LiteralId` carries the client because its `index` is a position in that client's text. `None` from `iso_literal_at_lsp_position` is no file, a position past its line's end or past the end of the file, or a position that is not inside any literal text (the JS around the literals, including `iso(` and the closing backtick, and in a Markdown document everything outside its fenced code blocks' literals). `None` from `document_iso_literal` is no file, or `index` past the `document_iso_literals` vec.

The parse memo is keyed on the literal text, not on the file, not on the span in the file, not on `LiteralId`. Two files with the same iso text share a parse.

Callers of `iso_literal_at_lsp_position` pass `path` and a position. The first work is turning that pair into a `LiteralId`. Nothing is stored per position. `document_iso_literal` of that `LiteralId` is one derived node per literal in the file. Callers short-circuit at `parsed_iso_literal(text)`: same string, parse does not re-run.

Work keyed by a position (finding the literal, hover, completion) is a plain function of the position, not a memo (Structuring functions and memos). It reads the `LiteralId`, then the literal and parse. Completion reads the literal and parses a copy of its text with a name inserted at the position. The copy differs for each position, so its parse is not a memo.

Inserting a newline at the top of a one-line file moves the literal to the next line. `iso_literal_line_index` re-invokes and is `!=`. The `LiteralId` at the new position has the same bits (`index: 0`). `document_iso_literal` of that id is the same intern. `parsed_iso_literal` of that text does not re-invoke.

Bytes added on an earlier line, no extra newline, cursor on a later line: same position, extract is `!=` (`iso_literal_start_index` moved), and `iso_literal_at_lsp_position` returns an `==` `LiteralId` (`path` and `index` unchanged). `document_iso_literal` of that id re-invokes and is `!=`. `parsed_iso_literal` of that text does not re-invoke.

`ParsedIsoLiteral` stores spans relative to the literal text. Encoding takes each literal's `iso_literal_start_index` as an offset into the file. A file-absolute span in the parse result would make parse `!=` after a prepend, and dependents of parse would re-invoke even though the tree is the same.

isograph passes a file-absolute `TextSource` into the parse memo. Moving the literal around the file changes that argument, so the parse cache does not hit.

## Public keys and intern

A public function takes a public key. Hover is `client`, `path`, and a position. Semantic tokens for a file are `client` and `path`. An entity is `client` and `EntityName`. A selectable is `client` and `SelectableKey`.

```rust
// a plain function, not a memo
fn hover_for_position(
    db: &IsographDb,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<lsp_types::Hover>;

#[memo]
fn lsp_semantic_tokens_for_file(
    db: &IsographDb,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::SemanticToken>>;

#[memo]
fn entity_definition(
    db: &IsographDb,
    client: ClientId,
    name: EntityName,
) -> Option<EntityDefinition>;

#[memo]
fn selectable_named(
    db: &IsographDb,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Selectable>;
```

Inside the hover chain, `iso_literal_at_lsp_position` takes `client`, `path`, and `lsp_types::Position` and turns them into a `LiteralId`. `parsed_iso_literal_by_id` takes the id and reads `document_iso_literal` and `parsed_iso_literal`. Semantic tokens for the file calls `lsp_semantic_tokens_for_file(client, path)`, which reads `document_iso_literals` and `parsed_iso_literal` and `selectable_kinds_in_literal` of each literal, and encodes with each literal's start index. It also encodes the `comment_tokens` of a `.iso` file.

Hover fires once per position. The functions keyed by position are plain functions, so moving the caret across a literal creates no derived node per character. `document_iso_literal` of a `LiteralId` is one derived node. Every character inside the same literal yields the same text, so `parsed_iso_literal` is one derived node.

After parse, resolve produces names. Goto definition of a selection named `Avatar` has the type of the record and the name from the token. These give the `SelectableKey` of `User.Avatar`. From there on, the call sites have a key, not a file and cursor.

## Structuring functions and memos

These rules decide what each function takes, what it calls, and which functions are memos. They apply to every memo and every LSP handler.

### One step per function

Each function asks the layer below for exactly the one thing it needs, keyed the same way that layer is keyed, and makes one step. A function does not read text, extract literals, parse, and resolve in one body.

The hover chain follows.

```text
hover_for_position(db, client, path, position, artifact_uri)
  -> ast_at_lsp_position(db, client, path, position)
    -> iso_literal_at_lsp_position(db, client, path, position)
      -> byte_offset_at_lsp_position(db, client, path, position)
        -> iso_literal_line_index(db, client, path)
          -> document_iso_literals(db, client, path)
          + comment_tokens(db, client, path)
          + file_contents(db, client, path)
      -> document_iso_literals(db, client, path)
        -> iso_literals_in_file(db, client, path)
          -> extract_iso_literals(db, client, path)
            -> file_contents(db, client, path)
        + iso_literal_starts_in_file(db, client, path)
          -> extract_iso_literals(db, client, path)
    -> parsed_iso_literal_by_id(db, literal_id)
      -> document_iso_literal(db, literal_id)
        -> document_iso_literals(db, client, path)
      -> parsed_iso_literal(db, iso_literal_text)
  + resolve_offset(parsed, offset)
  -> hover_markdown(db, literal_id, node, artifact_uri)
```

`hover_markdown` receives a resolved node and writes the text of the hover. It does not receive file text, a byte offset, or an extraction. `iso_literal_line_index` and `extract_iso_literals` read text, and both read it through `file_contents`. In a Markdown document `document_iso_literals` reads it too, and in a `.iso` file `comment_tokens` does, also through `file_contents`. Every function above them receives offsets, a `LiteralId`, a parse, or a resolved node.

```rust
// from crates/isograph_lsp/src/hover.rs
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<lsp_types::Hover> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    let node = resolve_offset(parsed, cursor.0)?;
    let value = hover_markdown(db, literal_id, node, artifact_uri)?;
    let span = file_span_of_literal_span(db, literal_id, cursor);
    lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
            kind: lsp_types::MarkupKind::Markdown,
            value,
        }),
        range: iso_literal_line_index(db, client, path)
            .as_ref()?
            .range(span)
            .wrap_some(),
    }
    .wrap_some()
}
```

A body that calls `file_contents`, then `TProfile::HostLanguage::extract_iso_literals_from_text`, then `parse_iso_literal`, then resolves, makes four steps in one function. Split it along the chain above.

### File text is read only through `file_contents`

```rust
// from crates/isograph_compiler/src/database.rs
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String>
```

`DiskFile.contents` is a `DiagnosticResult<String>`: the text, or the error of the last attempt to read the file. `file_contents` returns `None` for a file that could not be read, as for a missing one, because its callers need a text. The memo `file_read_error` returns that error. Its readers are `compiler_errors_in_file` and `unreadable_source_files`. Both memos call `read_file`. For the path of `built_ins.iso` it returns the text that is part of the compiler. For any other path it prefers the client's `EditorBuffer` to the `DiskFile`. Only `read_file` and the handler that stores a new text read the two `contents` fields, and `config_errors` reads the one of `DiskFile`, because its errors about the files of the plugins are about the files on disk. `read_file` does not read `disk_file_map` or `editor_buffer_map`; it calls `try_get` of `DiskFile::id_for_key` and `EditorBuffer::id_for_key`. The readers of `disk_file_map` and `editor_buffer_map` are the writers (`set_disk_file`, `remove_disk_file`, `set_editor_buffer`, `remove_editor_buffer`, `remove_editor_buffers_of_client`), and uses that do not read text, such as listing the paths that exist (`source_file_paths`, `all_editor_buffer_paths_of_client`). The memo `source_file_paths` reads the globs of the config once and keeps the paths that match. It does not call a memo for each path, because Pico would check each of those after every edit. When the config is invalid, a path is a source file if it has a `DiskFile` and the extension of a source file. The extension excludes the files of the plugins, which are `DiskFile`s too. The writers touch a map only when a path is added or removed, because `MutView::tracked` bumps the counter on every call. A new text of a file that is already in the map does not run `source_file_paths` again. A function that lists paths and needs each file's text calls `file_contents` for each path.

### The client is an input

Every read of file text is keyed by `ClientId`, because two clients can hold different buffers for one path. Every LSP handler receives the client as its own parameter.

```rust
// from crates/isograph_cli/src/lsp_request_dispatch.rs
handler: impl FnOnce(&TState, ClientId, TRequest::Params) -> LSPRuntimeResult<TRequest::Result>

// from crates/isograph_cli/src/lsp_notification_dispatch.rs
handler: fn(&mut TState, ClientId, TNotification::Params) -> Vec<IsographEffect>

// from crates/isograph_cli/src/adapter.rs
pub(crate) fn semantic_tokens_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::SemanticTokensParams,
) -> LSPRuntimeResult<...>
```

The session loop in `lsp_socket.rs` tags each incoming message with the `ClientId` that `accept_loop` gave to its connection. `LspRequest`, `LspNotification`, and `LspResponse` carry that `client` across the event channel only. `LSPRequestDispatch` and `LSPNotificationDispatch` take it off the payload and pass it to the handler.

A handler's output never contains a `ClientId`. `TRequest::Result` is the LSP result type. `dispatch_lsp_request` routes the reply by the client the request came in on: `live_sessions.reply(client, id)` returns `AfterCompute`, and `after_compute` returns a `SendLspResponseEffect` with the response and that client's `LiveSession.sender`.

### Memos are keyed by the narrowest input that determines the result

```rust
// from crates/isograph_compiler/src/iso_literals.rs
#[memo]
pub fn parsed_iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    iso_literal_text: String,
) -> ParsedIsoLiteral {
    parse_iso_literal(iso_literal_text.as_str())
}
```

The parse depends only on the literal's text, so the literal's text is the only key. The parse is not keyed by client, path, `LiteralId`, or file offset. Every span in `ParsedIsoLiteral` is relative to `iso_literal_text`. A caller that needs file positions adds the literal's `iso_literal_start_index`.

```rust
// from crates/isograph_compiler/src/host_language.rs (IsoLiteralExtraction::span, which format_iso_literals calls)
self.literal.span().in_file(self.iso_literal_start_index)

// from crates/isograph_lsp/src/file_semantic_tokens.rs
LiteralTokens {
    start: literal.iso_literal_start_index,
    tokens: parsed_iso_literal(db, literal.iso_literal_text.clone())
        .tokens
        .as_slice(),
    selectable_kinds: selectable_kinds_in_literal(db, client, literal.iso_literal_text.clone())
        .as_slice(),
}
```

`iso_literal_parse_errors_in_file` moves the span of each parse error by the same offset.

Typing above a literal changes `iso_literal_start_index` and not `iso_literal_text`, so `parsed_iso_literal` does not re-invoke. Identical literal text in two files, or in one path as two clients read it, is one parse.

### Memos return owned values; borrows are plain functions

pico stores a memo's owned `T` and returns `&T`. A memo cannot return a value that borrows from another memo's result. A function whose result borrows from a memo result is a plain function over memo outputs. `IsographResolutionNode<'a>` holds paths such as `IsoLiteralParsePath<'a>` (`PositionResolutionPath<&'a IsoLiteralParse, ()>`), which borrow the `IsoLiteralParse` inside the result of `parsed_iso_literal`. `resolved_position_at_lsp_position` returns an `IsographResolutionNode` with the `LiteralId` and the span of the char, and is therefore a plain function.

Choose memo boundaries deliberately. Each distinct set of memo arguments creates one derived node: a `DerivedNode` (the inner function and the result), its interned params, its recorded dependencies, and a `DerivedNodeRevision` (`time_verified` and `time_updated`). Derived nodes are retained until `run_garbage_collection`, which keeps the last 10_000 top-level calls (Garbage collection). A memo keyed by cursor position creates a derived node for every position the cursor visits, and each of them takes the place of another top-level call. Do not memoize per position unless there is a stated reason. In the hover chain, the functions that take `position` are plain functions, and `iso_literal_line_index(db, client, path)` is keyed by client and path.

### Keyed reads depend on their key, present or absent

A read of one key records a dependency on that key whether the key is present or absent, so a later insert or removal of that key re-invokes the reader. `tracked()` is for iterating the key set.

A keyed lookup is `db.try_get(T::id_for_key(&key))`. It does not read a tracked map.

```rust
// from crates/isograph_compiler/src/database.rs
match db.try_get(EditorBuffer::id_for_key(&EditorBufferKey { client, path })) {
    Some(editor_buffer) => editor_buffer.contents.as_str().wrap_ok().wrap_some(),
    None => db
        .try_get(DiskFile::id_for_key(&path))
        .map(|disk_file| disk_file.contents.as_deref()),
}
```

`try_get` records a dependency on the key's `SourceNode` at that node's `time_updated`. A key that was never set records the initial epoch. `set` of that key inserts the node with an incremented epoch, and `remove` keeps the node, `take`s its value, and increments the epoch, so either one re-invokes the reader. A set or remove of another key does not.

### No `Default` for missing data

A missing key is an absent state, and readers depend on that absence. A read does not insert a default value for a key that is not there, and a type does not implement `Default` to stand in for "not written yet". `file_contents` returns `None` when there is no buffer and no `DiskFile`; it does not insert an empty `DiskFile`. The `#[tracked]` counter has no `Default` for this reason. `MutView::tracked` writes `Counter::next(None)` as its first value.

### Outbound I/O state lives on `IsographState`

```rust
// from crates/isograph_cli/src/state.rs
pub struct IsographState<TProfile: CompilationProfile> {
    pub db: IsographDb<TProfile>,
    pub live_sessions: LiveSessions,
    pub(crate) timers: Timers,
    compiler_client: ClientId,
    pub(crate) config_path: ConfigPath,
    pub(crate) version: ProjectVersion,
    pub(crate) artifact_cycle: Option<ArtifactCycleEvent>,
}
```

State that exists to perform outbound I/O (connections, reply channels, timer guards, and the last published diagnostics of each client, which are in its `LiveSession`) is a field on `IsographState`, not a pico source. Memos take `&IsographDb` and never read it. `IsographState` holds the database, so no memo can reach `IsographState`. Request handlers receive `&state.db`. Data that memos read (file text, editor buffers) lives in the database, keyed by client.

### One line model

Every conversion between an LSP position and a byte offset goes through one `iso_literal_line_index`, which counts columns in UTF-16 code units and treats `\n`, `\r\n`, and `\r` as line breaks. Semantic tokens, formatting, hover, completion, definition, references and document highlight share it. Every span that any of them converts lies inside an iso literal or a comment of a `.iso` file. An error can be outside of every literal, so `lsp_diagnostics_for_file` and the error reports of a compile make a `LineIndex` of the whole text, only when the file has an error.

`LineIndex` (`crates/isograph_lsp/src/line_index.rs`) is owned. `iso_literal_line_index(db, client, path)` is a memo over `document_iso_literals`, `comment_tokens` and `file_contents` that indexes the text through the end of the last iso literal or comment. Typing after the last literal re-invokes it, the new `LineIndex` is `==`, and it backdates, so its readers do not re-invoke. Hover and completion convert positions through `byte_offset_at_lsp_position` over it. A position after the last literal converts to `None`.

## Errors

### A function that gets its answer is done

A function asks for the facts that its answer needs. If it gets them, its answer is correct. If one of them is not available, it returns an error or `None`. It does not ask anything else about the input.

```text
field User.Avatar(size: Missing) @disposable { name }
```

`Missing` is not defined. The type of `size` has no answer. The parent, the name, the directive, the number of parameters and the selection set have answers, and the functions that return them do not know about the mistake. A selection of `Avatar` in another file still resolves, and only the check of its argument for `size` has no type to compare with.

The same holds for text that did not parse. The parser keeps what it recognized, and its result says which part is missing: a slot is `Err`, or a list is not complete. A function reads the part that it needs.

- A part that parsed is an answer. In `a: Number extra` the type of `a` is `Number`.
- A part that did not parse is an `Err` in the tree, and the function that needs this part returns an error.
- "Is this name in the list?" has the answer yes as soon as the name is found. The answer no needs the complete list. The list knows whether it is complete, so the lookup returns a `Result`, as `MemberNames::get` in `iso_value_check` does.

These shapes are wrong:

- A function looks for a parse error inside the span of a node before it uses the node. The function reads every error of the literal and depends on positions, and each function that forgets the question is a bug.
- A function asks whether a whole declaration is valid before it reads one part of it. A mistake in one parameter then hides every other answer about the field.
- A function runs a check and discards the errors to learn whether there were any.
- A function scans text that did not parse for names or types.

### One pass collects every error

Memos run only when something asks for their result. A field that nothing selects can have a parameter of the type `Missing`, and no other memo ever asks for that type. So one pass asks every question about every literal and collects the errors: `project_errors` in `isograph_cli`, which reads `compiler_errors_in_file` for each file through `source_files_with_errors`. The files are those of the memo `checked_files`: the source files, and the files in which a plugin found errors. `compiler_errors_in_file` returns the errors of the plugins at its path together with the errors of the literals. It looks for literals only in source files. For a file that could not be read, `compiler_errors_in_file` returns the read error in place of the errors in its text. `project_errors` also reads the errors of the config from `config_errors`. The compiler writes files only when this pass finds no error. The one exception is `built_ins.iso`, the file that declares the built-in entities. It does not depend on the project, so an error in the project does not make it wrong. The editor shows the errors that `compiler_errors_in_file` returns for each of these files, whether the file is open or not, and the errors of the config.

This pass is why the other functions can stay small. A function that generates a file does not check its input, because no file is written while the project has an error. A new kind of error belongs in this pass.

Upstream has the same pass, `validate_entire_schema` (`../isograph/crates/isograph_schema/src/validate.rs`), and generates files only after it.

### An error has a location inside its literal

A check returns an error with a span relative to the text of the literal, as the parser does. The position of the literal in the file is added where errors are shown. A function that does not show errors does not receive a position, so moving a literal does not run it again.

## Equality and backdating

Each source has a `time_updated` epoch. Each derived node's `DerivedNodeRevision` has `time_verified` (last epoch we checked it) and `time_updated` (last epoch its value actually changed). The database epoch increments when a source is set at a new key, set to a different value, or removed.

pico re-invokes a memo when a dependency's `time_updated` is newer than this memo's last `time_verified`. After re-invoke, it compares the new value to the stored value with `==`.

If they are equal, pico keeps the old `time_updated`. Dependents see no change and do not re-invoke. That is backdating.

```text
syntax highlighting  ->  lsp_semantic_tokens_for_file  ->  document_iso_literals + parsed_iso_literal + selectable_kinds_in_literal + comment_tokens + iso_literal_line_index  ->  extract  ->  file_contents  ->  EditorBuffer or DiskFile
```

Typing JavaScript after the last iso literal re-invokes extract. If the `ExtractedIsoLiterals` are `==` (same texts, same start indices, same context, same errors), extract is backdated. `document_iso_literals` does not re-invoke. `parsed_iso_literal` of the same text does not. `iso_literal_line_index` re-invokes because the file text changed, then `==` and backdates. Encoded tokens do not re-invoke.

Typing JavaScript before a literal changes `iso_literal_start_index`. Extract is `!=`. `document_iso_literals` is `!=` (the literal moved). Encoded file tokens change (`delta_line` / `delta_start`). The tree is relative and `==`. `parsed_iso_literal` of the same text does not re-invoke.

If this memo was already verified in the current epoch, pico returns the stored value without walking dependencies. Two LSP requests in the same epoch (hover and semantic tokens, no edit between them) share extract and parse this way.

`==` decides whether dependents re-invoke. A memo result should be equal when the downstream work should be skipped. `parsed_iso_literal` stores spans relative to the literal text, so a prepend does not make parse `!=`. `document_iso_literals` includes each start index, so a prepend makes it `!=` and file-scoped dependents re-invoke. Presence of a diagnostic does belong, because diagnostics are the output.

`db.set` of a source with `==` contents does not advance the epoch. Re-saving an unchanged file does not re-invoke anything.

## Tracked maps

```rust
struct DiskFileMap(pub BTreeMap<RelativePathToSourceFile, SourceId<DiskFile>>);
```

The map is which paths currently have a `DiskFile`. `db.set` of a `DiskFile` does not update the map. `handle` does both: intern the source, then insert into the map. Remove is the reverse.

`#[tracked]` on the field gives `get_disk_file_map()` / `get_disk_file_map_mut()`.

`tracked()` records a dependency on the whole map. Inserting or removing any path invalidates every memo that used `tracked()`. A memo that iterates every file (compile, "all client declarations") uses `tracked()`.

A memo that reads one key does not use the map. It calls `db.try_get(T::id_for_key(&key))` (Keyed reads depend on their key, present or absent). Adding an unrelated file does not re-invoke a per-file `file_contents`. Iterating `untracked()` is wrong: a newly inserted path is not seen. `file_contents` is the one per-path lookup of text; every other memo that needs text calls it.

`editor_buffer_map` is keyed by `EditorBufferKey { client, path }`, the `#[key]` of `EditorBuffer`. `file_contents` reads `EditorBuffer::id_for_key` of that key, then `DiskFile::id_for_key` of the path on a miss. It reads neither for the path of `built_ins.iso`, whose text is a constant. A keystroke re-invokes only the derived node that read that `EditorBuffer`. An open or close re-invokes only the `file_contents` derived nodes of that client and path. The maps exist for the writers and memos that iterate them (`remove_editor_buffers_of_client`, `apply_disk_scan`, `source_file_paths`), so `handle` still inserts into and removes from them.

A tracked read of a map whose counter was never written records a dependency on the counter's key at the initial epoch. The first counter write inserts that key and advances the epoch. On a fresh database, a `source_file_paths` call before the first insert sees that later insert.

## Intern

`db.intern_value(t)` stores `t` and returns `MemoRef<T>` whose identity is the hash of `t`. The same value interned twice is the same `MemoRef`. `MemoRef` is `Copy`. Looking up the `MemoRef` in a parent memo with `lookup_tracked` is a dependency on that interned node. `lookup` reads the value and does not record a dependency. If a producer re-interns an equal value, the `MemoRef` identity is unchanged and a parent keyed on that `MemoRef` does not re-invoke.

Pass a `MemoRef` as a memo argument when later work is "this declaration," not "whatever currently lives at this name." isograph interns a parsed field declaration and keys `add_client_scalar_selectable_to_entity` on `MemoRef<ClientFieldDeclaration>`.

`db.intern_ref(&t)` clones `t` into the database on first insertion. The caller can drop `t` immediately. Later calls with an equal value reuse the stored copy and its original `time_updated`, even across epochs. Holding a `MemoRef` alone does not keep the node alive across garbage collection.

`intern_value` and `intern_ref` use separate keys. Pico wraps the owned input before hashing so that its type ID differs from the borrowed input's type ID.

## Garbage collection

Sources are not garbage collected. `handle` inserts and removes them.

Derived nodes accumulate until `run_garbage_collection`. `handle` calls it 30 seconds after it last read the errors of files, and at the latest 5 minutes after the first time that it did so since the last collection. It reads them after each change of a source file, of the config, of an editor buffer or of the artifacts, and for `isograph errors` and `isograph compile`. An answer to `isograph graph` counts as such a read. Hover and similar requests do not start a collection. Their results wait for the next one. Pico also records each top-level call until the next collection, so a repeated call uses memory even if its result is stored. A call of `run_garbage_collection` keeps the last 10_000 top-level memo calls (an LRU) and everything reachable from them, plus anything `retain`ed. A top-level call is a memo invoked when no other memo is on the stack. `document_iso_literal` of a `LiteralId` and `parsed_iso_literal` of a text stay if a recent top-level call still reaches them (a later hover in the same literal, or compile). If nothing reaches them, the next call recomputes them.

A compile makes the same few top-level calls for a project of any size, because one memo reads the errors of all files (`source_files_with_errors` in `isograph_cli`) and one reads all generated files (`artifacts` in `typescript_artifacts`). Each returns `MemoRef`s, and `lookup_tracked` of a `MemoRef` is not a top-level call. For the same reason, one memo returns the errors of all files for an editor (`source_file_errors` in `isograph_cli`). A plain function that calls a memo for each file or for each field makes more than 10_000 top-level calls in a large project. A collection then drops the results of the compile, and the next compile computes them again. So the steps of find references and of a rename that read each file with a use are memos of the name, such as `selectable_references` and `selectable_places` in `isograph_lsp`. The checks of a new name that read the whole project or each use are memos of both names. No memo has the position of the cursor as its key.

`retain` marks a top-level call so the LRU will not drop it. Compile can retain the validation memo. `RetainedQuery` panics if dropped without `clear_retain` or `never_garbage_collect`.

## Parser and extract

The parser takes `&str`. Tests call `parse_iso_literal` with a string. Extract is a memo that reads `file_contents` and calls `HostLanguage::extract_iso_literals_from_text`. Tests call `extract_iso_literals_from_text` with a string, or intern `"src/a.ts"`, `insert_disk_file` or `set_editor_buffer`, and call the memo with a `ClientId`. They do not pass a `PathBuf`.

A caller that needs a parse tree calls the parse memo with the key it has. pico returns `&T`. The caller does not clone a whole file's AST out of the database to hand to another memo. That is the same as source text: the inner function has the key and reads; the parent does not pass a value it already read. `iso_literal_at_lsp_position` does not clone the AST either. It returns `LiteralId`.

## Example

A file on disk:

```tsx
export const Avatar = iso(`
  field User.Avatar {
    name
  }
`)(function Avatar() {
  return null;
});
```

`handle` receives a `DiskScan` with those contents and a `RelativePathToSourceFile`, which the watcher made from the path of the OS and the config directory. `handle` `set`s a `DiskFile` keyed by that interned path, and inserts the `SourceId` into `disk_file_map`. Extract and hover take the interned path. They never receive the `AbsolutePath`.

`extract_iso_literals(db, client, path)` reads `file_contents(db, client, path)` (that `DiskFile`, for a client with no buffer), parses the TypeScript, finds the `iso` call, and stores a one-element vec. `iso_literal_text` is the interior of `field User.Avatar`. `iso_literal_start_index` is the byte offset of that interior in the file.

`iso_literal_at_lsp_position` at a position on `name` returns `LiteralId { client, path, index: 0 }`. `document_iso_literal` of that id is the one literal. `parsed_iso_literal` of its text is the selectable declaration. Semantic tokens on that tree are relative to the interior.

The LSP asks for hover at a position on `name`. The handler calls `hover_for_position` with `db`, `client`, `path`, `position` and a function that returns the URI of a generated file. That is the public key. Inside, `iso_literal_at_lsp_position` converts the position to a byte offset through `iso_literal_line_index` and returns the id. Moving the caret along `name` runs the plain functions again with a new position; the `LiteralId` bits are the same. `document_iso_literal` of that id is one derived node. `parsed_iso_literal` of that text is one derived node and does not re-invoke. Resolve uses the offset of that position within the literal. The hover of the selection `name` calls `selectable_named` with the `SelectableKey` of `User.name`.

The user types `const x = 1; ` at the start of the first line (no extra newline). `handle` sets a new `DiskFile`. Extract re-invokes: same text, new `iso_literal_start_index`. The position of `name` is unchanged. `iso_literal_at_lsp_position` returns an `==` `LiteralId` (`index: 0`). `document_iso_literal` of that id re-invokes and is `!=`. `parsed_iso_literal` of that text does not re-invoke. Encoded file tokens change.

The user inserts a newline at the top of the file. The position of `name` moves to the next line. The `LiteralId` at the new position is still `{ client, path, index: 0 }`. `parsed_iso_literal` of that text does not re-invoke. Encoded file tokens change.

The user types the same `field User.Avatar { name }` into a second file. `parsed_iso_literal` of that text is one derived node. The two files have different `LiteralId` paths and share the parse intern.

The user adds a second iso literal at the top of the first file. Extract's vec has two elements. A position on Avatar still finds Avatar. Callers that meant Avatar by name are using `(User, Avatar)`.
