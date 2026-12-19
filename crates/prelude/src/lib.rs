mod insert_if_unique;

pub use insert_if_unique::{DuplicateKey, insert_into_set_if_unique, vacant_entry_if_unique};

pub trait Postfix
where
    Self: Sized,
{
    #[inline(always)]
    fn wrap<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }

    #[inline(always)]
    fn wrap_ok<E>(self) -> Result<Self, E> {
        Ok(self)
    }

    #[inline(always)]
    fn wrap_err<T>(self) -> Result<T, Self> {
        Err(self)
    }

    #[inline(always)]
    fn wrap_some(self) -> Option<Self> {
        Some(self)
    }

    #[inline(always)]
    fn boxed(self) -> Box<Self> {
        Box::new(self)
    }

    /// `Some(())` when `self` is `true`, and `None` when it is `false`.
    #[inline(always)]
    fn to_option(self) -> Option<()>
    where
        Self: Into<bool>,
    {
        if self.into() { Some(()) } else { None }
    }

    #[inline(always)]
    fn to<T>(self) -> T
    where
        Self: Into<T>,
    {
        self.into()
    }

    #[inline(always)]
    fn dbg(self) -> Self
    where
        Self: std::fmt::Debug,
    {
        dbg!(self)
    }

    #[inline(always)]
    fn dbg_with_note(self, note: &'static str) -> Self
    where
        Self: std::fmt::Debug,
    {
        dbg!((note, self)).1
    }

    #[inline(always)]
    fn note_todo(self, #[expect(unused)] message: &'static str) -> Self {
        self
    }

    #[inline(always)]
    fn note_do_not_commit(self, #[expect(unused)] message: &'static str) -> Self {
        self
    }

    #[inline(always)]
    fn dereference(self) -> <Self as std::ops::Deref>::Target
    where
        Self: std::ops::Deref,
        <Self as std::ops::Deref>::Target: Copy,
    {
        *self
    }

    #[inline(always)]
    fn reference(&self) -> &Self {
        self
    }

    #[inline(always)]
    fn wrap_vec(self) -> Vec<Self> {
        vec![self]
    }
}

impl<T> Postfix for T {}

pub trait ErrClone {
    type Target<'a>
    where
        Self: 'a;

    fn clone_err<'a>(&'a self) -> Self::Target<'a>;
}

impl<T, E: Clone> ErrClone for Result<T, E> {
    type Target<'a>
        = Result<&'a T, E>
    where
        T: 'a,
        E: 'a;

    fn clone_err<'a>(&'a self) -> Self::Target<'a> {
        self.as_ref().map_err(Clone::clone)
    }
}

pub trait DropErr {
    type Target;
    fn drop_err(self) -> Self::Target;
}

impl<T, E> DropErr for Result<T, E> {
    type Target = Result<T, ()>;

    fn drop_err<'a>(self) -> Self::Target {
        self.map_err(|_| ())
    }
}

#[cfg(test)]
mod postfix_constructors;
