use span::WithOptionalSpan;

use crate::IsographSemanticToken;

pub fn format_recorded(text: &str, tokens: &[WithOptionalSpan<IsographSemanticToken>]) -> String {
    let formatted = tokens.iter().fold(
        Formatted {
            out: String::new(),
            indent: 0,
            previous: Previous::Nothing,
            open_groups: Vec::new(),
        },
        |formatted, token| formatted.with_token(text, token),
    );
    wrap_iso_literal(&formatted.out)
}

struct Formatted {
    out: String,
    indent: usize,
    previous: Previous,
    /// The groups that enclose the next token, innermost last.
    open_groups: Vec<GroupLayout>,
}

/// How a group lays out its items.
#[derive(Copy, Clone)]
enum GroupLayout {
    /// `{`, `[` and the `(` of a list: one item per line.
    Lines,
    /// `<` and the `(` of a wrapped type or value: every item on the line of
    /// the opening bracket. Holds the token before the opening bracket, which
    /// is the previous token again after the closing bracket.
    Inline(Previous),
}

#[derive(Copy, Clone)]
enum Previous {
    Nothing,
    Comma,
    Token(PreviousToken),
}

/// `role` does not distinguish an opening bracket from a closing bracket, so
/// `side` records which one the token was.
#[derive(Copy, Clone)]
struct PreviousToken {
    role: IsographSemanticToken,
    side: BracketSide,
}

impl Formatted {
    fn with_token(self, text: &str, token: &WithOptionalSpan<IsographSemanticToken>) -> Self {
        let innermost = self.open_groups.last().copied();
        // A comma is always recorded with location `None`, even when the source
        // has a comma, so there is no text to slice.
        if token.item == IsographSemanticToken::Comma {
            let out = match innermost {
                // The next item writes the comma, so the last item has none.
                Some(GroupLayout::Inline(_)) => self.out,
                Some(GroupLayout::Lines) | None => self.out + ",",
            };
            return Formatted {
                out,
                previous: Previous::Comma,
                ..self
            };
        }
        let span = token
            .location
            .expect("only Comma is recorded with location None");
        let lexeme = &text[span.as_usize_range()];
        let role = token.item;
        let side = bracket_side(role, lexeme);
        // A closing bracket of a list gets the indent of the line that holds
        // its opening bracket, as in `foo: {\n}`.
        let indent = match (side, innermost) {
            (BracketSide::Closing, Some(GroupLayout::Lines)) => self.indent - 1,
            _ => self.indent,
        };
        let mut out = self.out;
        if let (
            Previous::Comma,
            Some(GroupLayout::Inline(_)),
            BracketSide::Opening | BracketSide::Neither,
        ) = (self.previous, innermost, side)
        {
            out.push(',');
        }
        apply_gap(
            &mut out,
            gap(self.previous, innermost, role, lexeme, side),
            indent,
        );
        out.push_str(lexeme);
        let mut open_groups = self.open_groups;
        let this = Previous::Token(PreviousToken { role, side });
        let (indent, previous) = match side {
            BracketSide::Opening => {
                let layout = group_layout(self.previous, role);
                open_groups.push(layout);
                // The opening bracket of a list increases the indent of the
                // lines after it. The line break after it comes from the gap
                // before the next token.
                match layout {
                    GroupLayout::Lines => (indent + 1, this),
                    GroupLayout::Inline(_) => (indent, this),
                }
            }
            BracketSide::Closing => match open_groups.pop() {
                Some(GroupLayout::Inline(before)) => (indent, before),
                Some(GroupLayout::Lines) | None => (indent, this),
            },
            BracketSide::Neither => (indent, this),
        };
        Formatted {
            out,
            indent,
            previous,
            open_groups,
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

/// Which bracket of a group a token is.
#[derive(Copy, Clone)]
enum BracketSide {
    Opening,
    Closing,
    Neither,
}

fn bracket_side(role: IsographSemanticToken, lexeme: &str) -> BracketSide {
    match (role, lexeme) {
        (IsographSemanticToken::Brace, "{")
        | (IsographSemanticToken::Parenthesis, "(")
        | (IsographSemanticToken::Bracket, "[")
        | (IsographSemanticToken::AngleBracket, "<") => BracketSide::Opening,
        (IsographSemanticToken::Brace, "}")
        | (IsographSemanticToken::Parenthesis, ")")
        | (IsographSemanticToken::Bracket, "]")
        | (IsographSemanticToken::AngleBracket, ">") => BracketSide::Closing,
        _ => BracketSide::Neither,
    }
}

/// The layout of the group that an opening bracket of `role` starts after
/// `previous`. A parenthesis after a type or a variant wraps one type or
/// value.
fn group_layout(previous: Previous, role: IsographSemanticToken) -> GroupLayout {
    match (role, previous) {
        (IsographSemanticToken::AngleBracket, _)
        | (
            IsographSemanticToken::Parenthesis,
            Previous::Token(PreviousToken {
                role: IsographSemanticToken::Type(_) | IsographSemanticToken::EnumMember(_),
                ..
            }),
        ) => GroupLayout::Inline(previous),
        _ => GroupLayout::Lines,
    }
}

fn gap(
    previous: Previous,
    innermost: Option<GroupLayout>,
    role: IsographSemanticToken,
    lexeme: &str,
    side: BracketSide,
) -> Gap {
    match (previous, innermost, side) {
        (Previous::Nothing, _, _)
        | (_, Some(GroupLayout::Inline(_)), BracketSide::Closing)
        | (
            Previous::Token(PreviousToken {
                side: BracketSide::Opening,
                ..
            }),
            Some(GroupLayout::Inline(_)),
            _,
        ) => Gap::None,
        (Previous::Comma, Some(GroupLayout::Inline(_)), _) => Gap::Space,
        (Previous::Comma, Some(GroupLayout::Lines) | None, _)
        | (
            Previous::Token(PreviousToken {
                side: BracketSide::Opening,
                ..
            }),
            Some(GroupLayout::Lines) | None,
            _,
        ) => Gap::Line,
        // `<` follows the name that it gives type parameters or arguments.
        (Previous::Token(_), _, BracketSide::Opening)
            if role == IsographSemanticToken::AngleBracket =>
        {
            Gap::None
        }
        (
            Previous::Token(PreviousToken {
                role: prev,
                side: BracketSide::Closing | BracketSide::Neither,
            }),
            _,
            _,
        ) => {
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
    fn empty_record_breaks() {
        assert_eq!(
            formatted("field Query.x { user(T{}) }"),
            "\n  field Query.x {\n    user(\n      T {\n      },\n    ),\n  }\n"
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
    fn a_struct_payload_is_on_the_line_of_the_struct() {
        assert_eq!(
            formatted("struct Cursor( String )"),
            "\n  struct Cursor(String)\n"
        );
    }

    #[test]
    fn a_variant_payload_is_on_the_line_of_the_variant() {
        assert_eq!(
            formatted("enum Size { Compact, Between( Range ) }"),
            "\n  enum Size {\n    Compact,\n    Between(Range),\n  }\n"
        );
    }

    #[test]
    fn a_wrapped_value_is_on_the_line_of_its_type() {
        assert_eq!(
            formatted("field Query.x { user(Cursor( \"a\" )) }"),
            "\n  field Query.x {\n    user(\n      Cursor(\"a\"),\n    ),\n  }\n"
        );
    }

    #[test]
    fn a_variant_value_payload_is_on_the_line_of_the_variant() {
        assert_eq!(
            formatted("field Query.x { user(Option.Some( 5 )) }"),
            "\n  field Query.x {\n    user(\n      Option.Some(5),\n    ),\n  }\n"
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
    fn to_has_spaces() {
        assert_eq!(
            formatted("field Pet.x to Image { id }"),
            "\n  field Pet.x to Image {\n    id,\n  }\n"
        );
    }

    #[test]
    fn nested_record_and_args_break() {
        assert_eq!(
            formatted("field Query.x { user(T { b: true }, false) }"),
            "\n  field Query.x {\n    user(\n      T {\n        b: true,\n      },\n      false,\n    ),\n  }\n"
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
