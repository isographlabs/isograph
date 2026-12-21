# Values with a constructor

## Step 27

Upstream reads a variable after a dollar sign at `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:593–610`. The iso grammar in [the language design](iso-types.md) uses a bare name for a variable and a name followed by parentheses for a wrapper. The lookahead in `crates/isograph_parser/src/selections.rs:73` distinguishes a name from an alias before assigning its semantic token. The same lookahead separates constructors from variables and booleans.

The [integration plan](iso-types-integration.md#pr-27-the-parser-reads-wrapper-values) defines the nodes and parents under `NonConstantValue`. At this step `ValueType` has only its name, `ConstructorPayload` has only `Wrapped`, and `ValueTypeParent` and `WrappedValueParent` have only the `Entity` case. The entity name's parent gains `ValueType(ValueTypePath<'a>)`. The parser accepts `Cursor()`, `Cursor("a")` and `Cursor("a", "b")`. Each payload keeps its position. The checker decides arity in step 28.

```rust
// from crates/isograph_parser/src/arguments.rs, before
return parse_identifier_value(cursor);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
if let Some(ChunkContentItem::Group(group)) = cursor.peek_kind_after_next()
    && group.opening.item.0 == BracketKind::Parenthesis
{
    return parse_constructed_value(cursor);
}
return parse_identifier_value(cursor);
```

The name reader in `crates/isograph_parser/src/types.rs:167` gains crate visibility. The constructor reader consumes the name and the following group. A missing group after a type with explicit arguments will produce `Expectation::Constructor` when step 35 introduces those arguments.

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>>;

fn consume_wrapped_value(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedValue>>;
```

The second reader uses the parentheses and separator handling of `consume_argument_list`. Each chunk calls `parse_non_constant_value(cursor).map(PayloadValue)`. The resolution node includes each of the paths below. Completion and navigation skip the containers. The existing entity name lookup handles the leaf.

```rust
// from crates/isograph_parser/src/arguments.rs
pub type ValueTypePath<'a> = PositionResolutionPath<&'a ValueType, ValueTypeParent<'a>>;
pub type EntityValuePath<'a> = PositionResolutionPath<&'a EntityValue, NonConstantValueParent<'a>>;
pub type WrappedValuePath<'a> = PositionResolutionPath<&'a WrappedValue, WrappedValueParent<'a>>;
pub type PayloadValueSlotPath<'a> =
    PositionResolutionPath<&'a Slot<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>>;
pub type PayloadValuePath<'a> = PositionResolutionPath<&'a PayloadValue, PayloadValueSlotPath<'a>>;
```

Step 27 extends the existing value matches for lists, literals and variables with the following case. The directive reader rejects a constructed value in a directive. The plan cannot receive a checked wrapper yet, so its address lookup returns `None` for that branch.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
NonConstantValue::Entity(_) => {
    report(ValidationError::UnsupportedIsoSyntax(IsoSyntax::WrapperValue).with_span(value.location));
    return None;
}
```

## Step 29

Upstream collects object entries in source order in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:640–658,690–705`. An iso record needs the entity name, as specified in [the integration plan](iso-types-integration.md#pr-29-the-parser-reads-record-values). The parser reads `Range { from: 1, to: 16 }` and `Range {}`. An isolated brace group still reports an expected value. Duplicate keys and malformed entries retain their positions. For `Range { from:, to: 16 }`, the diagnostic belongs to the missing value and the `to` entry survives.

Before, only parentheses select the constructor reader. The only payload is `Wrapped`, and `ObjectLiteral` has `NonConstantValueParent<'a>` as its parent.

```rust
// from crates/isograph_parser/src/arguments.rs, before
pub enum ConstructorPayload {
    Wrapped(#[parent_variant(Entity)] WrappedValue),
}
pub type ObjectLiteralPath<'a> =
    PositionResolutionPath<&'a ObjectLiteral, NonConstantValueParent<'a>>;
```

After, `parse_non_constant_value` admits either `BracketKind::Parenthesis` or `BracketKind::Brace` after a name. The `ObjectLiteral` derive and path both use the enclosing entity value. The payload's span includes the braces.

```rust
// from crates/isograph_parser/src/arguments.rs, after
pub enum ConstructorPayload {
    Wrapped(#[parent_variant(Entity)] WrappedValue),
    Record(ObjectLiteral),
}
pub type ObjectLiteralPath<'a> = PositionResolutionPath<&'a ObjectLiteral, EntityValuePath<'a>>;
```

The payload read inside `parse_constructed_value` changes from

```rust
// from crates/isograph_parser/src/arguments.rs
    let payload = consume_wrapped_value(cursor)
        .ok_or_else(|| cursor.expected(Expectation::Constructor))?
        .map(ConstructorPayload::Wrapped);
```

to

```rust
// from crates/isograph_parser/src/arguments.rs
    let payload = consume_wrapped_value(cursor)
        .map(|wrapped| wrapped.map(ConstructorPayload::Wrapped))
        .or_else(|| {
            cursor.consume_group_if(
                BracketKind::Brace,
                IsographSemanticToken::Brace,
                |cursor, children| {
                    ConstructorPayload::Record(ObjectLiteral(children.item.parse_each_chunk(
                        cursor,
                        Expectation::Separator(BracketKind::Brace),
                        parse_object_entry,
                    )))
                },
            )
        })
        .ok_or_else(|| cursor.expected(Expectation::Constructor))?;
```

The brace group reuses the original entry parser from `0c4b30016` verbatim. The existing slot and name paths cover the key and value. `Expectation::ObjectEntry` returns with its original message. `Expectation::Constructor` lists both opening delimiters.

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_object_entry(cursor: &mut ItemCursor<'_>) -> Result<ObjectEntry, WithSpan<AstError>> {
    let (name, value) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Reference),
                Expectation::ObjectEntry,
            )
        },
        parse_non_constant_value,
    )?;
    ObjectEntry {
        name: name.map(ValueKeyNameWrapper),
        value,
    }
    .wrap_ok()
}
```

Until step 30 checks record values, a record reports `IsoSyntax::RecordValue` at the constructor. On the step 27 base the single unsupported wrapper diagnostic becomes a choice by payload. When step 28 supplies wrapper checking, only the record arm reports unsupported syntax.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
let syntax = match constructor.payload.item {
    ConstructorPayload::Wrapped(_) => IsoSyntax::WrapperValue,
    ConstructorPayload::Record(_) => IsoSyntax::RecordValue,
};
report(ValidationError::UnsupportedIsoSyntax(syntax).with_span(value.location));
```

## Step 31

Upstream reads the dot between a type and a field as a separate token in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:114–123`. Iso accepts the qualified variant values in [the integration plan](iso-types-integration.md#pr-31-the-parser-reads-variant-values). `Size.Compact` has no payload. `Option.Some(5)` has a wrapped payload. `Size.` reports a missing variant and leaves the next argument available. The syntax tree distinguishes absent parentheses, empty parentheses and a list of payload slots.

Before, `parse_non_constant_value` treats a bare identifier followed by parentheses or braces as a constructor. After, the dot also selects the constructor reader.

```rust
// from crates/isograph_parser/src/arguments.rs, after
                return match cursor.peek_kind_after_next() {
                    Some(ChunkContentItem::Group(group))
                        if matches!(
                            group.opening.item.0,
                            BracketKind::Parenthesis | BracketKind::Brace
                        ) =>
                    {
                        parse_constructed_value(cursor)
                    }
                    Some(ChunkContentItem::NonBracket(NonBracketToken(
                        NonBracketTokenKind::Period,
                    ))) => parse_constructed_value(cursor),
                    _ => parse_identifier_value(cursor),
                };
```

Before, `parse_constructed_value` reads the type and requires parentheses or braces. After, it consumes a dot if present immediately after reading the type. Otherwise it continues with the existing payload read. `Expectation::Variant` reports “a variant, like 'Compact'”. The constructor expectation lists all three alternatives.

```rust
// from crates/isograph_parser/src/arguments.rs, after
    if cursor
        .consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .is_some()
    {
        let variant = require_interned_identifier(
            cursor,
            IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            Expectation::Variant,
        )?
        .map(VariantNameWrapper);
        return NonConstantValue::Variant(
            VariantValue {
                entity,
                variant,
                payload: consume_wrapped_value(cursor),
            }
            .boxed(),
        )
        .wrap_ok();
    }
```

Before, only `EntityValue` contains a `ValueType` or a `WrappedValue`. After, `NonConstantValue` gains `Variant(Box<VariantValue>)`. The parser exports `VariantValue` and its path. The variant name has a distinct use in a value, alongside the declaration case in `types.rs`.

```rust
// from crates/isograph_parser/src/arguments.rs, after
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    #[parent_variant(Value)]
    pub variant: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}

pub type VariantValuePath<'a> = PositionResolutionPath<&'a VariantValue, NonConstantValueParent<'a>>;

#[derive(Debug)]
pub enum ValueTypeParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum WrappedValueParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}
```

```rust
// from crates/isograph_parser/src/types.rs, after
#[derive(Debug)]
pub enum VariantNameWrapperParent<'a> {
    Declaration(VariantDeclarationPath<'a>),
    Value(crate::VariantValuePath<'a>),
}
```

The new resolution node `VariantValue(VariantValuePath<'a>)` receives the same treatment as `EntityValue` for navigation and completion. The variant declaration assertion matches the declaration parent explicitly. The directive reader rejects a variant like any other constructed value. Until step 32, a plan address cannot descend into a variant. The value checker reports the following error for a variant alongside the existing cases.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
NonConstantValue::Variant(_) => {
    report(ValidationError::UnsupportedIsoSyntax(IsoSyntax::VariantValue).with_span(value.location));
    return None;
}
```

## References in constructor arguments

Upstream visits each object entry in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:640–658`. The i2 reference walk at `d41ddd632` visits every parsed wrapper payload even when the field is missing. The same walk covers nested constructors in records and variants.

```rust
// from crates/isograph_compiler/src/references.rs, before
let ConstructorPayload::Wrapped(wrapped) = entity.payload.item.reference();
let payloads = items_that_parsed(wrapped.0.reference())
    .flat_map(|payload| value_references(payload.item.0.item.reference()));
std::iter::once(entity_reference(entity.entity.item.name))
    .chain(payloads)
    .boxed()
```

In step 29 the entity case of `value_references` matches each payload separately. Each branch returns one iterator over the name and parsed children.

```rust
// from crates/isograph_compiler/src/references.rs, after
            let name = std::iter::once(entity_reference(entity.entity.item.name));
            match entity.payload.item.reference() {
                ConstructorPayload::Wrapped(wrapped) => name
                    .chain(items_that_parsed(wrapped.0.reference()).flat_map(|payload| {
                        value_references(payload.item.0.item.reference())
                    }))
                    .boxed(),
                ConstructorPayload::Record(record) => name
                    .chain(items_that_parsed(record.0.reference()).flat_map(|entry| {
                        value_references(entry.item.value.item.reference())
                    }))
                    .boxed(),
            }
```

In step 31 `wrapped_value_references` extracts the step 27 payload walk. The wrapped arm becomes `name.chain(wrapped_value_references(wrapped)).boxed()`. The new variant arm in the same match over values uses the helper on a present payload.

```rust
// from crates/isograph_compiler/src/references.rs, after
fn wrapped_value_references(
    wrapped: &WrappedValue,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>> {
    items_that_parsed(wrapped.0.reference())
        .flat_map(|payload| value_references(payload.item.0.item.reference()))
}
```

```rust
// from crates/isograph_compiler/src/references.rs, after
        NonConstantValue::Variant(variant) => std::iter::once(entity_reference(variant.entity.item.name))
            .chain(variant.payload.iter().flat_map(|payload| wrapped_value_references(payload.item.reference())))
            .boxed(),
```

## Step 30

Upstream validates object fields against the expected object and recursively checks the values at `isograph/crates/isograph_schema/src/validate_argument_types.rs:300–351,409–445`. Its fields are selectables. Iso records declare their keys directly, and their values name their constructor. An iso argument `Range { to: 16, from: 1 }` has the same plan and generated code as `Range { from: 1, to: 16 }`. The [record examples](iso-types-examples.md) and [integration plan](iso-types-integration.md#pr-30-record-values-are-checked) specify the diagnostics.

### Checking the name

The check of a wrapper's name in step 28 applies to all the constructors. Before the extraction, the entity case of `check_value` reads the name, calls `entity_shape`, and checks the expected type inline.

```rust
// from crates/isograph_compiler/src/check_value.rs, before
            let written = entity.entity.item.name;
            let name = written.item.0;
            let named = entity_shape(db, client, name)
                .inspect_err(|problem| {
                    report(problem.validation_error().with_span(written.location))
                })
                .ok()?;
            let arguments = match expected {
                IsoType::Entity(expected) if expected.name() == name => expected.arguments(),
                IsoType::Entity(_) | IsoType::Parameter(_) => {
                    report(
                        ValidationError::NameMismatch(NameMismatch {
                            found: name,
                            expected: expected.clone(),
                        })
                        .with_span(written.location),
                    );
                    return None;
                }
            };
```

After, `check_value` retains the name and borrows the shape from the database and the arguments from the expected type. The helper receives the spanned name and returns both borrows after the same checks. No argument vector or shape is copied. The variant check can use the same function.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
            let written = entity.entity.item.name;
            let name = written.item.0;
            let (named, arguments) = check_entity(db, client, written, expected, report)?;
```

```rust
// from crates/isograph_compiler/src/check_value.rs, after
fn check_entity<'db, 'ty, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: WithSpan<EntityNameWrapper>,
    expected: &'ty IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, &'ty [IsoType])>;
```

### The name in a plan

Before, the plan keeps only a record's entries. Its TypeScript printer produces an array of entries, and `push_argument_value_text` starts the name with a brace.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
    Object(BTreeMap<ValueKeyName, ArgumentValue<TVariable>>),
```

After, `field_declaration` exports the following data through `lib.rs`. The rest of `ArgumentValue` is unchanged. `compose_value` copies the entity, composing the value of every entry as before. `first_variable_at` visits `record.entries` and keeps the entry key in `ValueStep::Entry`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
    Object(ObjectArgumentValue<TVariable>),

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record.entries.iter()
                .map(|(key, entry)| (key.dereference(), compose(entry)))
                .collect(),
        }),
```

The object printer shares the `kind` entry with wrappers and variants. The first pair holds the entity as a string literal and all other pairs follow in key order. The existing object case in `libs/isograph-runtime/src/executionPlan.ts:342–346` passes these pairs to `Object.fromEntries`. Before, a wrapper or variant built the pair inline and a record had no such pair.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
    let kind_entry = |name| literal(Expression::String(name)).map(|value| entry("kind", value));
```

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
        ArgumentValue::Object(record) => {
            let values = std::iter::once(kind_entry(record.entity.to_string()))
                .chain(record.entries.iter().map(|(key, value)| {
                    argument_value_expression(value).map(|value| entry(key.lookup(), value))
                }))
                .collect::<Result<_, _>>()?;
            return tagged("Object", "value", Expression::Array(values));
        }
```

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
    let mut entries = kind_entry(kind)?.wrap_vec();
```

The text used for plan names includes the entity before the brace, as in `Range{from:1 to:16}`.

```rust
// from crates/typescript_artifacts/src/names.rs, after
        ArgumentValue::Object(record) => {
            text.push_str(record.entity.lookup());
            text.push('{');
            push_separated(text, record.entries.iter(), |text, (key, entry)| {
                text.push_str(key.lookup());
                text.push(':');
                push_argument_value_text(text, entry);
            });
            text.push('}');
        }
```

### Checking a record

Before, `check_value` reports unsupported syntax for a record before checking the name. `value_at_step` cannot enter a record.

```rust
// from crates/isograph_compiler/src/check_value.rs, before
let ConstructorPayload::Wrapped(wrapped) = entity.payload.item.reference() else {
    report(
        ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::RecordValue)
            .with_span(value.location),
    );
    return None;
};
```

After, `check_value` checks the name first and matches the declared shape with the written payload. The wrapper case still uses the declared type for the plan and the applied type for the child. Each record key's type is substituted only when checking a supplied value of that key. The reverse pairing of a wrapper and braces reports `ConstructorShapeMismatch::Wrapper` and a record with parentheses reports `Record`. Enum, list and other opaque mismatches keep their step 28 errors at the entire value.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
(Shape::Struct(Payload::Record(keys)), ConstructorPayload::Record(record)) => {
    let entries = check_record(
        record, keys, value.location, scope.parse_errors, report,
        |child, declared, report| {
            let applied = named.applied_type(declared, arguments)?;
            check_value(db, client, scope, selected, child, applied.reference(), report)
        },
    )?;
    return ArgumentValue::Object(ObjectArgumentValue { entity: name, entries }).wrap_some();
}
```

`check_record` walks the parsed entries in source order with `items_that_parsed` and the same `insert_into_set_if_unique` as the record declaration. The set includes unknown names and keys whose values failed. The first entry wins. Each later entry reports its duplicate at the key. An unknown first key reports its own error at the key. Neither case checks the entry's value. A previous error suppresses the returned map but leaves the checks on subsequent entries in place, as in `check_arguments`. The same `parse_error_in` check as the argument list suppresses missing-key errors when the record has a parse error. Otherwise each absent key gets one diagnostic on the whole constructor. Only a complete, valid record returns a map.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
fn check_record<TReport: FnMut(WithSpan<ValidationError>)>(
    record: &ObjectLiteral,
    keys: &BTreeMap<ValueKeyName, IsoType>,
    location: Span,
    parse_errors: &[WithSpan<ParseError>],
    report: &mut TReport,
    check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &IsoType,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<BTreeMap<ValueKeyName, ArgumentValue<VariableName>>>;
```

`IsoSyntax::RecordValue` disappears. `ValidationError` gains the three key errors. The duplicate message matches the one before step 23.

```rust
// from crates/isograph_compiler/src/validation.rs, after
    #[error("This record does not write the key `{0}`.")]
    MissingKey(ValueKeyName),
    #[error("The constructor of this record declares no key `{0}`.")]
    UnknownKey(ValueKeyName),
    #[error("This object has more than one entry named `{0}`.")]
    DuplicateObjectKey(ValueKeyName),
```

The address lookup uses the key rather than the source order. The existing `ValueStep::Payload` and `ValueStep::Item` paths stay separate.

```rust
// from crates/isograph_compiler/src/plan_error.rs, after
        (NonConstantValue::Entity(entity), ValueStep::Entry(key)) => {
            let ConstructorPayload::Record(record) = entity.payload.item.reference() else {
                return None;
            };
            items_that_parsed(record.0.reference())
                .find(|entry| entry.item.name.item.0 == key)
                .map(|entry| entry.item.value.reference())
        }
```

### Record key navigation

Upstream uses the parent type and selectable name for go to definition in `isograph/crates/isograph_lsp/src/goto_definition.rs:172–201`. Iso keys belong to a record and can coexist with a field of the same name. Navigation uses the entity and key separately from the selectable. Hovering over `from` in `Range { from: 1, to: 16 }` shows “key **from** of `Range`, of type `Number`”. In `struct Pair<T> { left: T, right: T }`, the hover on `left` shows `Pair<T>` and `T`. Go to definition returns the matching key declarations. Find references returns the matching keys in constructor arguments and can include the first declaration.

The following signatures supersede the member lookup in the [integration plan](iso-types-integration.md#pr-32-variant-values-are-checked). The schema exports a key with its parent. The location reader follows the iterator of `entity_definitions`. The editor can take just the first definition for references, or collect all of them for go to definition. Record keys have a source location. Variant navigation in step 32 introduces members without source locations.

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityMember {
    pub entity: EntityName,
    pub member: MemberName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Key(ValueKeyName),
}

pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> impl Iterator<Item = DefinitionLocation>;

fn record_keys(
    declaration: &EntityDeclaration,
    key: ValueKeyName,
) -> impl Iterator<Item = &RecordKeyDeclaration>;

#[memo]
pub fn member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<(EntityType, IsoType)>;
```

`record_keys` iterates the matching parsed entries in one record. `member_definitions` visits the source declarations in order and applies `DefinitionLocation::of_name` to each matching key. This lookup works even if the type refers to a missing declaration.

Only hover asks for `member_type`. The memo reads the first declaration through `entity_literal` and the first matching key through `record_keys`. It resolves that key's type with `resolve_type_with` in the scope of `resolved_type_parameters`. To show the declared parent, `EntityHead::apply` uses each type parameter as its own argument. A missing key, an invalid parameter list or an unresolved annotation returns `None`. Errors on sibling keys and in the bodies of referenced declarations leave this answer intact. The memo result contains no spans.

Before, the navigation match ignored `ValueKeyNameWrapper` and `value_references` visited only each entry's value. After, `entity_or_selectable_of_node` uses the parent on the existing key path. A separate navigation target lets each editor operation choose the lookup it needs. The compiler records the key use immediately before the nested value references. The declaration remains separate from those uses.

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after
pub(crate) enum NavigationTarget<'a> {
    Schema(DiagnosticResult<EntityOrSelectable>),
    TypeParameter(DeclaredTypeParameter<'a>),
    Member(EntityMember),
}
```

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after
        IsographResolutionNode::ValueKeyNameWrapper(path) => {
            let entity = match path.parent.reference() {
                ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                    entry.parent.parent.parent.inner.entity.item.name.item.0
                }
                ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                    key.parent.parent.parent.inner.name.item.0
                }
            };
            NavigationTarget::Member(EntityMember {
                entity,
                member: MemberName::Key(path.inner.0),
            })
            .wrap_some()
        }
```

```rust
// from crates/isograph_compiler/src/references.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceTarget {
    Entity(EntityName),
    Selectable(SelectableKey),
    Member(EntityMember),
}
```

```rust
// from crates/isograph_lsp/src/definition.rs, after
        Some(NavigationTarget::Member(member)) => member_definitions(db, client, member).collect(),
```

```rust
// from crates/isograph_lsp/src/hover.rs, after
        Some(NavigationTarget::Member(member)) => {
            let MemberName::Key(key) = member.member;
            let (parent, ty) = member_type(db, client, member).as_ref()?;
            format!("key **{key}** of `{parent}`, of type `{ty}`").wrap_some()
        }
```

The reference search takes its name and declaration directly. Entities and selectables supply both through the existing methods. A member supplies `ReferenceTarget::Member(member)` and `member_definitions(db, client, member).next()`.

```rust
// from crates/isograph_lsp/src/references.rs, before
fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &EntityOrSelectable,
) -> References;
```

```rust
// from crates/isograph_lsp/src/references.rs, after
fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
    declaration: Option<DefinitionLocation>,
) -> References;
```
