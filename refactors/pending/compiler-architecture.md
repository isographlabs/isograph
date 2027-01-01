# The architecture of the compiler

The compiler answers questions about the project: what a name refers to, which record a selection reads, what a field receives. Each question has one function. The errors, the execution plan, the generated files and the editor all call that function.

Most fixes of the last week corrected one of several functions that answer the same question:

- Which record does a nested selection read? `validation.rs`, `field_declaration.rs` and `selectable_for_path.rs` each walk the selection set to find out, and the three have different rules for `_`.
- Does a field have a target? `field_target`, `selectable_kind`, `declared_field`, `selectable_target` and `target_detail_of_declaration` each read the `to` clause.
- What is an entity? `entity_named`, `constructor_shape`, `named_type_head`, `resolved_declaration`, `member_type`, `variant_signature` and `variants_for_entity` each find the first definition, and each has a separate branch for built-in entities.

## Four layers

Each layer calls only the layers above it in this list.

1. **Text.** `parsed_iso_literal(text)` returns the tree of one literal, with positions relative to the literal. It knows nothing about the project.
2. **Definitions.** What exists: the entities and the fields, and the types that their headers write. This layer never reads a selection set.
3. **Selections.** What each selection of one literal refers to. One pass over the literal finds this, and returns the answers and the errors together.
4. **Results.** The errors of the project, the execution plan, the generated files and the answers of the editor. This layer looks nothing up by name. It reads the answers of layers 2 and 3.

rust-analyzer has the same structure. Its `InferenceResult` (`crates/hir-ty/src/infer.rs`) holds the types, the resolved fields and the diagnostics of one body, and both its checks and its editor features read it. Upstream Isograph has three walks, as i2 does today: `validate_selection_sets.rs:68`, `create_merged_selection_set.rs:557` and `parent_and_selectable_for_path.rs:149`.

Two rules hold in every layer:

- One private function finds the definition for each kind of name. Each fact is a memo over that function, and all other code reads only these memos. The resolution of a type reads only the type parameters, so a new key in `struct User` does not run it again for each field `to User`. [isograph-standards.md](../../docs-website/docs/design-docs/isograph-standards.md#definitions) has the rules.
- A question that follows selections from field to field is a loop in a plain function over a memo of one field, as in `self_selection.rs`. It is never a memo that calls itself, because a field can legally select itself after `fn`, and Pico panics on a cycle.

The signatures below leave out `db: &IsographDb<TProfile>` and `client: ClientId`, which every function of layers 2 to 4 takes.

## Definitions: entities

```rust
/// The first definition of an entity, from a literal or from a plugin.
/// Private to its module.
struct EntityDefinition {
    description: Option<DescriptionValue>,
    type_parameters: TypeParameterNames,
    /// `false` when text that did not parse can declare a type parameter.
    every_type_parameter_parsed: bool,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    body: Result<EntityDefinitionBody, MissingBody>,
}

/// `Err` has the names that parsed when a part of the list did not.
type TypeParameterNames = Result<Box<Slice<TypeParameterName>>, Box<Slice<TypeParameterName>>>;

enum EntityDefinitionBody {
    Opaque,
    Wrapper(Result<IsoType, ()>),
    Struct(StructBody),
    Enum(MemberNames<VariantName, Variant>),
}

struct StructBody {
    members: MemberNames<ValueKeyName, Member>,
    /// The key with `@id`. `Err` when a key that did not parse can have it.
    id: Result<Option<ValueKeyName>, ()>,
}

struct Member {
    /// The type as it is written. Nobody has checked that its entities exist.
    /// `Err` when it did not parse.
    type_: Result<IsoType, ()>,
    description: Option<DescriptionValue>,
}

struct Variant {
    /// `None` when the variant has no payload.
    payload: Option<Result<IsoType, ()>>,
    description: Option<DescriptionValue>,
}

/// `None` when the entity is not defined, as in each memo below.
#[memo]
fn entity_definition(name: EntityName) -> Option<EntityDefinition>;

#[memo]
fn type_parameters(name: EntityName) -> Option<Result<Box<Slice<TypeParameterName>>, ()>>;

/// The first key of this name.
#[memo]
fn declared_key(entity: EntityName, key: ValueKeyName) -> Option<Member>;

/// The names of the keys or variants, and which variants have a payload.
#[memo]
pub fn entity_body(name: EntityName) -> Option<Result<ConstructorShape, MissingBody>>;

#[memo]
pub fn entity_description(name: EntityName) -> Option<DescriptionValue>;

#[memo]
pub fn id_member(name: EntityName) -> DiagnosticResult<Option<SelectableKey>>;

/// The type in the parentheses of `struct Cursor(String)`, with the type
/// arguments of `record`.
pub fn wrapper_payload(record: &EntityType) -> Result<IsoType, ()>;

/// `Unit` for a variant without a payload.
pub fn variant_payload(record: &EntityType, variant: VariantName) -> Result<IsoType, ()>;

/// The type of the value of a key, as it is declared: `Array<Term>`.
pub fn record_key_type(record: &EntityType, key: ValueKeyName) -> Result<IsoType, ()>;
```

- Two functions make an `EntityDefinition`: one from a parsed literal, one from the `Entity` of a plugin. Neither looks up another entity. The built-in entities are literals in `built_ins.iso`.
- The memos of the types check that the entities in a type exist and have that many type arguments. Until then, a type from a literal and a type from a plugin are the same unchecked `IsoType`.
- The payload functions take the record, so the payload of `Some` on `Option<Pet>` is `Pet`. The memos by name, which contain `T`, are private.
- The checked type of a member is a memo of its own, for two reasons. A mistake in one member does not hide the others. And `struct A { b: B }` with `struct B { a: A }` would be a cycle in Pico if the definition contained the checked types.
- The key of a struct is a field. `field_target` below is the record that a selection on the key reads, and `record_key_type` is the type of its value. The two differ for `terms: Array<Term>`, where a selection reads `Term`. No type has a variant for "a key or a variant".

## Definitions: fields

A field is found by the record and a name. The record is an entity with its type arguments, or a type parameter.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs
pub struct SelectedField {
    pub field: SelectableKey,
    /// The type parameters of `field` whose types are known.
    pub bindings: BTreeMap<TypeParameterName, IsoType>,
}

/// The first definition of `name` whose parent matches `record`.
pub fn field_on(record: &IsoType, name: SelectableName) -> Option<SelectedField>;

/// Every field that a selection on `record` can name.
pub fn fields_on(record: &IsoType) -> impl Iterator<Item = SelectedField>;
```

`field_on(Page<Number>, items)` returns the key `Page.items` and `{ T: Number }`. It reads the definitions of `items` on `Page` and those on every type (`field<T> T.items`), and nothing about other entities.

The other questions take the key:

```rust
// from crates/isograph_compiler/src/selectable_definition.rs
/// The record that a selection set on the field reads. `None` when the field
/// has no `to`. `Some(Err(_))` when the type after `to` has an error. For a key
/// of the type `Array<X>` this is `X`.
#[memo]
pub fn field_target(field: SelectableKey) -> Option<DiagnosticResult<IsoType>>;

#[memo]
pub fn parent_type_parameters(field: SelectableKey) -> DiagnosticResult<Box<Slice<TypeParameterName>>>;
/// The type parameters after the name. One that the parent also has is left
/// out.
#[memo]
pub fn field_type_parameters(field: SelectableKey) -> DiagnosticResult<Box<Slice<TypeParameterName>>>;
#[memo]
pub fn field_argument_definitions(field: SelectableKey) -> DiagnosticResult<Vec<ArgumentDefinition>>;
#[memo]
pub fn field_directive_set(field: SelectableKey) -> DiagnosticResult<SelectableDeclarationDirectiveSet>;
/// What a step of `field` calls: the function of the project, `selectMember`
/// or `selectListMember`.
#[memo]
pub fn field_function(field: SelectableKey) -> DiagnosticResult<SelectableFunction>;

// from crates/isograph_compiler/src/field_declaration.rs
#[memo]
pub fn field_parent(field: SelectableKey) -> DiagnosticResult<IsoType>;
/// `field_target` with the bindings applied. `Some(Err(_))` also when the
/// target contains a type parameter that has no binding.
pub fn selected_target(selected: &SelectedField) -> Option<DiagnosticResult<IsoType>>;
```

- `field User.name to String` and the key `name` of `struct User { name: String }` answer these questions in the same way. So does a field of a plugin. Three functions convert these sources into one struct, `SelectableDefinition` (`selectable_definition.rs`), which is private and has no syntax nodes. The one for a key reads `declared_key` and the type parameters of the struct, and not the literal. Each function in this section is a memo that reads one fact of it.
- `selected_target` depends on one binding at a time. In `get<Missing>` the type argument has no answer, but the target of `field Root.get<T>(key: T) to User` is still `User`.

## Selections: one pass over a literal

```rust
// from crates/isograph_compiler/src/resolve_selection.rs
pub struct ResolvedSelections<T> {
    /// What the plan and the generated types read. `None` when a selection has
    /// an error.
    pub value: Option<T>,
    pub facts: SelectionFacts,
}

pub struct SelectionFacts {
    /// The field of each selection, by the location of its name.
    pub fields: BTreeMap<LiteralSpan, SelectedField>,
    /// The record that a selection reads, by the location of the selection set
    /// that contains it, or by its own location when it follows `fn() =>`.
    pub records: BTreeMap<LiteralSpan, IsoType>,
    /// The names in `fields` whose selections read the record of the
    /// declaration itself when the declaration runs. A selection below a `fn`
    /// runs later and is not included.
    pub own_record: BTreeSet<LiteralSpan>,
    pub errors: Vec<Diagnostic<LiteralSpan>>,
}

/// `None` when the literal is not a field with a selection set, or when its
/// parent type has an error.
#[memo]
pub fn resolved_field(text: String) -> Option<ResolvedSelections<ReaderSelectionSet<VariableName>>>;

/// `None` when the literal is not a `fn`.
#[memo]
pub fn resolved_loadable(text: String) -> Option<ResolvedSelections<ReaderLoadable<VariableName>>>;
```

- One mistake removes one answer. In `{ missing, friend { name } }`, `fields` contains `friend` and `name`, `errors` has the error for `missing`, and `value` is `None`.
- `value` can be all or nothing because the plan and the files are only made for a project without errors.
- The key is the text, as it is for the parse. What a selection refers to does not depend on the file that contains it. The same function therefore serves a literal in a Markdown document.
- `check_arguments` already works like this. It returns the values and reports the errors in one pass, and the new pass calls it for each selection.
- The payload of `_` is a type parameter of that arm. Its body can select the fields that are on every type. The pass walks the body once and puts the payload of each variant in place of the parameter.
- An arm names its variant wherever it stands, also after `_`. The errors, the plan and the editor each have a different rule for this today.

`value` has no positions and states each case exactly:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection<TVariable, TType = IsoType> {
    pub name: SelectableKey,
    /// Empty in a plan, which has no types.
    pub type_arguments: Vec<TType>,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub target: SelectedTarget<TVariable, TType>,
}

pub enum SelectedTarget<TVariable, TType = IsoType> {
    /// The field has no `to`.
    Opaque,
    /// The field has a `to`, and the selection has no selection set. Holds the
    /// type of the record.
    WholeRecord(TType),
    Body(ReaderBody<ReaderSelectionSet<TVariable, TType>, ReaderMatch<TVariable, TType>>),
}
```

`WholeRecord` holds the type because the generated parameter type of the field contains it. Without it, `param_type.rs` looks up the target of the field a second time.

A selection set on a field without `to` cannot be written in this type. The pass reports that mistake, and nothing after the pass asks about it again. That was the subject of #1855.

## Results: errors

Each error belongs to the first group that has the facts to find it. A later group that misses the same fact returns no answer and reports nothing, so each mistake is reported once.

1. **The text alone**: syntax, an undeclared variable, an unused parameter, a repeated parameter or key in the header, an unknown directive, a directive in the wrong place, a wrong argument of a directive, and an arm after `_`.
2. **The names in the header**: an unknown type, and a wrong number of type arguments.
3. **The selections**: `errors` of `resolved_field` and `resolved_loadable`. These are every other mistake in a selection set, such as an unknown field or variant, a repeated or missing alias, a wrong argument, a missing arm, and a selection set on a field without `to`.
4. **Several literals**: a second definition of a name, names that differ only in case, a field that selects itself on the same record, an argument that grows. The last two read `own_record` and `fields`, and walk no selection set.

Variables are checked in the whole literal. Nothing else is checked below a field that cannot be resolved:

```text
field Root.page(id: String) => {
  missing(id: $nope) { nada(id: $id) }
}
```

The errors are the unknown field `missing` and the undeclared variable `$nope`. `nada` has no error, because its record is not known, and `$id` counts as used.

The function of the first group has no `db`, so it cannot read a type:

```rust
// from crates/isograph_compiler/src/validation.rs
fn text_errors(parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

`compiler_errors_in_file` collects the four groups, and `project_errors` collects the files.

## Results: the plan and the generated files

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// `resolved_field(text).value` for the literal that defines `field`.
#[memo]
pub fn selectable_reader_selection_set(field: SelectableKey) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>>;
```

The result is `Ok(None)` for a definition without a selection set, which includes every key. This memo has no positions in its result, so a new line inside a literal runs `resolved_field` again but not the plan. The plan substitutes the variables, orders the steps and merges the readers. It resolves no name and checks nothing. `DeclaredField` and `DeclaredFieldTarget` go away, because `SelectedTarget` states whether the field has a target.

## Results: the editor

- Hover, go to definition and semantic tokens on a selection read `fields` at the location of the name.
- On a variant, they read the entry in `records` for the body around the variant. The record is an enum, and the entity of the variant is the entity of that enum.
- References use the record and the name, because they also list the uses of a field that nobody has declared yet.
- Completion inside braces reads the entry in `records` for the selection set and then calls `fields_on`.
- Each feature matches once on the kind of node under the caret and then has an `EntityName`, a `SelectableKey` or a variant. There is no `ReferenceTarget`.
- Rename needs one definition, places that it can edit and a free name. It does not check the selections around a reference. The errors do that after the edit.

## What goes away

- The walks `validate_selection_set`, `validate_item`, `validate_selection`, `validate_body` and `validate_loadable`, and the walks `reader_selection_set`, `reader_item`, `reader_selection`, `reader_body` and `reader_loadable`. One walk replaces both groups.
- In `selectable_for_path.rs`: `SelectionParent`, `SelectionLookup`, `LiteralRecords`, `RecordStep` and the walks that use them.
- `SelectionDetails`, `Instantiation`, `ResolvedSelection`, `DeclaredField`, `DeclaredFieldTarget`, `selectable_target`, and `Option<Result<NestedSelectionSet, ()>>`.
- `resolved_declaration`, `constructor_shape`, `entity_named`, `member_type`, and the types `EntityMember`, `MemberName` and `MemberType`.
- `KeyedField`, `FieldOverlap` and `UnresolvedParent`.
- `SelectionSet::fields_on_record`, `field_on_record` in `self_selection.rs`, and the lookup of a field in `growing_argument.rs`.

## What the user sees

- An undeclared variable is reported also when it is below an unknown field. When a field is known and one of its arguments is wrong, the mistakes in its selection set are reported too, because its record is known.
- When the parent type of a field has an error, as in `field Missing.Page => { a }`, the selections in it have no hover, completion or go to definition until the parent is fixed. Today the editor guesses from the name.
- The duplicate check compares each field with every earlier field of the same name that can be on the same record. Today it skips earlier fields that are themselves duplicates. With three definitions, where the second overlaps both others, the third is now also an error until the second is removed.

## Order

Each step is one or more PRs, and i2 works after each.

Steps 1 to 4 do not wait for each other:

1. `field_on`, `fields_on`, and an index of the definitions by entity and name. The keys of a struct become fields here.
2. `entity_definition`, `wrapper_payload` and `variant_payload`.
3. The error groups 1 and 2.
4. `SelectedTarget` in the plan and in the generated types. This follows the new layout of the generated folder, which changes the same types.

Steps 5 and 6 follow in order:

5. `resolved_field` and `resolved_loadable`, for the errors and the plan. The two old walks go away in the same PR. This needs `field_on` from step 1, the payloads from step 2, the smaller checks from step 3 and the type from step 4.
6. The editor reads `facts`, first `fields` and then `records`, and `selectable_for_path.rs` shrinks to the functions that go from a node to its body.

This work does not depend on the document at all: the layout of the generated folder, the directives, the `iso` calls of the compiler and the plugins, the values that a `fn` captures, the timers of the daemon, the record of the generated folder, and the default output folder.
