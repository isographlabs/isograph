use std::fmt;

use common_lang_types::{SelectionName, VariantName};
use iso_types::{EntityType, FieldType, TypeParameterName};
use prelude::Postfix;

use crate::entry_layers::ParentType;

pub(crate) fn expected_enum_message(
    parent: &ParentType,
    found: &NonEnumType,
    selection: EnumSelection,
) -> String {
    format!("{}, so it has {selection}.", found_text(parent, found))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum TypeSource {
    #[strum(to_string = "`{0}`")]
    Field(SelectionName),
    #[strum(to_string = "The payload of `{0}`")]
    Payload(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum NonEnumType {
    #[strum(to_string = "`{0}` is a struct")]
    Struct(EntityType<FieldType>),
    #[strum(to_string = "`{0}` is an opaque entity")]
    Opaque(EntityType<FieldType>),
    #[strum(to_string = "`{0}` is a list")]
    List(EntityType<FieldType>),
    #[strum(to_string = "`{0}` is a type parameter")]
    Parameter(TypeParameterName),
    #[strum(to_string = "The payload of `_` is treated as a type parameter")]
    WildcardPayload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EnumSelection {
    #[strum(to_string = "no variants to match")]
    Match,
    #[strum(to_string = "no variant `{0}`")]
    Variant(VariantName),
}

fn found_text<'a>(parent: &'a ParentType, found: &'a NonEnumType) -> impl fmt::Display + 'a {
    fmt::from_fn(move |f| {
        let Some(source) = parent.type_source else {
            return write!(f, "{found}");
        };
        match found {
            NonEnumType::Struct(_)
            | NonEnumType::Opaque(_)
            | NonEnumType::List(_)
            | NonEnumType::Parameter(_) => {
                let type_ = parent.declared_type.reference();
                write!(f, "{source} has type `{type_}`, and {found}")
            }
            NonEnumType::WildcardPayload => write!(
                f,
                "{source} has the type of the payload of `_`, which is treated as a type parameter"
            ),
        }
    })
}
