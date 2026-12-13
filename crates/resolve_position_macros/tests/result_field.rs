use prelude::Postfix;
use resolve_position::{PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

#[derive(Debug)]
enum TestResolvedNode<'a> {
    List(ListPath<'a>),
    Child(ChildPath<'a>),
    Unparsed(UnparsedPath<'a>),
}

#[derive(Debug, ResolvePosition)]
#[resolve_position(parent_type = (), resolved_node = TestResolvedNode<'a>)]
struct List(#[resolve_field] Vec<WithSpan<Result<Child, Unparsed>>>);

type ListPath<'a> = PositionResolutionPath<&'a List, ()>;

#[derive(Debug, ResolvePosition)]
#[resolve_position(parent_type = ListPath<'a>, resolved_node = TestResolvedNode<'a>)]
struct Child;

type ChildPath<'a> = PositionResolutionPath<&'a Child, ListPath<'a>>;

#[derive(Debug, ResolvePosition)]
#[resolve_position(parent_type = UnparsedParent<'a>, resolved_node = TestResolvedNode<'a>)]
struct Unparsed;

type UnparsedPath<'a> = PositionResolutionPath<&'a Unparsed, UnparsedParent<'a>>;

#[derive(Debug)]
enum UnparsedParent<'a> {
    List(ListPath<'a>),
}

impl<'a> From<ListPath<'a>> for UnparsedParent<'a> {
    fn from(path: ListPath<'a>) -> Self {
        UnparsedParent::List(path)
    }
}

#[test]
fn a_position_inside_an_ok_element_resolves_to_the_child_with_the_list_path() {
    let list = List(Child.wrap_ok().with_span(Span::new(0, 4)).wrap_vec());

    match list.resolve((), Span::new(1, 2)) {
        TestResolvedNode::Child(path) => {
            assert!(std::ptr::eq(path.parent.inner, list.reference()));
        }
        node => panic!("expected the child, got {node:?}"),
    }
}

#[test]
fn a_position_inside_an_err_element_resolves_to_the_unparsed_node_through_from() {
    let list = List(Unparsed.wrap_err().with_span(Span::new(0, 4)).wrap_vec());

    match list.resolve((), Span::new(1, 2)) {
        TestResolvedNode::Unparsed(path) => match path.parent {
            UnparsedParent::List(list_path) => {
                assert!(std::ptr::eq(list_path.inner, list.reference()));
            }
        },
        node => panic!("expected the unparsed node, got {node:?}"),
    }
}

#[test]
fn a_position_outside_every_element_resolves_to_the_list() {
    let list = List(vec![
        Child.wrap_ok().with_span(Span::new(0, 4)),
        Unparsed.wrap_err().with_span(Span::new(5, 9)),
    ]);

    match list.resolve((), Span::new(20, 21)) {
        TestResolvedNode::List(path) => {
            assert!(std::ptr::eq(path.inner, list.reference()));
        }
        node => panic!("expected the list, got {node:?}"),
    }
}

#[test]
fn an_empty_list_resolves_to_the_list() {
    let list = List(vec![]);

    match list.resolve((), Span::new(1, 2)) {
        TestResolvedNode::List(path) => {
            assert!(std::ptr::eq(path.inner, list.reference()));
        }
        node => panic!("expected the list, got {node:?}"),
    }
}
