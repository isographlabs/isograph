use std::fmt;

use common_lang_types::{SelectionName, VariantName};
use iso_types::{EntityType, IsoType, TypeParameterName};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}, so it has {selection}.", found_text(type_source.as_ref(), found))]
pub struct ExpectedEnumError {
    pub type_source: Option<TypeSource>,
    pub found: NonEnumType,
    pub selection: EnumSelection,
}

/// The type that a selection set or a match selects on.
#[derive(Clone, Copy)]
pub(crate) struct ParentType<'a> {
    pub type_: &'a IsoType,
    /// `None` for the parent of a declaration and for the payload of `_`.
    pub type_source: Option<TypeSource>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum TypeSource {
    #[strum(to_string = "`{0}`")]
    Field(SelectionName),
    #[strum(to_string = "The payload of `{0}`")]
    Payload(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum NonEnumType {
    #[strum(to_string = "`{0}` is a struct")]
    Struct(EntityType),
    #[strum(to_string = "`{0}` is an opaque entity")]
    Opaque(EntityType),
    #[strum(to_string = "`{0}` is a list")]
    List(EntityType),
    #[strum(to_string = "`{0}` is a type parameter")]
    Parameter(TypeParameterName),
    #[strum(to_string = "The payload of `_` is treated as a type parameter")]
    WildcardPayload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum EnumSelection {
    #[strum(to_string = "no variants to match")]
    Match,
    #[strum(to_string = "no variant `{0}`")]
    Variant(VariantName),
}

fn found_text<'a>(
    source: Option<&'a TypeSource>,
    found: &'a NonEnumType,
) -> impl fmt::Display + 'a {
    fmt::from_fn(move |f| {
        let Some(source) = source else {
            return write!(f, "{found}");
        };
        match found {
            NonEnumType::Struct(ty) | NonEnumType::Opaque(ty) | NonEnumType::List(ty) => {
                write!(f, "{source} has type `{ty}`, and {found}")
            }
            NonEnumType::Parameter(name) => write!(f, "{source} has type `{name}`, and {found}"),
            NonEnumType::WildcardPayload => write!(
                f,
                "{source} has the type of the payload of `_`, which is treated as a type parameter"
            ),
        }
    })
}
