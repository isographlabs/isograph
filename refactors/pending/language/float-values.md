# Number arguments

Upstream recognizes integer literals in `isograph/crates/isograph_lang_parser/src/token_kind.rs:40–57` and converts their text to an integer in `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:629–639`. The [iso examples](iso-types-examples.md#values) require one `Number` type and preserve the original text through the plan. The parser records `-0`, `-0.0`, `1.5`, `1e2`, `-1.50E+2` and `9007199254740993` in the same form. The LSP highlights them all as numbers.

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

Two compiler readers care whether the text contains a fraction or exponent. The lexer already validated the whole token. This query on its text is shared by the directive deserializer and the number check.

```rust
// from crates/isograph_compiler/src/number.rs, after
pub(crate) fn fraction_or_exponent(text: &str) -> Option<()> {
    text.contains(['.', 'e', 'E']).to_option()
}
```

The directive deserializer previously received only integers in the numeric case and called `visitor.visit_i64`. The same conversion rejects an integer outside the signed 64-bit range at its own span. A number containing a fraction or exponent is an unsupported directive value even if it denotes a whole number.

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
NonConstantValue::Number(value) => {
    let text = value.0.lookup();
    if fraction_or_exponent(text).is_some() {
        return DirectiveSetError::custom("A directive argument cannot be a floating-point value.")
            .wrap_err();
    }
    visitor.visit_i64(
        text.parse().map_err(|_| DirectiveSetError::IntegerDoesNotFitI64(self.0.location))?,
    )
}
```

For selections the existing integer check compares the literal's type to `Number` and passes the original text to the plan. Until step 34 the new forms report unsupported syntax at the literal.

```rust
// from crates/isograph_compiler/src/check_value.rs, step 33
NonConstantValue::Number(number) => {
    if fraction_or_exponent(number.0.lookup()).is_some() {
        report(
            ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::FractionOrExponent)
                .with_span(value.location),
        );
        return None;
    }
    literal("Number".intern().to())?;
    ArgumentValue::Number(number.0)
}
```

## Step 34

The checker accepts `scale(1.5)` and reports `ValidationError::NotFinite(NotFinite)` at `1e309` when the parameter expects `Number`. The ordinary integer path keeps its existing range and precision policy. The number check replaces the temporary `IsoSyntax::FractionOrExponent` case. The printer uses the original text and a separate unary minus in `crates/typescript_artifacts/src/swc.rs:529–538`.

```rust
// from crates/isograph_compiler/src/check_value.rs, step 34
NonConstantValue::Number(number) => {
    literal("Number".intern().to())?;
    if let Err(error) = finite_number(number.dereference()) {
        report(ValidationError::NotFinite(error).with_span(value.location));
        return None;
    }
    ArgumentValue::Number(number.0)
}
```

```rust
// from crates/isograph_compiler/src/number.rs, step 34
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("This number has no finite value as a `Number`.")]
pub struct NotFinite;

pub(crate) fn finite_number(number: NumberValue) -> Result<(), NotFinite> {
    let text = number.0.lookup();
    if fraction_or_exponent(text).is_none() || text.parse::<f64>().is_ok_and(f64::is_finite) {
        ().wrap_ok()
    } else {
        NotFinite.wrap_err()
    }
}
```
