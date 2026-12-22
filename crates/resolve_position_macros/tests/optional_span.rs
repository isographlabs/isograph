#![expect(dead_code)]

use prelude::Postfix;
use resolve_position::{PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithGenericLocation, WithOptionalSpan, WithSpanPostfix};

#[derive(Debug)]
enum TestResolvedNode<'a> {
    Container(ContainerPath<'a>),
    Child(ChildPath<'a>),
}

#[derive(Debug, ResolvePosition)]
#[resolve_position(parent_type = (), resolved_node = TestResolvedNode<'a>)]
struct Container(#[resolve_field] Vec<WithOptionalSpan<Child>>);

#[derive(Debug, ResolvePosition)]
#[resolve_position(parent_type = ContainerPath<'a>, resolved_node = TestResolvedNode<'a>)]
struct Child;

type ContainerPath<'a> = PositionResolutionPath<&'a Container, ()>;
type ChildPath<'a> = PositionResolutionPath<&'a Child, ContainerPath<'a>>;

#[test]
fn a_none_location_is_not_entered() {
    let container = Container(vec![
        WithGenericLocation::new(Child, None),
        Child
            .with_span(Span::new(0, 4))
            .map_location(|span| span.wrap_some()),
    ]);
    match container.resolve((), Span::new(1, 2)) {
        TestResolvedNode::Child(_) => {}
        node @ TestResolvedNode::Container(_) => panic!("expected the spanned child, got {node:?}"),
    }
}

#[test]
fn a_none_location_does_not_match_a_zero_width_position() {
    let container = Container(WithGenericLocation::new(Child, None).wrap_vec());
    match container.resolve((), Span::new(0, 0)) {
        TestResolvedNode::Container(_) => {}
        node @ TestResolvedNode::Child(_) => panic!("expected the container, got {node:?}"),
    }
}

#[test]
fn a_walk_visits_overlapping_siblings_and_skips_unlocated_children() {
    let left = Span::new(0, 3);
    let right = Span::new(2, 4);
    let container = Container(vec![
        WithGenericLocation::new(Child, left.wrap_some()),
        WithGenericLocation::new(Child, None),
        WithGenericLocation::new(Child, right.wrap_some()),
    ]);
    let mut spans = Vec::new();
    container.for_each_path(&|| (), Span::new(0, 4), &mut |node| {
        if let TestResolvedNode::Child(_) = node.item {
            spans.push(node.location);
        }
    });
    assert_eq!(spans, [left, right]);
}
