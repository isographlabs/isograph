use prelude::Postfix;

/// A stack that changes only through scoped pushes. Each pushed item is
/// popped when its scope ends.
#[derive(Debug)]
pub struct Stack<T>(Vec<T>);

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack(Vec::new())
    }

    /// The items on the stack, with the most recently pushed item last.
    pub fn all(&self) -> &[T] {
        self.0.reference()
    }

    pub fn with_pushed<R>(&mut self, item: T, do_stuff: impl FnOnce(&mut Stack<T>) -> R) -> R {
        self.0.push(item);
        let result = do_stuff(self);
        self.0.pop();
        result
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Stack::new()
    }
}

#[cfg(test)]
mod test {
    use prelude::Postfix;

    use crate::Stack;

    #[test]
    fn a_pushed_item_is_on_the_stack_until_the_closure_returns() {
        let mut stack = Stack::new();

        stack.with_pushed(1, |stack| {
            stack.with_pushed(2, |stack| {
                assert_eq!(stack.all(), [1, 2].reference());
            });
            assert_eq!(stack.all(), [1].reference());
        });

        assert!(stack.all().is_empty());
    }
}
