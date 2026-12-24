use intern::Lookup;
use prelude::Postfix;

use crate::layout::Layout;
use crate::{
    EntityDeclaration, LineEnding, ParsedIsoLiteral, RecordedToken, SelectableDeclaration,
    TypeAnnotation, TypeParameterList, VariableDeclarationList, items_that_parsed,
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
    parsed: &ParsedIsoLiteral,
    line_ending: LineEnding,
    initial_indent: &str,
    host_width: Option<usize>,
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
    crate::layout::render(
        instructions(text, tokens),
        80,
        line_ending,
        "",
        0.wrap_some(),
    )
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
    use super::format_recorded;
    use crate::{LineEnding, parse_iso_literal};
    use prelude::Postfix;

    fn formatted(text: &str) -> String {
        let parsed = parse_iso_literal(text);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        format_recorded(text, parsed.reference(), LineEnding::Lf, "", 0.wrap_some())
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
        let adjacent = "\n  field Query.x {\n    id\n    name\n  }\n";
        assert_eq!(formatted("field Query.x { id, name }"), adjacent);
        assert_eq!(formatted("field Query.x { id, name, }"), adjacent);
        assert_eq!(formatted("field Query.x { id\nname }"), adjacent);
        assert_eq!(formatted("field Query.x { id\n,\nname }"), adjacent);

        let separated = "\n  field Query.x {\n    id\n\n    name\n  }\n";
        assert_eq!(formatted("field Query.x { id\n\nname }"), separated);
        assert_eq!(formatted("field Query.x { id,\n  \n\nname }"), separated);
    }

    #[test]
    fn broken_lists_keep_one_blank_line_between_items() {
        for (text, expected) in [
            (
                "enum E {\n\n A \"a\"\n\n\n B(C)\n D\n\n}",
                "\n  enum E {\n    A\n    \"a\"\n\n    B(C)\n    D\n  }\n",
            ),
            (
                "struct S {\n\n a: A,\n\n\n b: B\n c: C\n\n}",
                "\n  struct S {\n    a: A\n\n    b: B\n    c: C\n  }\n",
            ),
            (
                "field Q.x { match y {\n\n A => {}\n\n\n B => {}\n _ => {}\n\n} }",
                "\n  field Q.x {\n    match y {\n      A => {}\n\n      B => {}\n      _ => {}\n    }\n  }\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
            assert_eq!(formatted(expected), expected);
        }
    }

    #[test]
    fn a_blank_line_follows_a_described_item_that_is_not_last() {
        for (text, expected) in [
            (
                "enum E { A \"a\", B, C \"c\" }",
                "\n  enum E {\n    A\n    \"a\"\n\n    B\n    C\n    \"c\"\n  }\n",
            ),
            (
                "struct Range { from: Number \"The first year.\", until: Number }",
                "\n  struct Range {\n    from: Number\n    \"The first year.\"\n\n    until: Number\n  }\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
            assert_eq!(formatted(expected), expected);
        }
    }

    #[test]
    fn a_list_keeps_a_blank_line_only_when_it_wraps() {
        assert_eq!(
            formatted("field Q.x(a: A,\n\n b: B)"),
            "\n  field Q.x(a: A, b: B)\n"
        );

        let name = "a".repeat(80);
        let wrapped = format!("\n  field Q.x(\n    {name}: A\n\n    b: B\n  )\n");
        assert_eq!(
            formatted(format!("field Q.x({name}: A,\n\n\n b: B)").as_str()),
            wrapped
        );
        assert_eq!(formatted(wrapped.as_str()), wrapped);
    }

    #[test]
    fn nested_matches_use_block_layout_and_spaces_around_arrows() {
        assert_eq!(
            formatted("field Root.page{owner:match user<T>(id){Some=>match{Ok=>{name}},_=>{}}}"),
            "
  field Root.page {
    owner: match user<T>(id) {
      Some => match {
        Ok => {
          name
        }
      }
      _ => {}
    }
  }
"
        );
    }

    #[test]
    fn a_selection_set_stays_apart_from_the_field_before_it() {
        assert_eq!(
            formatted("field Query.Page { user\n{ name }\ndetails:{ name } }"),
            "\n  field Query.Page {\n    user\n    {\n      name\n    }\n    details: {\n      name\n    }\n  }\n"
        );
    }

    #[test]
    fn empty_selection_sets_stay_inline() {
        assert_eq!(formatted("field Query.x {}"), "\n  field Query.x {}\n");
        assert_eq!(
            formatted("field Query.x { user { as None {\n } } }"),
            "\n  field Query.x {\n    user {\n      as None {}\n    }\n  }\n"
        );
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
    fn a_loadable_in_a_selection_set_has_the_layout_of_a_top_level_one() {
        assert_eq!(
            formatted("field Query.x { page:loadable ( n:Number )foo ( n ), loadable   bar }"),
            "\n  field Query.x {\n    page: loadable(n: Number) foo(n)\n    loadable bar\n  }\n"
        );
    }

    #[test]
    fn a_loadable_with_braces_stands_on_its_own_lines() {
        for (text, expected) in [
            (
                "loadable ( n:Number )foo ( n ) { bar, baz }",
                "\n  loadable(n: Number) foo(n) {\n    bar\n    baz\n  }\n",
            ),
            (
                "loadable{ bar, baz }",
                "\n  loadable {\n    bar\n    baz\n  }\n",
            ),
            ("loadable {}", "\n  loadable {}\n"),
            (
                "loadable < T >( n:T ) foo < T >( n ) { bar }",
                "\n  loadable<T>(n: T) foo<T>(n) {\n    bar\n  }\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
        }
    }

    #[test]
    fn a_short_loadable_stays_inline() {
        assert_eq!(
            formatted("loadable   map < String >"),
            "loadable map<String>"
        );
        assert_eq!(
            formatted("loadable ( n:Number )foo ( Option<Number> . Some ( n ) )"),
            "loadable(n: Number) foo(Option<Number>.Some(n))"
        );
    }

    #[test]
    fn a_function_has_spaces_around_its_arrow() {
        for (text, expected) in [
            ("fn ( )=>map < String >", "fn() => map<String>"),
            (
                "fn ( n:Number )=>foo ( Option<Number> . Some ( n ) )",
                "fn(n: Number) => foo(Option<Number>.Some(n))",
            ),
            (
                "fn ( n:Number )=>foo ( n ) { bar, baz }",
                "\n  fn(n: Number) => foo(n) {\n    bar\n    baz\n  }\n",
            ),
            ("fn()=>{ bar }", "\n  fn() => {\n    bar\n  }\n"),
            ("fn()=>{}", "\n  fn() => {}\n"),
            (
                "fn < T >( n:T )=>foo < T >( n ) { bar }",
                "\n  fn<T>(n: T) => foo<T>(n) {\n    bar\n  }\n",
            ),
            (
                "fn(size: Number \"The width.\") => Avatar(size)",
                "\n  fn(\n    size: Number\n    \"The width.\"\n  ) => Avatar(size)\n",
            ),
            (
                "field Query.x { page:fn ( n:Number )=>foo ( n ), fn()=>fn()=>bar }",
                "\n  field Query.x {\n    page: fn(n: Number) => foo(n)\n    fn() => fn() => bar\n  }\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
            assert_eq!(formatted(expected), expected);
        }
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
    fn a_described_parameter_breaks_its_list() {
        for (text, expected) in [
            (
                "field User.avatar(size: Number \"The width.\", shape: Shape) to Image { id }",
                "\n  field User.avatar(\n    size: Number\n    \"The width.\"\n\n    shape: Shape\n  ) to Image {\n    id\n  }\n",
            ),
            (
                "field User.avatar(size: Number) \"The picture.\"",
                "\n  field User.avatar(size: Number)\n  \"The picture.\"\n",
            ),
            (
                "loadable(size: Number \"The width.\") Avatar(size)",
                "\n  loadable(\n    size: Number\n    \"The width.\"\n  ) Avatar(size)\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
            assert_eq!(formatted(expected), expected);
        }
    }

    #[test]
    fn description_is_on_its_own_line() {
        assert_eq!(
            formatted("field Pet.x\n\"desc\"\n{id}"),
            "\n  field Pet.x\n  \"desc\"\n  {\n    id\n  }\n"
        );
    }

    #[test]
    fn the_description_of_an_entity_is_on_its_own_line() {
        for (text, expected) in [
            (
                "struct Range \"d\" { from: Number }",
                "\n  struct Range\n  \"d\"\n  {\n    from: Number\n  }\n",
            ),
            (
                "enum Size<T> \"d\" { Compact }",
                "\n  enum Size<T>\n  \"d\"\n  {\n    Compact\n  }\n",
            ),
            (
                "struct Cursor(String) \"d\"",
                "\n  struct Cursor(String)\n  \"d\"\n",
            ),
        ] {
            assert_eq!(formatted(text), expected);
            assert_eq!(formatted(expected), expected);
        }
    }

    #[test]
    fn braces_without_a_description_are_on_the_line_of_the_name() {
        assert_eq!(
            formatted("struct Range\n{ from: Number }"),
            "\n  struct Range {\n    from: Number\n  }\n"
        );
    }

    #[test]
    fn no_tokens_is_a_newline() {
        assert_eq!(
            format_recorded(
                "",
                parse_iso_literal("").reference(),
                LineEnding::Lf,
                "",
                0.wrap_some()
            ),
            "\n"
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
