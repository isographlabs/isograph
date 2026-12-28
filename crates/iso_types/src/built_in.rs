use std::sync::LazyLock;

use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::EntityName;

pub static ARRAY: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Array.into_str().intern().to());
pub static ROOT: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Root.into_str().intern().to());

pub static UNIT: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Unit.into_str().intern().to());

pub const STRING: &str = OpaqueBuiltIn::String.into_str();
pub const NUMBER: &str = OpaqueBuiltIn::Number.into_str();
pub const BOOLEAN: &str = OpaqueBuiltIn::Boolean.into_str();
pub const OPTION: &str = "Option";
pub const SOURCE_POSITION: &str = "SourcePosition";

/// A built-in entity without a body. Every host language has a type for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(const_into_str)]
pub enum OpaqueBuiltIn {
    Array,
    Boolean,
    Number,
    Root,
    String,
    Unit,
}

impl OpaqueBuiltIn {
    /// `None` for every other entity.
    pub fn of_entity(name: EntityName) -> Option<Self> {
        name.lookup().parse().ok()
    }
}
