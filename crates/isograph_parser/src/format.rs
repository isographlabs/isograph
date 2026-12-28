use intern::Lookup;
use prelude::Postfix;
use span::Span;

use crate::layout::{Group, Layout};
use crate::{
    DeclarationKeyword, EntityDeclaration, LineEnding, ParsedIsoLiteral, RecordedToken,
    SelectableDeclaration, TypeAnnotation, TypeParameterList, VariableDeclarationList,
    items_that_parsed,
};

/// The formatted prefix through the field name.
pub fn canonical_header(declaration: &SelectableDeclaration) -> String {
    let mut text = String::from(DeclarationKeyword::Field.into_str());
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

pub fn canonical_type_parameters(parameters: &TypeParameterList) -> String {
    let mut text = String::new();
    push_type_parameters(&mut text, parameters);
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

/// Writes the directive called `directive` after the type of each parameter
/// that has it, and leaves out every other directive.
pub fn canonical_parameters(list: &VariableDeclarationList, directive: &str) -> Option<String> {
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
        let mut directives = parameter
            .directive_set
            .iter()
            .flat_map(|list| list.item.0.iter().flatten());
        if directives.any(|written| written.item.name.item.0.lookup() == directive) {
            text.push_str(" @");
            text.push_str(directive);
        }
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
    parsed: &ParsedIsoLiteral,
    line_ending: LineEnding,
    initial_indent: &str,
    host_width: usize,
) -> String {
    let group = Layout::Open(parsed.outer_group());
    let instructions = std::iter::once((group, ""))
        .chain(instructions(text, parsed.tokens.as_slice()))
        .chain(std::iter::once((Layout::Close, "")));
    crate::layout::render(instructions, 80, line_ending, initial_indent, host_width)
}

pub fn format_standalone_declaration(
    text: &str,
    tokens: &[RecordedToken],
    line_ending: LineEnding,
) -> String {
    crate::layout::render(instructions(text, tokens), 80, line_ending, "", 0)
}

/// The tokens in `span` without the comments, formatted on one line.
pub fn format_on_one_line(text: &str, tokens: &[RecordedToken], span: Span) -> String {
    let is_inside = |token: &RecordedToken| {
        token
            .location
            .is_some_and(|location| span.contains(location))
    };
    let first = tokens.iter().position(is_inside);
    let last = tokens.iter().rposition(is_inside);
    let tokens = first
        .zip(last)
        .map_or([].as_slice(), |(first, last)| &tokens[first..=last]);
    let instructions = std::iter::once((Layout::Open(Group::Inline), ""))
        .chain(instructions(text, tokens))
        .chain(std::iter::once((Layout::Close, "")))
        .filter(|(layout, _)| !matches!(layout, Layout::Comment(_)));
    crate::layout::render(instructions, usize::MAX, LineEnding::Lf, "", 0)
}

fn instructions<'a>(
    text: &'a str,
    tokens: &'a [RecordedToken],
) -> impl Iterator<Item = (Layout, &'a str)> + Clone {
    tokens.iter().map(|token| {
        let lexeme = token
            .location
            .map_or("", |span| &text[span.as_usize_range()]);
        (token.layout, lexeme)
    })
}

#[cfg(test)]
mod tests {
    use super::{format_on_one_line, format_recorded};
    use crate::{LineEnding, parse_iso_literal};
    use prelude::Postfix;
    use span::Span;

    fn formatted(text: &str) -> String {
        let parsed = parse_iso_literal(text);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        format_recorded(text, parsed.reference(), LineEnding::Lf, "", 0)
    }

    #[test]
    fn no_tokens_is_a_newline() {
        assert_eq!(
            format_recorded("", parse_iso_literal("").reference(), LineEnding::Lf, "", 0),
            "\n"
        );
    }

    #[test]
    fn a_part_of_a_literal_is_formatted_on_one_line() {
        let part = "fn(\n  // The user.\n  id: UserId\n  size: Option<Size>, // Pixels.\n)";
        let text = format!("// A comment.\n{part} => Page(id, size) {{ name }}");
        let start = text.find(part).expect("the text contains the part");
        assert_eq!(
            format_on_one_line(
                text.as_str(),
                parse_iso_literal(text.as_str()).tokens.as_slice(),
                Span::from_usize(start, start + part.len()),
            ),
            "fn(id: UserId, size: Option<Size>)"
        );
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
}
