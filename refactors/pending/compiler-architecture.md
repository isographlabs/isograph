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

The signatures below leave out `db: &IsographDb<TProfile>` and `client: ClientId`, which every function of layers 2 to 4 takes.

## Definitions: entities

```rust
// from crates/isograph_compiler/src/schema.rs
/// The first definition of an entity. Contains no resolved type.
pub struct EntityDefinition {
    /// `Err` when the list did not parse.
    pub type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    pub description: Option<DescriptionValue>,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    pub body: Result<ConstructorShape, MissingBody>,
}

// from crates/iso_value_check/src/lib.rs
pub enum ConstructorShape {
    Opaque,
    Wrapper,
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<()>>),
}

// from crates/isograph_compiler/src/schema.rs
#[memo]
pub fn entity_definition(name: EntityName) -> Option<EntityDefinition>;

/// The type in the parentheses of `struct Cursor(String)`.
#[memo]
pub fn wrapper_payload(entity: EntityName) -> DiagnosticResult<IsoType>;

/// `Ok(None)` for a variant without a payload.
#[memo]
pub fn variant_payload(entity: EntityName, variant: VariantName) -> DiagnosticResult<Option<IsoType>>;
```

- `entity_definition` is the only function that knows about built-in entities. For `Option` it returns the same struct as for a declared `enum`. Today eleven places in `isograph_compiler` ask whether a name is built in.
- The type of a member is a separate question, for two reasons. A mistake in one member does not hide the others. And `struct A { b: B }` with `struct B { a: A }` would be a cycle in Pico if the definition contained the types.
- The key of a struct is a field, so its type is `field_target` below. No type has a variant for "a key or a variant".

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
// from crates/isograph_compiler/src/field_declaration.rs
/// `None` when the field has no `to`. `Some(Err(_))` when the type after `to`
/// has an error.
#[memo]
pub fn field_target(field: SelectableKey) -> Option<DiagnosticResult<IsoType>>;

#[memo]
pub fn field_type_parameters(field: SelectableKey) -> DiagnosticResult<FieldTypeParameters>;
#[memo]
pub fn field_argument_definitions(field: SelectableKey) -> DiagnosticResult<Vec<ArgumentDefinition>>;
#[memo]
pub fn field_directive_set(field: SelectableKey) -> DiagnosticResult<SelectableDeclarationDirectiveSet>;

/// `field_target` with the bindings applied. `Some(Err(_))` also when the
/// target contains a type parameter that has no binding.
pub fn selected_target(selected: &SelectedField) -> Option<DiagnosticResult<IsoType>>;
```

- `field User.name to String` and the key `name` of `struct User { name: String }` answer these questions in the same way. Only the functions in this section know which of the two a definition is.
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
    /// The record that each body reads, by the location of the body. A body is
    /// the selection set of a declaration, a field, a `when` or an arm.
    pub records: BTreeMap<LiteralSpan, IsoType>,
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

1. **The text alone**: syntax, a repeated alias, parameter, key or arm, a missing alias, an undeclared variable, an unused parameter, a number that is not finite.
2. **The names in the literal**: an unknown type, a wrong number of type arguments, an unknown key or variant of a value such as `Range { from: 1 }`.
3. **The selections**: `errors` of `resolved_field` and `resolved_loadable`. These are an unknown field or variant, a wrong number of arguments, an argument of the wrong type, a missing arm, and a selection set on a field without `to`.
4. **Several literals**: a second definition of a name, names that differ only in case, a field that selects itself on the same record, an argument that grows.

Groups 1 and 2 do not depend on types, so an unknown field no longer hides an undeclared variable inside its arguments. `compiler_errors_in_file` collects the four groups, and `project_errors` collects the files.

## Results: the plan and the generated files

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// `resolved_field(text).value` for the literal that defines `field`.
#[memo]
pub fn selectable_reader_selection_set(field: SelectableKey) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>>;
```

This memo has no positions in its result, so a new line inside a literal runs `resolved_field` again but not the plan. The plan substitutes the variables, orders the steps and merges the readers. It resolves no name and checks nothing. `DeclaredField` and `DeclaredFieldTarget` go away, because `SelectedTarget` states whether the field has a target.

## Results: the editor

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs
/// The record that the selections of `set` read: the entry in `records` for the
/// body that contains `set`.
pub fn record_of_selection_set(facts: &SelectionFacts, set: &SelectionSetPath<'_>) -> Option<IsoType>;
```

- Hover, go to definition and semantic tokens on a selection read `fields` at the location of the name.
- On a variant, they read the record of the enclosing body. The record is an enum, and the entity of the variant is the entity of that enum.
- References use the record and the name, because they also list the uses of a field that nobody has declared yet.
- Completion inside braces calls `record_of_selection_set` and then `fields_on`.
- Each feature matches once on the kind of node under the caret and then has an `EntityName`, a `SelectableKey` or a variant. There is no `ReferenceTarget`.
- Rename needs one definition, places that it can edit and a free name. It does not check the selections around a reference. The errors do that after the edit.

## What goes away

- The walks `validate_selection_set`, `validate_item`, `validate_selection`, `validate_body` and `validate_loadable`, and the walks `reader_selection_set`, `reader_item`, `reader_selection`, `reader_body` and `reader_loadable`. One walk replaces both groups.
- In `selectable_for_path.rs`: `SelectionParent`, `SelectionLookup`, `LiteralRecords`, `RecordStep` and the walks that use them.
- `SelectionDetails`, `Instantiation`, `ResolvedSelection`, `DeclaredField`, `DeclaredFieldTarget`, `selectable_target`, and `Option<Result<NestedSelectionSet, ()>>`.
- `resolved_declaration`, `constructor_shape`, `named_type_head`, `entity_named`, `member_type`, and the types `EntityMember`, `MemberName` and `MemberType`.
- `KeyedField`, `FieldOverlap` and `UnresolvedParent`.

## What the user sees

- More mistakes at once, because an unknown name no longer hides the mistakes inside it. In `match o { _ => { nada }, None => {} }` only the position of `_` is an error today, and afterwards the unknown field `nada` is one too. In `g(1, true) { nada }` with a missing type argument, `true` and `nada` are also reported.
- When the parent type of a field has an error, as in `field Missing.Page { a }`, the selections in it have no hover, completion or go to definition until the parent is fixed. Today the editor guesses from the name.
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
