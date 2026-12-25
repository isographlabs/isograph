mod built_in;
mod iso_type;
mod matching;
mod names;
mod shape;

pub use names::{
    DescriptionValue, EntityName, NumberLiteralText, SelectableName, StringLiteralValue,
    TypeParameterName, ValueKeyName, VariableName, VariantName,
};

pub(crate) use built_in::ROOT;
pub use built_in::{ARRAY, BUILT_INS, BuiltIn, built_in};
pub(crate) use iso_type::type_arguments_text;
pub use iso_type::{EntityHead, EntityType, IsoType, TypeArgumentCountError, root_type};
pub use matching::{
    CommonRecord, ParentKey, ParentKeyEntity, ParentKeyId, ParentKeyKind, common_record,
    match_parent, parent_key,
};
pub use shape::{MemberName, NamedEntity, Payload, Shape};

#[cfg(test)]
mod test_types;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
