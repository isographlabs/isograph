use common_lang_types::{Location, Span, TextSource, WithLocation, WithLocationPostfix};
use intern::string_key::Intern;
use resolve_position::{PathLink, PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;

#[derive(Default, ResolvePosition)]
#[resolve_position(parent_type = Parent<'a>, resolved_node = Resolved<'a>)]
struct Node {
    #[resolve_field(recursive)]
    children: Vec<WithLocation<Node>>,
}

type NodePath<'a> = PositionResolutionPath<&'a Node, Parent<'a>>;

enum Parent<'a> {
    Root,
    Node(PathLink<'a, NodePath<'a>>),
}

enum Resolved<'a> {
    Node(NodePath<'a>),
}

#[test]
fn the_walk_keeps_equal_and_overlapping_spans_and_skips_generated_children() {
    let source = TextSource {
        relative_path_to_source_file: "page.ts".intern().into(),
        span: None,
    };
    let span = Span::new(0, 3);
    let right = Span::new(1, 3);
    let node = Node {
        children: vec![
            Node::default().with_location(Location::new(source, span)),
            Node::default().with_generated_location(),
            Node::default().with_location(Location::new(source, right)),
        ],
    };
    let mut spans = Vec::new();
    node.for_each_path(&|| Parent::Root, span, &mut |path| {
        let Resolved::Node(node) = path.item;
        match node.parent {
            Parent::Root => spans.push(("root", path.span)),
            Parent::Node(parent) => {
                assert!(matches!(parent.parent, Parent::Root));
                spans.push(("child", path.span));
            }
        }
    });
    assert_eq!(spans, [("root", span), ("child", span), ("child", right)]);
}
