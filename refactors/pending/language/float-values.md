# Float arguments

Upstream accepts an integer and parses it into a machine number in `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:628–640`. The [number examples](iso-types-examples.md#values) require the original text of a float as well. The token already covers both fractions and exponents at `crates/isograph_parser/src/token_kind.rs:44–49`.

## Step 33

Before this change `FloatLiteral` was a leftover token with the role `Content`. The parser now consumes it as a value before dispatching on the next token, using the same method as a string. Both the successful parse and the leftover token have the role `IsographSemanticToken::Float`. The editor highlights a float as a number.

```rust
// from crates/isograph_parser/src/arguments.rs, after
#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct FloatValue(pub common_lang_types::NumberLiteralText);

pub type FloatValuePath<'a> =
    PositionResolutionPath<&'a FloatValue, NonConstantValueParent<'a>>;

if let Some(span) = cursor.consume_token_if(
    NonBracketTokenKind::FloatLiteral,
    IsographSemanticToken::Float,
) {
    return NonConstantValue::Float(FloatValue(span.interned().item)).wrap_ok();
}
```

The new `NonConstantValue::Float(FloatValue)` resolves to `IsographResolutionNode::FloatValue(FloatValuePath<'a>)`. It has no definition or child values. The directive deserializer reports an error for a float. The checker reports `IsoSyntax::Float` until step 34.

## Step 34

The checker requires the built-in `Number` as it does for integers. A finite value lowers to `ArgumentValue::Number(float.0)`. The SWC printer already retains the original text and applies the sign separately at `crates/typescript_artifacts/src/swc.rs:536–547`. The compiler reports `ValidationError::NotFinite(NotFinite)` at the literal for `1e309`. A failed numeric conversion gets the same diagnostic. The helper handles conversion failure without assuming a lexer invariant.

```rust
// from crates/isograph_compiler/src/number.rs
pub(crate) fn finite_number(float: FloatValue) -> Result<(), NotFinite>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;
```
