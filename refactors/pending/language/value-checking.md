# Iso argument values

## Which values the parser accepts

Upstream stores strings, untyped objects and lists as values in `../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:49-59`. Upstream parses selection arguments as a delimited list in `../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:551-569`. Iso uses one positional value grammar for selections and directives. The value grammar in [iso-types.md](iso-types.md) reserves block strings for descriptions and requires records to name their type. A list takes its element type from context. Users write `f([1])`, `f([])` or `f([[1], []])`.

### Quoted strings

The string branch of `parse_non_constant_value` changes from

```rust
// from crates/isograph_parser/src/arguments.rs
fn parse_non_constant_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NonConstantValue>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        match cursor.peek().map(|peek| peek.view().item.reference()) {
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral,
            ))) => {
                return NonConstantValue::String(parse_string_literal(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::IntegerLiteral,
            ))) => {
                return NonConstantValue::Integer(parse_integer_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::Identifier,
            ))) => {
                return parse_identifier_value(cursor);
            }
            Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
                return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
            }
            _ => {}
        }
        if let Some(list) = cursor.consume_group_if(
            BracketKind::Bracket,
            IsographSemanticToken::Bracket,
            |cursor, children| {
                ListLiteral(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Bracket),
                    parse_list_literal_value,
                ))
            },
        ) {
            return NonConstantValue::List(list.item).wrap_ok();
        }
        cursor.expected(Expectation::Value).wrap_err()
    })
}
```

to

```rust
// from crates/isograph_parser/src/arguments.rs
if let Some(span) = cursor.consume_token_if(
    NonBracketTokenKind::StringLiteral,
    IsographSemanticToken::String,
) {
    return NonConstantValue::String(StringLiteralValueWrapper(
        span.exclude_ends(1).interned().item,
    ))
    .wrap_ok();
}
```

This replaces `parse_string_literal` with one token read. The text inside the quotes keeps its escapes. The description parser is the only remaining reader of block strings, so the interning function loses its type parameter.

```rust
// from crates/isograph_parser/src/string_value.rs
pub(crate) fn intern_block_string_value<T: From<intern::string_key::StringKey>>(
    interior: &str,
) -> T;
```

```rust
// from crates/isograph_parser/src/string_value.rs
pub(crate) fn intern_block_string_value(interior: &str) -> DescriptionValue {
    clean_block_string(interior).intern().to()
}
```

An argument such as `f("""text""")` receives the expected-value parse error at the block string. The lexer and the description parser continue to handle block strings.

### Step 23

The brace branch and the object variant leave the grammar together.

```rust
// from crates/isograph_parser/src/arguments.rs
Some(ChunkContentItem::Group(group)) if group.opening.item.0 == BracketKind::Brace => {
    return NonConstantValue::Object(parse_object_literal(cursor)?).wrap_ok();
}
```

```rust
// from crates/isograph_parser/src/arguments.rs
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Boolean(BooleanValue),
    List(ListLiteral),
}
```

The existing fallback `cursor.expected(Expectation::Value)` reports the entire group at `f({ x: 1 })`. Its message changes from the list of examples ending with “an object literal” to “a value”. A failed slot keeps its original position so siblings still parse. The formatter requires a successful parse. The record payload in step 29 uses `ObjectLiteral`, `ObjectEntry` and their resolution paths. The free-standing `parse_object_literal`, `parse_object_entry` and `Expectation::ObjectEntry` go away along with the brace branch.

The reader previously built an object and could fail on duplicate keys.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
NonConstantValue::Object(object) => ArgumentValue::Object(object_entries(object)?),
```

Removing this arm removes `object_entries`, `ReaderSelectionSetError::DuplicateObjectKey` and `DuplicateObjectKeyError`. The remaining failure only means an unparsed selection. The three temporary readers return the existing successes or `()` for that failure.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
fn reader_selection_set(selection_set: &SelectionSet) -> Result<ReaderSelectionSet<VariableName>, ()>;
fn reader_selection(selection: &Selection) -> Result<ReaderSelection<VariableName>, ()>;
fn argument_value(value: &NonConstantValue) -> Result<ArgumentValue<VariableName>, ()>;
```

`selectable_reader_selection_set` still maps the failure to `UnparsedSelectionError`. The `Object` arms leave `DirectiveDeserializer`, `untyped_value_errors` and `value_at_step`. The first two stop processing objects and validation loses `ValidationError::DuplicateObjectKey`. The last still resolves `ValueStep::Item` through parsed lists and returns `None` for an entry or payload. Step 30 supplies typed objects to the existing plan printers.
