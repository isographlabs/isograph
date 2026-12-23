use prelude::Postfix;
use span::{Span, WithGenericLocation, WithSpan};

/// A node and the path to the node that contains it. The parent of a root node
/// is `()`.
#[derive(Debug)]
pub struct PositionResolutionPath<Inner, Parent> {
    pub inner: Inner,
    pub parent: Parent,
}

/// A recursive parent owned by a cursor result or borrowed during a walk.
#[derive(Debug)]
pub enum PathLink<'a, T> {
    Owned(Box<T>),
    Borrowed(&'a T),
}

impl<T> From<T> for PathLink<'_, T> {
    fn from(path: T) -> Self {
        Self::Owned(path.boxed())
    }
}

impl<T> std::ops::Deref for PathLink<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self {
            Self::Owned(path) => path,
            Self::Borrowed(path) => path,
        }
    }
}

pub trait ResolvePosition: Sized {
    type Parent<'a>
    where
        Self: 'a;
    type ResolvedNode<'a>
    where
        Self: 'a;

    /// Called when we are sure that the node contains the cursor. i.e. the
    /// parent must check self.field.location.contains(position) before calling
    /// .resolve().
    fn resolve<'a>(&'a self, parent: Self::Parent<'a>, position: Span) -> Self::ResolvedNode<'a>;

    /// Visits each spanned node in depth-first preorder, starting with this
    /// node. A path can borrow ancestors for the duration of one call.
    /// The parent factory builds only the inline part of a path, up to the
    /// nearest borrowed ancestor.
    fn for_each_path<'a>(
        &'a self,
        parent: &dyn Fn() -> Self::Parent<'a>,
        span: Span,
        visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
    ) where
        Self: 'static;

    fn path<'a, TParent: From<Self::Parent<'a>>>(
        &'a self,
        parent: Self::Parent<'a>,
    ) -> PositionResolutionPath<&'a Self, TParent> {
        PositionResolutionPath {
            inner: self,
            parent: parent.to(),
        }
    }
}

/// A located wrapper resolves as its item. The parent already checked the span
/// before delegating, per this trait's convention, so the wrapper adds nothing
/// but the field access.
impl<T: ResolvePosition, TLocation> ResolvePosition for WithGenericLocation<T, TLocation> {
    type Parent<'a>
        = T::Parent<'a>
    where
        Self: 'a;
    type ResolvedNode<'a>
        = T::ResolvedNode<'a>
    where
        Self: 'a;

    fn resolve<'a>(&'a self, parent: Self::Parent<'a>, position: Span) -> Self::ResolvedNode<'a> {
        self.item.resolve(parent, position)
    }

    fn for_each_path<'a>(
        &'a self,
        parent: &dyn Fn() -> Self::Parent<'a>,
        span: Span,
        visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
    ) where
        Self: 'static,
    {
        self.item.for_each_path(parent, span, visit);
    }
}

impl<T: ResolvePosition> ResolvePosition for Box<T> {
    type Parent<'a>
        = T::Parent<'a>
    where
        Self: 'a;
    type ResolvedNode<'a>
        = T::ResolvedNode<'a>
    where
        Self: 'a;

    fn resolve<'a>(&'a self, parent: Self::Parent<'a>, position: Span) -> Self::ResolvedNode<'a> {
        (**self).resolve(parent, position)
    }

    fn for_each_path<'a>(
        &'a self,
        parent: &dyn Fn() -> Self::Parent<'a>,
        span: Span,
        visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
    ) where
        Self: 'static,
    {
        (**self).for_each_path(parent, span, visit);
    }
}

/// A `Result` resolves as the side it holds. `Ok` receives the parent
/// unchanged. `Err` receives the parent converted with `From`.
impl<T, E> ResolvePosition for Result<T, E>
where
    T: ResolvePosition + 'static,
    E: ResolvePosition + 'static,
    for<'a> E: ResolvePosition<ResolvedNode<'a> = T::ResolvedNode<'a>>,
    for<'a> E::Parent<'a>: From<T::Parent<'a>>,
{
    type Parent<'a>
        = T::Parent<'a>
    where
        Self: 'a;
    type ResolvedNode<'a>
        = T::ResolvedNode<'a>
    where
        Self: 'a;

    fn resolve<'a>(&'a self, parent: Self::Parent<'a>, position: Span) -> Self::ResolvedNode<'a> {
        match self {
            Ok(item) => item.resolve(parent, position),
            Err(error) => error.resolve(parent.to(), position),
        }
    }

    fn for_each_path<'a>(
        &'a self,
        parent: &dyn Fn() -> Self::Parent<'a>,
        span: Span,
        visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
    ) where
        Self: 'static,
    {
        match self {
            Ok(item) => item.for_each_path(parent, span, visit),
            Err(error) => error.for_each_path(&|| parent().to(), span, visit),
        }
    }
}

#[cfg(test)]
mod test {
    #![expect(unused)]

    use std::ops::ControlFlow;

    use prelude::Postfix;
    use span::{Span, WithSpan, WithSpanPostfix};

    use crate::{PathLink, PositionResolutionPath, ResolvePosition};

    #[derive(Debug)]
    enum TestResolvedNode<'a> {
        Parent(ParentPath<'a>),
        Child(ChildPath<'a>),
        SelfContained(SelfContainedPath<'a>),
    }

    #[derive(Debug)]
    struct Parent {
        children: Vec<WithSpan<Child>>,
    }

    #[derive(Debug)]
    struct Child {
        children: Vec<WithSpan<Child>>,
    }

    type ParentPath<'a> = PositionResolutionPath<&'a Parent, ()>;

    #[derive(Debug)]
    enum ChildParent<'a> {
        Parent(ParentPath<'a>),
        Child(PathLink<'a, ChildPath<'a>>),
    }

    type ChildPath<'a> = PositionResolutionPath<&'a Child, ChildParent<'a>>;

    #[derive(Debug)]
    struct SelfContained {}

    type SelfContainedPath<'a> = PositionResolutionPath<&'a WithSpan<SelfContained>, ()>;

    impl ResolvePosition for Parent {
        type Parent<'a> = ();

        type ResolvedNode<'a> = TestResolvedNode<'a>;

        fn resolve<'a>(
            &'a self,
            parent: Self::Parent<'a>,
            position: Span,
        ) -> Self::ResolvedNode<'a> {
            match self
                .children
                .iter()
                .find(|child| child.location.contains(position))
            {
                Some(child) => {
                    let parent = <Child as ResolvePosition>::Parent::Parent(self.path(parent));
                    child.item.resolve(parent, position)
                }
                None => Self::ResolvedNode::Parent(self.path(parent)),
            }
        }

        fn for_each_path<'a>(
            &'a self,
            _parent: &dyn Fn() -> Self::Parent<'a>,
            span: Span,
            visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
        ) where
            Self: 'static,
        {
            visit(Self::ResolvedNode::Parent(self.path(())).with_span(span));
            self.children.iter().for_each(|child| {
                child.item.for_each_path(
                    &|| ChildParent::Parent(self.path(())),
                    child.location,
                    visit,
                );
            });
        }
    }

    impl ResolvePosition for Child {
        type Parent<'a> = ChildParent<'a>;

        type ResolvedNode<'a> = TestResolvedNode<'a>;

        fn resolve<'a>(
            &'a self,
            mut parent: Self::Parent<'a>,
            position: Span,
        ) -> Self::ResolvedNode<'a> {
            match self
                .children
                .iter()
                .find(|child| child.location.contains(position))
            {
                Some(child) => {
                    let parent = <Child as ResolvePosition>::Parent::Child(self.path(parent).to());
                    child.item.resolve(parent, position)
                }
                None => Self::ResolvedNode::Child(self.path(parent)),
            }
        }

        fn for_each_path<'a>(
            &'a self,
            parent: &dyn Fn() -> Self::Parent<'a>,
            span: Span,
            visit: &mut impl for<'p> FnMut(WithSpan<Self::ResolvedNode<'p>>),
        ) where
            Self: 'static,
        {
            visit(Self::ResolvedNode::Child(self.path(parent())).with_span(span));
            let path = self.path(parent());
            self.children.iter().for_each(|child| {
                child.item.for_each_path(
                    &|| ChildParent::Child(PathLink::Borrowed(path.reference())),
                    child.location,
                    visit,
                );
            });
        }
    }

    #[test]
    fn resolve_no_children_inside() {
        let item = Parent { children: vec![] };

        let result = item.resolve((), Span::new(0, 0));

        assert!(matches!(result, TestResolvedNode::Parent(_)));
    }

    #[test]
    fn resolve_outside() {
        let item = Parent { children: vec![] };

        let result = item.resolve((), Span::new(100, 100));

        // It will still "match", even if we made a mistake and didn't check the
        // span.
        assert!(matches!(result, TestResolvedNode::Parent(_)));
    }

    #[test]
    fn resolve_parent_with_children() {
        let item = Parent {
            children: Child { children: vec![] }
                .with_span(Span::new(0, 5))
                .wrap_vec(),
        };

        let result = item.resolve((), Span::new(0, 4));

        match result {
            TestResolvedNode::Child(child) => {
                assert!(matches!(child.parent, ChildParent::Parent(_)));
            }
            _ => {
                panic!("Unexpected variant")
            }
        }
    }

    #[test]
    fn resolve_parent_with_nested_children() {
        let item = Parent {
            children: Child {
                children: Child { children: vec![] }
                    .with_span(Span::new(0, 3))
                    .wrap_vec(),
            }
            .with_span(Span::new(0, 5))
            .wrap_vec(),
        };

        let result = item.resolve((), Span::new(0, 2));

        match result {
            TestResolvedNode::Child(child) => {
                assert!(matches!(child.parent, ChildParent::Child(_)));
            }
            _ => {
                panic!("Unexpected variant")
            }
        }
    }
}
