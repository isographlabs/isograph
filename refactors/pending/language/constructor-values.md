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
