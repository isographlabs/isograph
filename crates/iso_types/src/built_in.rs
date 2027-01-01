use std::sync::LazyLock;

use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::EntityName;

pub static ARRAY: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Array.into_str().intern().to());
pub static CELL: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Cell.into_str().intern().to());
pub static ROOT: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Root.into_str().intern().to());

pub static UNIT: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Unit.into_str().intern().to());

pub const STRING: &str = OpaqueBuiltIn::String.into_str();
pub const NUMBER: &str = OpaqueBuiltIn::Number.into_str();
pub const BOOLEAN: &str = OpaqueBuiltIn::Boolean.into_str();
pub const OPTION: &str = "Option";
pub const SOURCE_POSITION: &str = "SourcePosition";

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(const_into_str)]
pub enum OpaqueBuiltIn {
    Array,
    Boolean,
    Cell,
    InfalliblePromise,
    Number,
    Root,
    String,
    Unit,
}

impl OpaqueBuiltIn {
    pub fn of_entity(name: EntityName) -> Option<Self> {
        name.lookup().parse().ok()
    }
}
