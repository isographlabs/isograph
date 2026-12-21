use span::WithOptionalSpan;

use crate::IsographSemanticToken;

pub fn format_recorded(text: &str, tokens: &[WithOptionalSpan<IsographSemanticToken>]) -> String {
    let formatted = tokens.iter().fold(
        Formatted {
            out: String::new(),
            indent: 0,
            previous: Previous::Nothing,
        },
        |formatted, token| formatted.with_token(text, token),
    );
    wrap_iso_literal(&formatted.out)
}

struct Formatted {
    out: String,
    indent: usize,
    previous: Previous,
}

#[derive(Copy, Clone)]
enum Previous {
    Nothing,
    Comma,
    Token(PreviousToken),
}

/// `role` does not distinguish an opening bracket from a closing bracket, so
/// `list` records which one the token was.
#[derive(Copy, Clone)]
struct PreviousToken {
    role: IsographSemanticToken,
    list: ListIndent,
}

impl Formatted {
    fn with_token(self, text: &str, token: &WithOptionalSpan<IsographSemanticToken>) -> Self {
        // A comma is always recorded with location `None`, even when the source
        // has a comma, so there is no text to slice.
        if token.item == IsographSemanticToken::Comma {
            return Formatted {
                out: self.out + ",",
                indent: self.indent,
                previous: Previous::Comma,
            };
        }
        let span = token
            .location
            .expect("only Comma is recorded with location None");
        let lexeme = &text[span.as_usize_range()];
        let role = token.item;
        let list = list_indent(role, lexeme);
        // A closing bracket gets the indent of the line that holds its opening
        // bracket, as in `foo: {\n}`.
        let indent = match list {
            ListIndent::Close => self.indent - 1,
            ListIndent::Open | ListIndent::Neither => self.indent,
        };
        let mut out = self.out;
        apply_gap(&mut out, gap(self.previous, role, lexeme), indent);
        out.push_str(lexeme);
        Formatted {
            out,
            // An opening bracket increases the indent of the lines after it.
            // The line break after it comes from the gap before the next token.
            indent: match list {
                ListIndent::Open => indent + 1,
                ListIndent::Close | ListIndent::Neither => indent,
            },
            previous: Previous::Token(PreviousToken { role, list }),
        }
    }
}

fn wrap_iso_literal(body: &str) -> String {
    std::iter::once("\n")
        .chain(body.lines().flat_map(|line| ["  ", line, "\n"]))
        .collect()
}

enum Gap {
    None,
    Space,
    Line,
}

#[derive(Copy, Clone)]
enum ListIndent {
    Open,
    Close,
    Neither,
}

fn list_indent(role: IsographSemanticToken, lexeme: &str) -> ListIndent {
    match (role, lexeme) {
        (IsographSemanticToken::AngleBracket, "<")
        | (IsographSemanticToken::Brace, "{")
        | (IsographSemanticToken::Parenthesis, "(")
        | (IsographSemanticToken::Bracket, "[") => ListIndent::Open,
        (IsographSemanticToken::AngleBracket, ">")
        | (IsographSemanticToken::Brace, "}")
        | (IsographSemanticToken::Parenthesis, ")")
        | (IsographSemanticToken::Bracket, "]") => ListIndent::Close,
        _ => ListIndent::Neither,
    }
}

fn gap(previous: Previous, role: IsographSemanticToken, lexeme: &str) -> Gap {
    match previous {
        Previous::Nothing => Gap::None,
        Previous::Comma => Gap::Line,
        Previous::Token(PreviousToken {
            list: ListIndent::Open,
            ..
        }) => Gap::Line,
        Previous::Token(PreviousToken {
            role: prev,
            list: ListIndent::Close | ListIndent::Neither,
        }) => {
            if role == IsographSemanticToken::Description
                || prev == IsographSemanticToken::Description
            {
                Gap::Line
            } else if space_after(prev) || space_before(role, lexeme) {
                Gap::Space
            } else {
                Gap::None
            }
        }
    }
}

fn space_after(role: IsographSemanticToken) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword | IsographSemanticToken::Colon
    )
}

fn space_before(role: IsographSemanticToken, lexeme: &str) -> bool {
    matches!(
        role,
        IsographSemanticToken::Keyword | IsographSemanticToken::At
    ) || lexeme == "{"
}

fn apply_gap(out: &mut String, gap: Gap, indent: usize) {
    match gap {
        Gap::None => {}
        Gap::Space => out.push(' '),
        Gap::Line => {
            out.push('\n');
            for _ in 0..indent {
                out.push_str("  ");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_recorded;
    use crate::parse_iso_literal;

    fn formatted(text: &str) -> String {
        let parsed = parse_iso_literal(text);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        format_recorded(text, parsed.tokens.as_slice())
    }

    #[test]
    fn angle_groups_break() {
        assert_eq!(
            formatted("struct Page<T> { items: Array<T> }"),
            "\n  struct Page<\n    T,\n  > {\n    items: Array<\n      T,\n    >,\n  }\n"
        );
    }

    #[test]
    fn one_selection_breaks_and_trailing_comma() {
        assert_eq!(
            formatted("field Query.x{id}"),
            "\n  field Query.x {\n    id,\n  }\n"
        );
    }

    #[test]
    fn two_selections_one_per_line_with_commas() {
        assert_eq!(
            formatted("field Query.x { id, name }"),
            "\n  field Query.x {\n    id,\n    name,\n  }\n"
        );
        assert_eq!(
            formatted("field Query.x { id, name, }"),
            "\n  field Query.x {\n    id,\n    name,\n  }\n"
        );
    }

    #[test]
    fn empty_braces_break() {
        assert_eq!(formatted("field Query.x {}"), "\n  field Query.x {\n  }\n");
    }

    #[test]
    fn empty_parens_break() {
        assert_eq!(
            formatted("field Query.x { user() }"),
            "\n  field Query.x {\n    user(\n    ),\n  }\n"
        );
    }

    #[test]
    fn empty_object_breaks() {
        assert_eq!(
            formatted("field Query.x { user({}) }"),
            "\n  field Query.x {\n    user(\n      {\n      },\n    ),\n  }\n"
        );
    }

    #[test]
    fn empty_value_list_breaks() {
        assert_eq!(
            formatted("field Query.x { foo([]) }"),
            "\n  field Query.x {\n    foo(\n      [\n      ],\n    ),\n  }\n"
        );
    }

    #[test]
    fn value_list_breaks() {
        assert_eq!(
            formatted("field Query.x { foo([1, 2]) }"),
            "\n  field Query.x {\n    foo(\n      [\n        1,\n        2,\n      ],\n    ),\n  }\n"
        );
    }

    #[test]
    fn entrypoint_is_on_its_own_indented_line() {
        assert_eq!(
            formatted("entrypoint Query.HomeRoute"),
            "\n  entrypoint Query.HomeRoute\n"
        );
    }

    #[test]
    fn entity_is_on_its_own_indented_line() {
        assert_eq!(formatted("entity Pet"), "\n  entity Pet\n");
        assert_eq!(formatted("\n\n   entity    Pet\n"), "\n  entity Pet\n");
    }

    #[test]
    fn a_wrapper_payload_breaks() {
        assert_eq!(
            formatted("struct Cursor(String)"),
            "\n  struct Cursor(\n    String,\n  )\n"
        );
    }

    #[test]
    fn record_keys_break() {
        assert_eq!(
            formatted("struct Range { from: Number }"),
            "\n  struct Range {\n    from: Number,\n  }\n"
        );
    }

    #[test]
    fn variants_break() {
        assert_eq!(
            formatted("enum Size { Compact, Between(Range) }"),
            "\n  enum Size {\n    Compact,\n    Between(\n      Range,\n    ),\n  }\n"
        );
    }

    #[test]
    fn to_has_spaces() {
        assert_eq!(
            formatted("field Pet.x to Image { id }"),
            "\n  field Pet.x to Image {\n    id,\n  }\n"
        );
    }

    #[test]
    fn nested_object_and_args_break() {
        assert_eq!(
            formatted("field Query.x { user({ b: true }, false) }"),
            "\n  field Query.x {\n    user(\n      {\n        b: true,\n      },\n      false,\n    ),\n  }\n"
        );
    }

    #[test]
    fn variable_list_breaks() {
        assert_eq!(
            formatted("field Query.user(id:ID,x:Int){id}"),
            "\n  field Query.user(\n    id: ID,\n    x: Int,\n  ) {\n    id,\n  }\n"
        );
    }

    #[test]
    fn description_is_on_its_own_line() {
        assert_eq!(
            formatted("field Pet.x\n\"desc\"\n{id}"),
            "\n  field Pet.x\n  \"desc\"\n  {\n    id,\n  }\n"
        );
    }

    #[test]
    fn no_tokens_is_a_newline() {
        assert_eq!(format_recorded("", &[]), "\n");
    }

    #[test]
    fn a_blank_line_after_a_comma_does_not_change_the_print() {
        let pretty = formatted("field Pet.fullName @foo(123, qux) { id }");
        (0usize..=4).for_each(|spaces| {
            let src = format!(
                "field Pet.fullName @foo(\n    123,\n    qux,\n  ) {{\n    id,\n{}\n  }}",
                " ".repeat(spaces)
            );
            assert_eq!(formatted(&src), pretty, "spaces={spaces}");
        });
    }

    #[test]
    fn at_has_a_space_before() {
        let out = formatted("field Query.x { id @loadable }");
        assert!(out.contains("id @loadable"), "{out}");
    }

    #[test]
    fn dot_stays_glued() {
        assert!(formatted("field Query.x { id }").contains("Query.x"));
    }

    #[test]
    fn failed_parse_is_not_formatted() {
        let parsed = parse_iso_literal("not a declaration");
        assert!(!parsed.errors.is_empty());
    }
}
