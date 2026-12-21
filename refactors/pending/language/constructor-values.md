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
