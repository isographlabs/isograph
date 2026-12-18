/// The name of an entity or of a built-in type, which share one namespace.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct EntityName(pub String);

/// A key of a record entity or of a record literal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct RecordKey(pub String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct VariableName(pub String);

/// A type parameter of a declaration or of a field, `T` in
/// `entity Pair<T, E>` and in `field<T> Page<T>.count`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct TypeParameterName(pub String);

/// The name of a variant of an enum, `Compact` in
/// `enum Size { Compact, Full }`. Scoped to its enum.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct VariantName(pub String);

/// The name of a field, `contains` in `field<T> Page<T>.contains(item: T)`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub struct FieldName(pub String);
