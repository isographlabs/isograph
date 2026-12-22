use intern::Lookup;
use prelude::Postfix;

use crate::{
    EntityDeclaration, LineEnding, RecordedToken, SelectableDeclaration, TypeAnnotation,
    TypeParameterList, VariableDeclarationList, items_that_parsed,
};

/// The formatted prefix through the field name.
pub fn canonical_header(declaration: &SelectableDeclaration) -> String {
    let mut text = String::from("field");
    if let Some(Ok(parameters)) = &declaration.parent_type_parameters {
        push_type_parameters(&mut text, parameters.item.reference());
    }
    text.push(' ');
    push_type(&mut text, &declaration.parent_type.item);
    text.push('.');
    text.push_str(declaration.name.item.0.lookup());
    text
}

pub fn canonical_entity_name(declaration: &EntityDeclaration) -> String {
    let mut text = declaration.name.item.0.to_string();
    if let Some(Ok(parameters)) = &declaration.type_parameters {
        push_type_parameters(&mut text, parameters.item.reference());
    }
    text
}

fn push_type_parameters(text: &mut String, parameters: &TypeParameterList) {
    push_angle_list(
        text,
        items_that_parsed(parameters.0.iter()),
        |text, parameter| {
            text.push_str(parameter.item.0.lookup());
        },
    );
}

pub fn canonical_parameters(list: &VariableDeclarationList) -> Option<String> {
    if list.0.is_empty() {
        return None;
    }
    let mut text = String::from("(");
    list.0.iter().enumerate().for_each(|(index, parameter)| {
        if index != 0 {
            text.push_str(", ");
        }
        let Ok(slot) = parameter.item.as_ref() else {
            text.push('?');
            return;
        };
        let parameter = slot.item.item.reference();
        text.push_str(parameter.name.item.0.lookup());
        text.push_str(": ");
        push_type(&mut text, parameter.type_.item.reference());
    });
    text.push(')');
    text.wrap_some()
}

pub fn canonical_type(annotation: &TypeAnnotation) -> String {
    let mut text = String::new();
    push_type(&mut text, annotation);
    text
}

fn push_type(text: &mut String, annotation: &TypeAnnotation) {
    text.push_str(annotation.name.item.0.lookup());
    match annotation.arguments.as_ref() {
        None => {}
        Some(Err(())) => text.push_str("<?>"),
        Some(Ok(arguments)) => {
            push_angle_list(
                text,
                arguments.item.0.iter(),
                |text, argument| match argument.item.as_ref() {
                    Ok(slot) => push_type(text, slot.item.item.reference()),
                    Err(_) => text.push('?'),
                },
            );
        }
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

pub fn format_recorded(
    text: &str,
    tokens: &[RecordedToken],
    line_ending: LineEnding,
    initial_indent: &str,
) -> String {
    render(text, tokens, line_ending, initial_indent.wrap_some())
}

pub fn format_standalone_declaration(
    text: &str,
    tokens: &[RecordedToken],
    line_ending: LineEnding,
) -> String {
    render(text, tokens, line_ending, None)
}

fn render(
    text: &str,
    tokens: &[RecordedToken],
    line_ending: LineEnding,
    embedded_indent: Option<&str>,
) -> String {
    let instructions = tokens.iter().map(|token| {
        let lexeme = token
            .location
            .map_or("", |span| &text[span.as_usize_range()]);
        (token.layout, lexeme)
    });
    crate::layout::render(instructions, 80, line_ending, embedded_indent)
}

#[cfg(test)]
mod tests {
    use super::format_recorded;
    use crate::{LineEnding, parse_iso_literal};

    fn formatted(text: &str) -> String {
        let parsed = parse_iso_literal(text);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        format_recorded(text, parsed.tokens.as_slice(), LineEnding::Lf, "")
    }

    #[test]
    fn angle_groups_stay_inline() {
        assert_eq!(
            formatted("struct Page<T> { items: Array<T> }"),
            "\n  struct Page<T> {\n    items: Array<T>\n  }\n"
        );
    }

    #[test]
    fn one_selection_breaks_without_a_trailing_comma() {
        assert_eq!(
            formatted("field Query.x{id}"),
            "\n  field Query.x {\n    id\n  }\n"
        );
    }

    #[test]
    fn two_selections_are_separated_by_a_line_break() {
        assert_eq!(
            formatted("field Query.x { id, name }"),
            "\n  field Query.x {\n    id\n    name\n  }\n"
        );
        assert_eq!(
            formatted("field Query.x { id, name, }"),
            "\n  field Query.x {\n    id\n    name\n  }\n"
        );
    }

    #[test]
    fn empty_braces_break() {
        assert_eq!(formatted("field Query.x {}"), "\n  field Query.x {\n  }\n");
    }

    #[test]
    fn empty_parens_stay_inline() {
        assert_eq!(
            formatted("field Query.x { user() }"),
            "\n  field Query.x {\n    user()\n  }\n"
        );
    }

    #[test]
    fn empty_value_list_stays_inline() {
        assert_eq!(
            formatted("field Query.x { foo([]) }"),
            "\n  field Query.x {\n    foo([])\n  }\n"
        );
    }

    #[test]
    fn value_list_stays_inline() {
        assert_eq!(
            formatted("field Query.x { foo([1, 2]) }"),
            "\n  field Query.x {\n    foo([1, 2])\n  }\n"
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
            "\n  struct Range {\n    from: Number\n  }\n"
        );
    }

    #[test]
    fn variants_break() {
        assert_eq!(
            formatted("enum Size { Compact, Between(Range) }"),
            "\n  enum Size {\n    Compact\n    Between(Range)\n  }\n"
        );
    }

    #[test]
    fn to_has_spaces() {
        assert_eq!(
            formatted("field Pet.x to Image { id }"),
            "\n  field Pet.x to Image {\n    id\n  }\n"
        );
    }

    #[test]
    fn nested_list_and_args_stay_inline() {
        assert_eq!(
            formatted("field Query.x { user([true], false) }"),
            "\n  field Query.x {\n    user([true], false)\n  }\n"
        );
    }

    #[test]
    fn variable_list_stays_inline() {
        assert_eq!(
            formatted("field Query.user(id:ID,x:Int){id}"),
            "\n  field Query.user(id: ID, x: Int) {\n    id\n  }\n"
        );
    }

    #[test]
    fn description_is_on_its_own_line() {
        assert_eq!(
            formatted("field Pet.x\n\"desc\"\n{id}"),
            "\n  field Pet.x\n  \"desc\"\n  {\n    id\n  }\n"
        );
    }

    #[test]
    fn no_tokens_is_a_newline() {
        assert_eq!(format_recorded("", &[], LineEnding::Lf, ""), "\n");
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
