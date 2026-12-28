mod built_in;
mod iso_type;
mod matching;
mod names;
mod shape;

pub use names::{
    DescriptionValue, EntityName, NumberLiteralText, SelectableName, StringLiteralValue,
    TypeParameterName, ValueKeyName, VariableName, VariantName,
};

pub use built_in::{
    ARRAY, BOOLEAN, NUMBER, OPTION, OpaqueBuiltIn, ROOT, SOURCE_POSITION, STRING, UNIT,
};
pub use iso_type::{
    EntityHead, EntityType, IsoType, TypeArgumentCountError, array_type, option_type, root_type,
    source_position_type, string_type, unit_type,
};
pub use matching::{
    CommonRecord, ExactRecord, ParentKey, ParentKeyEntity, ParentKeyId, ParentKeyKind,
    common_record, match_parent, parent_key,
};
pub use shape::{NamedEntity, Payload, Shape};

#[cfg(test)]
mod test_types;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
