use intern::Lookup;
use span::WithOptionalSpan;

use crate::{IsographSemanticToken, SelectableDeclaration, TypeAnnotation, items_that_parsed};

/// The formatted prefix through the field name.
pub fn canonical_header(declaration: &SelectableDeclaration) -> String {
    let mut text = String::from("field");
    if let Some(Ok(parameters)) = &declaration.parent_type_parameters {
        push_angle_list(
            &mut text,
            items_that_parsed(parameters.item.0.iter()),
            |text, parameter| {
                text.push_str(parameter.item.0.lookup());
            },
        );
    }
    text.push(' ');
    push_type(&mut text, &declaration.parent_type.item);
    text.push('.');
    text.push_str(declaration.name.item.0.lookup());
    text
}

fn push_type(text: &mut String, annotation: &TypeAnnotation) {
    text.push_str(annotation.name.item.0.lookup());
    if let Some(Ok(arguments)) = &annotation.arguments {
        push_angle_list(
            text,
            items_that_parsed(arguments.item.0.iter()),
            |text, argument| {
                push_type(text, &argument.item);
            },
        );
    }
}

fn push_angle_list<T>(
    text: &mut String,
    items: impl Iterator<Item = T>,
    push: impl Fn(&mut String, T),
) {
    text.push('<');
    items.enumerate().for_each(|(index, item)| {
        if index != 0 {
            text.push_str(", ");
        }
        push(text, item);
    });
    text.push('>');
}

pub fn format_recorded(text: &str, tokens: &[WithOptionalSpan<IsographSemanticToken>]) -> String {
    let formatted = tokens.iter().fold(
        Formatted {
            out: String::new(),
            indent: 0,
            open_groups: Vec::new(),
            previous: Previous::Nothing,
        },
        |formatted, token| formatted.with_token(text, token),
    );
    wrap_iso_literal(&formatted.out)
}

struct Formatted {
    out: String,
    indent: usize,
    open_groups: Vec<GroupLayout>,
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

#[derive(Copy, Clone)]
enum GroupLayout {
    Lines,
    Inline(Previous),
}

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

impl Formatted {
    fn with_token(mut self, text: &str, token: &WithOptionalSpan<IsographSemanticToken>) -> Self {
        let role = token.item;
        let group = self.open_groups.last().copied();
        if role == IsographSemanticToken::Comma {
            if matches!(group, Some(GroupLayout::Lines)) {
                self.out.push(',');
            }
            self.previous = Previous::Comma;
            return self;
        }
        let span = token
            .location
            .expect("only Comma is recorded with location None");
        let lexeme = &text[span.as_usize_range()];
        let list = list_indent(role, lexeme);
        if let ListIndent::Close = list {
            match self.open_groups.pop() {
                Some(GroupLayout::Inline(previous)) => {
                    self.out.push_str(lexeme);
                    self.previous = previous;
                    return self;
                }
                Some(GroupLayout::Lines) => self.indent -= 1,
                None => {}
            }
        }
        apply_gap(
            &mut self.out,
            gap(self.previous, role, lexeme, group),
            self.indent,
        );
        self.out.push_str(lexeme);
        if let ListIndent::Open = list {
            let layout = group_layout(self.previous, role);
            if let GroupLayout::Lines = layout {
                self.indent += 1;
            }
            self.open_groups.push(layout);
        }
        self.previous = Previous::Token(PreviousToken { role, list });
        self
    }
}

fn wrap_iso_literal(body: &str) -> String {
    std::iter::once("\n")
        .chain(body.lines().flat_map(|line| ["  ", line, "\n"]))
        .collect()
}

#[derive(Copy, Clone)]
enum Gap {
    None,
    CommaSpace,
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

fn gap(
    previous: Previous,
    role: IsographSemanticToken,
    lexeme: &str,
    group: Option<GroupLayout>,
) -> Gap {
    if role == IsographSemanticToken::AngleBracket {
        return Gap::None;
    }
    match previous {
        Previous::Nothing => Gap::None,
        Previous::Comma if matches!(group, Some(GroupLayout::Inline(_))) => Gap::CommaSpace,
        Previous::Comma => Gap::Line,
        Previous::Token(PreviousToken {
            list: ListIndent::Open,
            ..
        }) => match group {
            Some(GroupLayout::Inline(_)) => Gap::None,
            Some(GroupLayout::Lines) | None => Gap::Line,
        },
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
        Gap::CommaSpace => out.push_str(", "),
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
    fn angle_groups_stay_inline() {
        assert_eq!(
            formatted("struct Page<T> { items: Array<T> }"),
            "\n  struct Page<T> {\n    items: Array<T>,\n  }\n"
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
            formatted("entrypoint Option < Number > . map < String >"),
            "\n  entrypoint Option<Number>.map<String>\n"
        );
    }

    #[test]
    fn entity_is_on_its_own_indented_line() {
        assert_eq!(formatted("entity Pet"), "\n  entity Pet\n");
        assert_eq!(formatted("\n\n   entity    Pet\n"), "\n  entity Pet\n");
    }

    #[test]
    fn a_wrapper_payload_stays_inline() {
        assert_eq!(
            formatted("struct Cursor(String)"),
            "\n  struct Cursor(String)\n"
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
            "\n  enum Size {\n    Compact,\n    Between(Range),\n  }\n"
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
    fn nested_list_and_args_break() {
        assert_eq!(
            formatted("field Query.x { user([true], false) }"),
            "\n  field Query.x {\n    user(\n      [\n        true,\n      ],\n      false,\n    ),\n  }\n"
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
    fn a_field_keeps_its_parent_and_field_parameters_in_separate_groups() {
        assert_eq!(
            formatted("field <T> Result < Option<T>,String > . map < U > to U"),
            "\n  field<T> Result<Option<T>, String>.map<U> to U\n"
        );
    }
}
