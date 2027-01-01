mod built_in;
mod iso_type;
mod matching;
mod names;
mod selectable_key;
mod shape;

pub use names::{
    DescriptionValue, EntityName, NumberLiteralText, SelectableName, StringLiteralValue,
    TypeParameterName, ValueKeyName, VariableName, VariantName,
};

pub use built_in::{
    ARRAY, BOOLEAN, CELL, NUMBER, OPTION, OpaqueBuiltIn, ROOT, SOURCE_POSITION, STRING, UNIT,
};
pub use iso_type::{
    EntityHead, EntityType, FieldType, IsoType, OpaqueType, TypeArgumentCountError,
    infallible_promise_type, option_type, root_type, source_position_type, string_type, unit_type,
};
pub use matching::{ParentKey, ParentKeyEntity, ParentKeyKind, common_record, match_parent};
use matching::{ParentKeyId, parent_key, record_key};
pub use selectable_key::{FieldOwner, SelectableKey, field_key, field_key_on_record};
pub use shape::{NamedEntity, Payload, Shape};

#[cfg(test)]
mod test_types;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
