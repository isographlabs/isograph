#[doc(hidden)]
pub use prelude::Postfix as __Postfix;

#[macro_export]
macro_rules! u64_newtype {
    ($named:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Default)]
        pub struct $named(pub u64);

        impl std::fmt::Display for $named {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_fmt(format_args!("{}({})", stringify!($named), self.0))
            }
        }

        impl From<u64> for $named {
            fn from(other: u64) -> Self {
                Self(other)
            }
        }

        impl From<usize> for $named {
            fn from(other: usize) -> Self {
                Self(other as u64)
            }
        }

        impl std::ops::Deref for $named {
            type Target = u64;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl $named {
            pub fn as_usize(&self) -> usize {
                self.0 as usize
            }
        }

        impl serde::Serialize for $named {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.serialize_u64(**self)
            }
        }

        impl<'de> serde::Deserialize<'de> for $named {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                use $crate::__Postfix;
                let v = <u64 as serde::Deserialize>::deserialize(deserializer)?;
                $named::from(v).wrap_ok()
            }
        }
    };
}

#[macro_export]
macro_rules! u64_conversion {
    (from: $from:ident, to: $to:ident) => {
        impl From<$from> for $to {
            fn from(other: $from) -> Self {
                Self(other.0)
            }
        }
    };
}

#[cfg(test)]
#[expect(
    dead_code,
    reason = "the macro expands methods that this test does not call"
)]
mod test {
    crate::u64_newtype!(ExampleId);

    #[test]
    fn display_prints_the_type_name_and_value() {
        assert_eq!(ExampleId(42).to_string(), "ExampleId(42)");
    }
}
