use prelude::Postfix;
use resolve_position_macros::ResolvePosition;
use safe_peekable::{IntoSafePeekable, SafePeekable};
use scoped_stack::Stack;
use span::{Span, WithSpan, WithSpanPostfix};
use thiserror::Error;

use crate::{
    BracketKind, BracketToken, ChunkContentItemParent, ChunkedGroupPath, IsographLangTokenKind,
    IsographResolutionNode, NonBracketTokenKind, SplitToken,
};

/// The items of one level, which is the whole literal or the interior of a
/// group.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MatchedBrackets(pub Vec<WithSpan<BracketItem>>);

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BracketItem {
    Raw(NonBracketToken),
    Bracketed(Bracketed),
    UnclosedAngle(Span),
    UnmatchedClose,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Bracketed {
    pub opening: WithSpan<OpenBracket>,
    pub children: WithSpan<MatchedBrackets>,
    pub closing: Option<WithSpan<CloseBracket>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct NonBracketToken(pub NonBracketTokenKind);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition, derive_more::Display)]
#[resolve_position(parent_type = ChunkedGroupPath<'a>, resolved_node = IsographResolutionNode<'a>)]
#[display("{}", _0.opening())]
pub struct OpenBracket(pub BracketKind);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition, derive_more::Display)]
#[resolve_position(parent_type = ChunkedGroupPath<'a>, resolved_node = IsographResolutionNode<'a>)]
#[display("{}", _0.closing())]
pub struct CloseBracket(pub BracketKind);

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum BracketError {
    #[error("Unclosed {}", .0.item)]
    UnmatchedOpen(WithSpan<OpenBracket>),
    #[error("Unexpected {}", .0.item)]
    UnmatchedClose(WithSpan<CloseBracket>),
}

/// Drops the line breaks at the start of a group's interior. They are
/// insignificant whitespace, like the spaces that the tokenizer skips.
fn strip_captured_line_breaks(items: &mut Vec<WithSpan<BracketItem>>) {
    let captured = items
        .iter()
        .position(|item| {
            !matches!(
                item.item,
                BracketItem::Raw(NonBracketToken(NonBracketTokenKind::LineBreak))
            )
        })
        .unwrap_or(items.len());
    items.drain(..captured);
}

/// The root's span covers the whole literal, including leading and trailing
/// whitespace. The tokens do not record that whitespace, so the length is a
/// parameter.
pub(crate) fn match_brackets(
    tokens: impl Iterator<Item = WithSpan<IsographLangTokenKind>>,
    literal_length: u32,
) -> (WithSpan<MatchedBrackets>, Vec<BracketError>) {
    let mut tokens = tokens.safe_peekable();
    // The kinds of the groups that enclose the current level, innermost last. A
    // close bracket that does not match the innermost group is unmatched only
    // when no enclosing group has its kind. In `foo { bar ) }`, the `)` is
    // unmatched and the `}` closes the brace group.
    let mut enclosing_stack = Stack::new();
    let mut errors = Vec::new();
    let items = parse_bracket_items(
        &mut tokens,
        &mut enclosing_stack,
        &mut |e| errors.push(e),
        literal_length,
    );
    errors.sort_by_key(|error| match error {
        BracketError::UnmatchedOpen(open) => open.location.start,
        BracketError::UnmatchedClose(close) => close.location.start,
    });
    (
        MatchedBrackets(items).with_span(Span::new(0, literal_length)),
        errors,
    )
}

fn parse_bracket_items(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
    literal_length: u32,
) -> Vec<WithSpan<BracketItem>> {
    let mut items = Vec::new();
    while let Some(peek) = tokens.peek() {
        match SplitToken::from(peek.view().item) {
            SplitToken::NonBracket(kind) => {
                let token = peek.commit();
                items.push(BracketItem::Raw(NonBracketToken(kind)).with_span(token.location));
            }
            SplitToken::Bracket(BracketToken::Open(kind)) => {
                let token = peek.commit();
                let opening = OpenBracket(kind).with_span(token.location);
                let group = parse_bracketed(tokens, enclosing_stack, emit, opening, literal_length);
                if kind == BracketKind::Angle && group.item.closing.is_none() {
                    items.push(
                        BracketItem::UnclosedAngle(opening.location).with_span(group.location),
                    );
                } else {
                    items.push(group.map(BracketItem::Bracketed));
                }
            }
            SplitToken::Bracket(BracketToken::Close(kind)) => {
                if enclosing_stack.all().contains(kind.reference()) {
                    break;
                }
                let token = peek.commit();
                emit(BracketError::UnmatchedClose(
                    CloseBracket(kind).with_span(token.location),
                ));
                items.push(BracketItem::UnmatchedClose.with_span(token.location));
            }
        }
    }
    items
}

fn parse_bracketed(
    tokens: &mut SafePeekable<impl Iterator<Item = WithSpan<IsographLangTokenKind>>>,
    enclosing_stack: &mut Stack<BracketKind>,
    emit: &mut impl FnMut(BracketError),
    opening: WithSpan<OpenBracket>,
    literal_length: u32,
) -> WithSpan<Bracketed> {
    let mut children = enclosing_stack.with_pushed(opening.item.0, |enclosing_stack| {
        parse_bracket_items(tokens, enclosing_stack, emit, literal_length)
    });
    let (interior_end, closing) = match tokens.peek() {
        Some(peek)
            if SplitToken::from(peek.view().item)
                == SplitToken::Bracket(BracketToken::Close(opening.item.0)) =>
        {
            let token = peek.commit();
            let closing = CloseBracket(opening.item.0).with_span(token.location);
            (token.location.start, closing.wrap_some())
        }
        Some(peek) => (peek.view().location.start, None),
        None => (literal_length, None),
    };
    if closing.is_none() {
        emit(BracketError::UnmatchedOpen(opening));
    }
    strip_captured_line_breaks(&mut children);
    let interior = Span::new(opening.location.end, interior_end);
    let end = closing.map_or(interior_end, |close| close.location.end);
    Bracketed {
        opening,
        children: MatchedBrackets(children).with_span(interior),
        closing,
    }
    .with_span(Span::new(opening.location.start, end))
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::*;
    use crate::{ParseError, parse_iso_literal, parsed_items::span_of, tokenize};
    use BracketKind::{Brace, Parenthesis};

    fn tree(literal: &str) -> (WithSpan<MatchedBrackets>, Vec<BracketError>) {
        match_brackets(tokenize(literal), literal.len() as u32)
    }

    fn well_formed(literal: &str) -> WithSpan<MatchedBrackets> {
        let (tree, errors) = tree(literal);
        assert_eq!(errors, vec![]);
        tree
    }

    fn raw(items: &[WithSpan<BracketItem>], index: usize) -> NonBracketToken {
        match items[index].item.reference() {
            BracketItem::Raw(token) => *token,
            item => panic!("expected a raw token at {index}, got {item:?}"),
        }
    }

    fn raw_kinds(items: &[WithSpan<BracketItem>]) -> Vec<NonBracketTokenKind> {
        (0..items.len()).map(|index| raw(items, index).0).collect()
    }

    fn group(items: &[WithSpan<BracketItem>], index: usize) -> &Bracketed {
        match items[index].item.reference() {
            BracketItem::Bracketed(group) => group,
            item => panic!("expected a group at {index}, got {item:?}"),
        }
    }

    #[test]
    fn unmatched_open_displays_the_opening_character() {
        for (kind, expected) in [
            (Parenthesis, "Unclosed '('"),
            (Brace, "Unclosed '{'"),
            (BracketKind::Bracket, "Unclosed '['"),
            (BracketKind::Angle, "Unclosed '<'"),
        ] {
            let err = BracketError::UnmatchedOpen(OpenBracket(kind).with_span(Span::new(0, 1)));
            assert_eq!(err.to_string(), expected);
        }
    }

    #[test]
    fn unmatched_close_displays_the_closing_character() {
        for (kind, expected) in [
            (Parenthesis, "Unexpected ')'"),
            (Brace, "Unexpected '}'"),
            (BracketKind::Bracket, "Unexpected ']'"),
            (BracketKind::Angle, "Unexpected '>'"),
        ] {
            let err = BracketError::UnmatchedClose(CloseBracket(kind).with_span(Span::new(0, 1)));
            assert_eq!(err.to_string(), expected);
        }
    }

    #[test]
    fn adjacent_closing_angle_brackets_close_two_groups() {
        let tree = well_formed("Option<Option<Number>>");
        let outer = group(tree.item.0.as_slice(), 1);
        assert_eq!(outer.opening.item, OpenBracket(BracketKind::Angle));
        let inner = group(outer.children.item.0.as_slice(), 1);
        assert_eq!(
            inner.closing.map(|close| close.item),
            CloseBracket(BracketKind::Angle).wrap_some()
        );
        assert_eq!(
            raw_kinds(inner.children.item.0.as_slice()),
            NonBracketTokenKind::Identifier.wrap_vec()
        );
    }

    fn bracket_diagnostics(text: &str) -> Vec<BracketError> {
        parse_iso_literal(text)
            .errors
            .into_iter()
            .filter_map(|error| match error.item.reference() {
                ParseError::Bracket(bracket) => {
                    let own = match bracket {
                        BracketError::UnmatchedOpen(open) => open.location,
                        BracketError::UnmatchedClose(close) => close.location,
                    };
                    assert_eq!(own, error.location, "for literal {text:?}");
                    bracket.clone().wrap_some()
                }
                ParseError::Ast(_) | ParseError::Comma(_) => None,
            })
            .collect()
    }

    fn at(offset: u32) -> Span {
        Span::new(offset, offset + 1)
    }

    fn kind(bracket: char) -> BracketKind {
        match bracket {
            '(' | ')' => Parenthesis,
            '{' | '}' => Brace,
            '[' | ']' => BracketKind::Bracket,
            '<' | '>' => BracketKind::Angle,
            _ => panic!("the test passes a bracket character, got {bracket:?}"),
        }
    }

    fn unexpected(close: char, location: Span) -> BracketError {
        BracketError::UnmatchedClose(CloseBracket(kind(close)).with_span(location))
    }

    fn unclosed(open: char, location: Span) -> BracketError {
        BracketError::UnmatchedOpen(OpenBracket(kind(open)).with_span(location))
    }

    const CLOSERS: [char; 4] = [')', '}', ']', '>'];

    #[test]
    fn a_stray_closer_inside_a_selection_set_names_the_closer() {
        for close in [')', ']', '>'] {
            let text = format!("field Pet.x {{ id {close} }}");
            assert_eq!(
                bracket_diagnostics(&text),
                unexpected(close, at(17)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn a_stray_closer_at_the_top_level_names_the_closer() {
        for close in CLOSERS {
            let text = format!("field Pet.x {{ id }} {close}");
            assert_eq!(
                bracket_diagnostics(&text),
                unexpected(close, at(19)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn a_stray_closer_inside_a_group_of_another_kind_names_the_closer() {
        for (text, close) in [
            ("{ ) }", ')'),
            ("{ ] }", ']'),
            ("( ] )", ']'),
            ("( } )", '}'),
            ("[ } ]", '}'),
            ("[ ) ]", ')'),
            ("< ) >", ')'),
            ("( > )", '>'),
        ] {
            assert_eq!(
                bracket_diagnostics(text),
                unexpected(close, at(2)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn a_closer_after_its_own_kind_already_closed_names_the_closer() {
        for (text, close) in [
            ("( ) )", ')'),
            ("{ } }", '}'),
            ("[ ] ]", ']'),
            ("< > >", '>'),
        ] {
            assert_eq!(
                bracket_diagnostics(text),
                unexpected(close, at(4)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn several_stray_closers_each_name_their_own_closer_in_order() {
        assert_eq!(
            bracket_diagnostics("field Pet.x { id } ) ] }"),
            vec![
                unexpected(')', at(19)),
                unexpected(']', at(21)),
                unexpected('}', at(23)),
            ]
        );
        assert_eq!(
            bracket_diagnostics("{ ] ) }"),
            vec![unexpected(']', at(2)), unexpected(')', at(4))]
        );
    }

    #[test]
    fn a_stray_closer_at_the_very_start_names_the_closer() {
        for close in CLOSERS {
            let text = format!("{close}field Pet.x {{ id }}");
            assert_eq!(
                bracket_diagnostics(&text),
                unexpected(close, at(0)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn a_stray_closer_at_the_very_end_names_the_closer() {
        for close in CLOSERS {
            let text = format!("field Pet.x {{ id }}{close}");
            assert_eq!(
                bracket_diagnostics(&text),
                unexpected(close, at(18)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn a_stray_closer_inside_nested_groups_names_the_closer() {
        assert_eq!(
            bracket_diagnostics("{ a( b ] ) }"),
            unexpected(']', at(7)).wrap_vec()
        );
        assert_eq!(
            bracket_diagnostics("[ { ( ) } } ]"),
            unexpected('}', at(10)).wrap_vec()
        );
    }

    #[test]
    fn an_opener_unclosed_at_the_end_names_the_opener() {
        for open in ['(', '{', '[', '<'] {
            let text = open.to_string();
            assert_eq!(
                bracket_diagnostics(&text),
                unclosed(open, at(0)).wrap_vec(),
                "for literal {text:?}"
            );
            let text = format!("field Pet.x {open} id");
            assert_eq!(
                bracket_diagnostics(&text),
                unclosed(open, at(12)).wrap_vec(),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn an_unclosed_opener_with_a_stray_closer_of_another_kind_inside_names_both() {
        for (text, open, close) in [
            ("( }", '(', '}'),
            ("( ]", '(', ']'),
            ("{ )", '{', ')'),
            ("{ ]", '{', ']'),
            ("[ )", '[', ')'),
            ("[ }", '[', '}'),
            ("< )", '<', ')'),
            ("( >", '(', '>'),
        ] {
            assert_eq!(
                bracket_diagnostics(text),
                vec![unclosed(open, at(0)), unexpected(close, at(2))],
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn an_unclosed_opener_and_a_stray_closer_in_one_literal_name_their_own_characters() {
        assert_eq!(
            bracket_diagnostics("foo { ( } )"),
            vec![unclosed('(', at(6)), unexpected(')', at(10))]
        );
        assert_eq!(
            bracket_diagnostics("field Pet.x { a[ } ]"),
            vec![unclosed('[', at(15)), unexpected(']', at(19))]
        );
    }

    #[test]
    fn text_outside_any_bracket_is_raw_items() {
        let tree = well_formed("field Query.Foo");
        assert_eq!(tree.item.0.len(), 4);
        for index in 0..4 {
            raw(tree.item.0.reference(), index);
        }
    }

    #[test]
    fn balanced_input_nests_as_typed() {
        let text = "field Query.Foo { bar(arg: [1, 2]) { id } }";
        let tree = well_formed(text);
        let brace = group(tree.item.0.reference(), 4);
        assert_eq!(brace.opening.item.0, Brace);
        let brace_anchor = span_of(text, "{ bar");
        assert_eq!(
            brace.opening.location,
            Span::new(brace_anchor.start, brace_anchor.start + 1)
        );
        let parenthesis = group(brace.children.item.0.reference(), 1);
        assert_eq!(parenthesis.opening.item.0, Parenthesis);
        let square = group(parenthesis.children.item.0.reference(), 2);
        assert_eq!(square.opening.item.0, BracketKind::Bracket);
    }

    #[test]
    fn a_stray_close_is_a_boundary_inside_the_brace() {
        let text = "{ foo, bar) }";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 1);
        let brace = group(tree.item.0.reference(), 0);
        assert_eq!(brace.opening.item.0, Brace);
        assert_eq!(brace.opening.location, span_of(text, "{"));
        assert_eq!(
            brace.closing,
            CloseBracket(Brace)
                .with_span(span_of(text, "}"))
                .wrap_some()
        );
        assert_eq!(brace.children.item.0.len(), 4);
        assert_eq!(brace.children.item.0[3].item, BracketItem::UnmatchedClose);
        assert_eq!(
            raw(brace.children.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(brace.children.item.0[0].location, span_of(text, "foo"));
        assert_eq!(
            raw(brace.children.item.0.reference(), 1),
            NonBracketToken(NonBracketTokenKind::Comma)
        );
        assert_eq!(brace.children.item.0[1].location, span_of(text, ","));
        assert_eq!(
            raw(brace.children.item.0.reference(), 2),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(brace.children.item.0[2].location, span_of(text, "bar"));
        match errors.as_slice() {
            [BracketError::UnmatchedClose(close)] => {
                assert_eq!(close.item.0, Parenthesis);
                assert_eq!(close.location, span_of(text, ")"));
            }
            errors => panic!("expected exactly the unmatched close, got {errors:?}"),
        }
    }

    #[test]
    fn an_unclosed_group_ends_before_the_enclosing_brace() {
        let text = "foo { ( }";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 2);
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
        let brace = group(tree.item.0.reference(), 1);
        assert_eq!(brace.opening.item.0, Brace);
        assert_eq!(brace.opening.location, span_of(text, "{"));
        assert_eq!(
            brace.closing,
            CloseBracket(Brace)
                .with_span(span_of(text, "}"))
                .wrap_some()
        );
        assert_eq!(brace.children.item.0.len(), 1);
        let paren = group(brace.children.item.0.reference(), 0);
        assert_eq!(paren.closing, None);
        assert_eq!(
            paren.children.location,
            Span::new(span_of(text, "(").end, span_of(text, "}").start)
        );
        match errors.as_slice() {
            [BracketError::UnmatchedOpen(open)] => {
                assert_eq!(open.item.0, Parenthesis);
                assert_eq!(open.location, span_of(text, "("));
            }
            errors => panic!("expected exactly the unmatched open, got {errors:?}"),
        }
    }

    #[test]
    fn crossing_junk_leaks_past_the_early_close() {
        let text = "foo { (} )";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 3);
        assert_eq!(tree.item.0[2].item, BracketItem::UnmatchedClose);
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
        let brace = group(tree.item.0.reference(), 1);
        assert_eq!(brace.opening.item.0, Brace);
        assert_eq!(brace.opening.location, span_of(text, "{"));
        assert_eq!(
            brace.closing,
            CloseBracket(Brace)
                .with_span(span_of(text, "}"))
                .wrap_some()
        );
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(group(brace.children.item.0.reference(), 0).closing, None);
        match errors.as_slice() {
            [
                BracketError::UnmatchedOpen(open),
                BracketError::UnmatchedClose(close),
            ] => {
                assert_eq!(open.item.0, Parenthesis);
                assert_eq!(open.location, span_of(text, "("));
                assert_eq!(close.item.0, Parenthesis);
                assert_eq!(close.location, span_of(text, ")"));
            }
            errors => panic!("expected unmatched open then unmatched close, got {errors:?}"),
        }
    }

    #[test]
    fn an_extra_close_after_the_balanced_brace_stays_at_the_top() {
        let text = "foo { ( } }";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 3);
        assert_eq!(tree.item.0[2].item, BracketItem::UnmatchedClose);
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
        let brace = group(tree.item.0.reference(), 1);
        assert_eq!(brace.opening.item.0, Brace);
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(group(brace.children.item.0.reference(), 0).closing, None);
        match errors.as_slice() {
            [
                BracketError::UnmatchedOpen(open),
                BracketError::UnmatchedClose(close),
            ] => {
                assert_eq!(open.item.0, Parenthesis);
                assert_eq!(open.location, span_of(text, "("));
                assert_eq!(close.item.0, Brace);
                let tail = span_of(text, "} }");
                assert_eq!(close.location, Span::new(tail.end - 1, tail.end));
            }
            errors => panic!("expected unmatched open then unmatched close, got {errors:?}"),
        }
    }

    #[test]
    fn an_unclosed_open_inside_a_matched_brace_is_the_only_error() {
        let text = "foo { bar(a: }";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 2);
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
        let brace = group(tree.item.0.reference(), 1);
        assert_eq!(brace.opening.item.0, Brace);
        assert_eq!(brace.opening.location, span_of(text, "{"));
        assert_eq!(
            brace.closing,
            CloseBracket(Brace)
                .with_span(span_of(text, "}"))
                .wrap_some()
        );
        assert_eq!(brace.children.item.0.len(), 2);
        let paren = group(brace.children.item.0.reference(), 1);
        assert_eq!(paren.closing, None);
        assert_eq!(
            raw_kinds(paren.children.item.0.reference()),
            vec![NonBracketTokenKind::Identifier, NonBracketTokenKind::Colon]
        );
        assert_eq!(
            raw(brace.children.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(brace.children.item.0[0].location, span_of(text, "bar"));
        match errors.as_slice() {
            [BracketError::UnmatchedOpen(open)] => {
                assert_eq!(open.item.0, Parenthesis);
                assert_eq!(open.location, span_of(text, "("));
            }
            errors => panic!("expected exactly the unmatched open, got {errors:?}"),
        }
    }

    #[test]
    fn the_close_pairs_with_the_nearest_open() {
        let text = "a { b { c }";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 2);
        let outer = group(tree.item.0.reference(), 1);
        assert_eq!(outer.closing, None);
        let inner = group(outer.children.item.0.reference(), 1);
        assert_eq!(
            inner.closing,
            CloseBracket(Brace)
                .with_span(span_of(text, "}"))
                .wrap_some()
        );
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "a"));
        match errors.as_slice() {
            [BracketError::UnmatchedOpen(open)] => {
                assert_eq!(open.item.0, Brace);
                let open_anchor = span_of(text, "{ b");
                assert_eq!(
                    open.location,
                    Span::new(open_anchor.start, open_anchor.start + 1)
                );
            }
            errors => panic!("expected exactly the unmatched open, got {errors:?}"),
        }
    }

    #[test]
    fn brackets_inside_strings_are_not_structural() {
        let tree = well_formed("{ name: \"a}\" }");
        let brace = group(tree.item.0.reference(), 0);
        assert_eq!(
            raw_kinds(brace.children.item.0.reference()),
            vec![
                NonBracketTokenKind::Identifier,
                NonBracketTokenKind::Colon,
                NonBracketTokenKind::StringLiteral,
            ]
        );
    }

    #[test]
    fn a_wrong_kind_close_inside_a_matched_pair_is_a_boundary() {
        let text = "( } )";
        let (tree, errors) = tree(text);
        assert_eq!(tree.item.0.len(), 1);
        let parenthesis = group(tree.item.0.reference(), 0);
        assert_eq!(parenthesis.opening.item.0, Parenthesis);
        assert_eq!(parenthesis.opening.location, span_of(text, "("));
        assert_eq!(
            parenthesis.closing,
            CloseBracket(Parenthesis)
                .with_span(span_of(text, ")"))
                .wrap_some()
        );
        assert_eq!(parenthesis.children.item.0.len(), 1);
        assert_eq!(
            parenthesis.children.item.0[0].item,
            BracketItem::UnmatchedClose
        );
        match errors.as_slice() {
            [BracketError::UnmatchedClose(close)] => {
                assert_eq!(close.item.0, Brace);
                assert_eq!(close.location, span_of(text, "}"));
            }
            errors => panic!("expected exactly the unmatched close, got {errors:?}"),
        }
    }

    #[test]
    fn spans_cover_the_literal_and_each_interior() {
        let text = "  { a }  ";
        let tree = well_formed(text);
        assert_eq!(tree.location, Span::from_usize(0, text.len()));
        let brace = group(tree.item.0.reference(), 0);
        assert_eq!(
            brace.children.location,
            Span::new(span_of(text, "{").end, span_of(text, "}").start)
        );
    }

    #[test]
    fn a_closed_groups_opening_captures_the_line_breaks_after_it() {
        let text = "foo {\n\n bar\n}";
        let tree = well_formed(text);
        let brace = group(tree.item.0.reference(), 1);
        assert_eq!(brace.children.item.0.len(), 2);
        assert_eq!(
            raw(brace.children.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(
            raw(brace.children.item.0.reference(), 1),
            NonBracketToken(NonBracketTokenKind::LineBreak)
        );
    }

    #[test]
    fn the_literal_start_keeps_its_line_breaks() {
        let text = "\n\nfoo";
        let tree = well_formed(text);
        assert_eq!(tree.item.0.len(), 3);
        assert_eq!(
            raw(tree.item.0.reference(), 0),
            NonBracketToken(NonBracketTokenKind::LineBreak)
        );
        assert_eq!(
            raw(tree.item.0.reference(), 1),
            NonBracketToken(NonBracketTokenKind::LineBreak)
        );
        assert_eq!(
            raw(tree.item.0.reference(), 2),
            NonBracketToken(NonBracketTokenKind::Identifier)
        );
        assert_eq!(tree.location, Span::from_usize(0, text.len()));
    }
}
