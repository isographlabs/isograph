use std::fmt::Display;

use nonempty::NonEmpty;

use crate::{
    EntityName, FieldName, RecordKey, TypeParameterName, Value, VariableName, VariantName,
};

/// A type as an iso literal writes it: a name and its type arguments.
/// `Array<String>` is the name `Array` with the one argument `String`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct WrittenType {
    pub name: EntityName,
    pub arguments: Vec<WrittenType>,
}

/// `<A, B>`, or nothing when `arguments` is empty.
pub(crate) fn type_arguments_text<'a, T: Display + 'a>(
    arguments: impl IntoIterator<Item = &'a T>,
) -> String {
    let arguments = arguments
        .into_iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if arguments.is_empty() {
        return String::new();
    }
    format!("<{}>", arguments.join(", "))
}

/// The type that a list or a constructed value writes before its payload,
/// with all of its type arguments or none: `Option<Number>` in
/// `Option<Number>.Some(5)`, and `Option` in `Option.Some(5)`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments.iter().flat_map(NonEmpty::iter)))]
pub struct WrittenValueType {
    pub name: EntityName,
    /// `None` when the value leaves its type arguments out, and for a type
    /// that takes none.
    pub arguments: Option<NonEmpty<WrittenType>>,
}

/// An `entity`, `struct` or `enum` declaration as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityDeclaration {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub body: DeclarationBody,
}

/// The part of a declaration that its keyword decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationBody {
    /// `entity Clock`. The host defines the self type.
    Opaque,
    /// `struct Cursor(String)` or `struct User { name: String }`.
    Payload(PayloadDeclaration),
    /// `enum Shape { Circle(Number), Rect(Rect), Point }`, or `enum Void {}`.
    Enum(Vec<VariantDeclaration>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadDeclaration {
    /// `(String)`
    Wrapper(WrittenType),
    /// `{ name: String }`
    Record(Vec<RecordEntry>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantDeclaration {
    pub name: VariantName,
    /// `None` for a variant written without a payload, `Point`.
    pub payload: Option<WrittenType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordEntry {
    pub key: RecordKey,
    pub type_: WrittenType,
}

/// A `field` declaration as written, without its directives, its
/// description and its selection set. `field<T> T.asOk<E> to Result<T, E>`
/// has the parent type parameter `T`, the parent `T`, the name `asOk`, the
/// type parameter `E` and the type `Result<T, E>` after `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration {
    /// The type parameters after `field`.
    pub parent_type_parameters: Vec<TypeParameterName>,
    pub parent: WrittenType,
    pub name: FieldName,
    /// The type parameters after the name.
    pub type_parameters: Vec<TypeParameterName>,
    pub parameters: Vec<ParameterDeclaration>,
    /// `None` for a field written without `to`.
    pub to: Option<WrittenType>,
}

/// `number: Number`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterDeclaration {
    pub name: VariableName,
    pub type_: WrittenType,
}

/// A selection as written, without its alias, its directives and its
/// selection set. `asOk<String>(e)` selects `asOk` with the type argument
/// `String` and the argument `e`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub field: FieldName,
    pub type_arguments: Vec<WrittenType>,
    pub arguments: Vec<Value>,
}
