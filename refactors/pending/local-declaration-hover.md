# Hover on a declaration outside the source files

Upstream resolves entity names through the schema and formats the resolved name and description at `isograph/crates/isograph_lsp/src/hover.rs:72-78,345-353`. In i2, [the declaration hover contract](../past/selection-hover-and-definition.md) uses the first definition of a project name. [The mental model](../../docs-website/docs/design-docs/mental-model.md#sources) restricts lookup to the sources of the reference's context. A Markdown fence or a host document outside the source globs can contain a declaration which contributes nothing to those sources. Hover on that declaration's own name describes the parsed declaration even if a project definition has the same name.

In an isolated `iso` fence or excluded host buffer, the name in `entity Foo jibberish` hovers as `entity **Foo**`. The name in `struct Foo` hovers as `struct **Foo**` even while the body is missing. The name in `field Foo.bar to User "The user"` hovers as `field **Foo.bar**: **User**` followed by the description. A missing or unsupported target omits the target. A project declaration still uses the first definition, including built-ins. A reference still needs an in-scope definition. Type parameters retain local definition and reference navigation and have no hover.

Before this change the hover asks for a schema item even on a declaration outside the project. The two formatting functions require complete items, including their definition locations.

```rust
// from crates/isograph_lsp/src/hover.rs, before
fn hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: IsographResolutionNode<'_>,
) -> Option<String>;

fn entity_hover_markdown(entity: &Entity) -> String;
fn selectable_hover_markdown(selectable: &Selectable) -> String;
```

The existing declaration projections in `crates/isograph_compiler/src/schema.rs:307,501` become public and `isograph_compiler` re-exports them. Their bodies stay unchanged. Both project and document hover use the same keyword and target classification.

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub fn keyword_of(declaration: &EntityDeclaration) -> EntityKeyword;
pub fn selectable_kind_of_declaration(declaration: &SelectableDeclaration) -> SelectableKind;
```

```rust
// from crates/isograph_lsp/src/hover.rs, after
fn hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    node: IsographResolutionNode<'_>,
) -> Option<String>;

fn entity_hover_markdown(
    name: EntityName,
    keyword: EntityKeyword,
    description: Option<DescriptionValue>,
) -> String;

fn selectable_hover_markdown(
    parent: EntityName,
    name: SelectableName,
    target: Option<EntityName>,
    description: Option<DescriptionValue>,
) -> String;
```

`hover_for_position` passes the resolved literal ID. `hover_markdown` checks the immediate parent of an entity name or selectable name. Only a declaration's own name uses the document when `document_language` is Markdown or the client’s `source_file_paths` set excludes its path. Markdown short-circuits before reading source paths. The source set includes disk and editor membership and is already a dependency of project lookup. No new membership state is required.

The local path passes the real keyword and name or the written field parent, name, available target and description to the formatter. It constructs no schema item. Every other node follows the existing `entity_or_selectable_of_node` path. `entity_or_selectable_hover_markdown` projects the same formatter inputs from project metadata. Definition, references, completion and diagnostics keep their existing data sources.
