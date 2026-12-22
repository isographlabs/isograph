# Number arguments

Upstream recognizes integer literals in `isograph/crates/isograph_lang_parser/src/token_kind.rs:40–57` and converts their text to an integer in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:629–639`. The [iso examples](../../pending/language/iso-types-examples.md#values) require one `Number` type and preserve the original text through the plan. The parser records `-0`, `-0.0`, `1.5`, `1e2`, `-1.50E+2` and `9007199254740993` in the same form. The LSP highlights them all as numbers.

## Step 33

The two existing patterns produce one token. The invalid-number patterns still reject leading zeroes, a missing integer part and trailing invalid characters. The same change applies to the token without brackets and to the two conversions in `non_bracket_token.rs`.

```rust
// from crates/isograph_parser/src/token_kind.rs, before
    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)")]
    #[display("floating point value (e.g. '3.14')")]
    FloatLiteral,

    #[regex("-?(0|[1-9][0-9]*)")]
    #[display("integer value (e.g. '0' or '42')")]
    IntegerLiteral,
```

```rust
// from crates/isograph_parser/src/token_kind.rs, after
    #[regex("-?(0|[1-9][0-9]*)")]
    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)")]
    #[display("number (e.g. '42' or '3.14')")]
    NumberLiteral,
```

Before, `parse_non_constant_value` peeked for an integer and `parse_integer_value` required the same token again. A fractional or exponent token produced an expected-value error.

```rust
// from crates/isograph_parser/src/arguments.rs, before
    Integer(IntegerValue),
pub struct IntegerValue(pub common_lang_types::NumberLiteralText);

fn parse_integer_value(cursor: &mut ItemCursor<'_>) -> Result<IntegerValue, WithSpan<AstError>>;
```

After, the parser consumes a number with the same operation it uses for a string. The remaining identifier case uses the existing lookahead to distinguish constructors. The parser exports the new node and path in place of their integer counterparts.

```rust
// from crates/isograph_parser/src/arguments.rs, after
    Number(NumberValue),

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct NumberValue(pub common_lang_types::NumberLiteralText);

pub type NumberValuePath<'a> =
    PositionResolutionPath<&'a NumberValue, NonConstantValueParent<'a>>;
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
if let Some(span) = cursor.consume_token_if(
    NonBracketTokenKind::NumberLiteral,
    IsographSemanticToken::Number,
) {
    return NonConstantValue::Number(NumberValue(span.interned().item)).wrap_ok();
}
```

`IsographResolutionNode::NumberValue(NumberValuePath<'a>)` replaces `IntegerValue`. The completion and navigation matches still treat a number as a leaf. `value_at_step` still has no child to enter. Previously `leftover_token` returned `Integer` for an integer and `Content` for a fraction or exponent. The editor now maps the shared semantic token to `LspTokenType::Number`.

```rust
// from crates/isograph_parser/src/semantic_token.rs, after
SplitToken::NonBracket(NonBracketTokenKind::NumberLiteral) => {
    IsographSemanticToken::Number.wrap_some()
}
```

Upstream passes separate integer and floating-point values to Serde in `isograph/crates/graphql_lang_types/src/graphql_directives.rs:271–292`. Iso has one numeric type. The directive deserializer gives Serde the same numeric representation for `1`, `1.0` and `1e0`. The derived directive type decides whether the argument is allowed.

```rust
// from crates/isograph_compiler/src/directive_set.rs
NonConstantValue::Number(value) => {
    let number = value
        .0
        .lookup()
        .parse()
        .map_err(DirectiveSetError::custom)?;
    visitor.visit_f64(number)
}
```

## Step 34

The checker accepts `scale(1.5)` and reports `NotFinite` at `1e309` when the parameter expects `Number`. Integers, decimals and exponents all have to fit a finite `f64`. The plan keeps the original text so the printer can preserve the sign of negative zero.

```rust
// from crates/iso_value_check/src/number.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;

pub(crate) fn finite_number(number: NumberValue) -> Result<(), NotFinite> {
    if number.0.lookup().parse::<f64>().is_ok_and(f64::is_finite) {
        ().wrap_ok()
    } else {
        NotFinite.wrap_err()
    }
}
```
