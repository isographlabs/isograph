use prelude::Postfix;

/// An iterator whose `peek` returns a guard. [`Peek::commit`] consumes the
/// peeked item. Dropping the guard leaves the peeked item as the next item.
pub struct SafePeekable<I: Iterator> {
    iter: I,
    peeked: Option<I::Item>,
}

pub trait IntoSafePeekable: Iterator + Sized {
    fn safe_peekable(self) -> SafePeekable<Self>;
}

impl<I: Iterator> IntoSafePeekable for I {
    fn safe_peekable(self) -> SafePeekable<I> {
        SafePeekable {
            iter: self,
            peeked: None,
        }
    }
}

impl<I: Iterator> SafePeekable<I> {
    pub fn peek(&mut self) -> Option<Peek<'_, I::Item>> {
        if self.peeked.is_none() {
            self.peeked = self.iter.next();
        }
        match self.peeked {
            Some(_) => Peek(&mut self.peeked).wrap_some(),
            None => None,
        }
    }
}

impl<I: Iterator + Clone> SafePeekable<I> {
    /// Returns the items after the next item without consuming any item.
    pub fn after_next(&mut self) -> I {
        let mut after = self.iter.clone();
        if self.peeked.is_none() {
            after.next();
        }
        after
    }
}

impl<I: Iterator> Iterator for SafePeekable<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.peeked.take().or_else(|| self.iter.next())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let buffered = usize::from(self.peeked.is_some());
        let (lower, upper) = self.iter.size_hint();
        (
            lower.saturating_add(buffered),
            upper.and_then(|upper| upper.checked_add(buffered)),
        )
    }
}

pub struct Peek<'a, T>(&'a mut Option<T>);

impl<T> Peek<'_, T> {
    pub fn view(&self) -> &T {
        self.0
            .as_ref()
            .expect("a Peek exists only while the slot holds an item")
    }

    pub fn commit(self) -> T {
        self.0
            .take()
            .expect("a Peek exists only while the slot holds an item")
    }
}

#[cfg(test)]
mod test {
    use prelude::Postfix;

    use crate::IntoSafePeekable;

    #[test]
    fn a_dropped_peek_leaves_the_item_as_the_next_item() {
        let mut iter = [1, 2].into_iter().safe_peekable();

        {
            let peek = iter.peek().expect("two items remain");
            assert_eq!(peek.view(), 1.reference());
        }

        let peek = iter.peek().expect("two items remain");
        assert_eq!(peek.view(), 1.reference());
    }

    #[test]
    fn commit_returns_the_viewed_item_and_consumes_it() {
        let mut iter = [1, 2].into_iter().safe_peekable();

        assert_eq!(iter.peek().expect("two items remain").commit(), 1);

        let peek = iter.peek().expect("one item remains");
        assert_eq!(peek.view(), 2.reference());
    }

    #[test]
    fn a_non_copy_item_moves_out_through_commit() {
        let mut iter = String::from("a").wrap_vec().into_iter().safe_peekable();

        let peek = iter.peek().expect("one item remains");
        assert_eq!(*peek.view(), "a");
        assert_eq!(peek.commit(), "a");
    }

    #[test]
    fn peek_on_an_exhausted_iterator_is_none() {
        let mut iter = std::iter::empty::<i32>().safe_peekable();

        assert!(iter.peek().is_none());
    }

    #[test]
    fn committing_the_last_item_exhausts_the_iterator() {
        let mut iter = [1].into_iter().safe_peekable();

        assert_eq!(iter.peek().expect("one item remains").commit(), 1);

        assert!(iter.peek().is_none());
    }

    #[test]
    fn size_hint_counts_the_buffered_item() {
        let mut iter = [1, 2].into_iter().safe_peekable();
        assert_eq!(iter.size_hint(), (2, 2usize.wrap_some()));

        {
            let _peek = iter.peek().expect("two items remain");
        }
        assert_eq!(iter.size_hint(), (2, 2usize.wrap_some()));

        iter.peek().expect("two items remain").commit();
        assert_eq!(iter.size_hint(), (1, 1usize.wrap_some()));
    }

    #[test]
    fn after_next_skips_the_next_item_whether_or_not_it_was_peeked() {
        let mut iter = [1, 2, 3].into_iter().safe_peekable();
        assert_eq!(iter.after_next().collect::<Vec<_>>(), vec![2, 3]);

        {
            let _peek = iter.peek().expect("three items remain");
        }
        assert_eq!(iter.after_next().collect::<Vec<_>>(), vec![2, 3]);

        assert_eq!(iter.next(), 1i32.wrap_some());
    }

    #[test]
    fn after_next_of_the_last_item_is_empty() {
        let mut iter = [1].into_iter().safe_peekable();
        assert_eq!(iter.after_next().next(), None);

        iter.next();
        assert_eq!(iter.after_next().next(), None);
    }

    #[test]
    fn next_returns_the_item_a_dropped_peek_left() {
        let mut iter = [1, 2].into_iter().safe_peekable();

        {
            let _peek = iter.peek().expect("two items remain");
        }

        assert_eq!(iter.next(), 1i32.wrap_some());
        assert_eq!(iter.next(), 2i32.wrap_some());
        assert_eq!(iter.next(), None);
    }
}
