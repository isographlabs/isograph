use std::collections::{BTreeMap, BTreeSet};

use nonempty::NonEmpty;
use prelude::Postfix;

use crate::declarations::counted;
use crate::{
    Declarations, EntityName, FieldDeclaration, FieldName, IsoType, Scope, Selection, TypeError,
    TypeParameterName, Value, ValueError, VariableName,
};

/// The fields whose declarations have no error, in which every type
/// resolves, every type parameter is used where it is declared, and a
/// selection of a name on a record matches at most one field, and the name
/// of each field declaration that has an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields {
    /// Each field without an error, at the index of its declaration in the
    /// input.
    pub(crate) all: Vec<Option<Field>>,
    /// The index of each field without an error of each name.
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
    pub(crate) invalid: BTreeSet<FieldName>,
}

/// The fields without an error, and every error in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedFields {
    pub fields: Fields,
    pub errors: Vec<FieldError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub(crate) parent_type_parameters: Vec<TypeParameterName>,
    /// The types of the records that the field is on, where each parent type
    /// parameter stands for any type.
    pub(crate) parent: IsoType,
    pub(crate) name: FieldName,
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) to: Option<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}

impl Declarations {
    /// `fields` with every type resolved, and every error of every field.
    /// Of two fields of one name whose parents overlap, the earlier one is
    /// valid and the later one has `Overlap`. `invalid_names` are the names
    /// of the field declarations that did not convert, which a selection
    /// treats as fields with an error.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
        invalid_names: &[FieldName],
    ) -> ValidatedFields {
        todo!()
    }
}

impl Fields {
    /// The field of the declaration at `index` in the input. `None` when
    /// that declaration has an error.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn field(&self, index: usize) -> Option<&Field> {
        todo!()
    }

    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`, and `declarations` resolve its type arguments. The
    /// arguments of `selection` are not read.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn resolve_selection(
        &self,
        declarations: &Declarations,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
        todo!()
    }
}

impl Declarations {
    /// An error for each of `arguments` that does not fit the parameter at
    /// its position in `parameters`, and for each argument that is missing
    /// or extra.
    #[expect(
        unused_variables,
        reason = "a later commit of the stack writes the body"
    )]
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError> {
        todo!()
    }
}

impl Field {
    pub fn parent_type_parameters(&self) -> &[TypeParameterName] {
        self.parent_type_parameters.as_slice()
    }

    pub fn parent(&self) -> &IsoType {
        self.parent.reference()
    }

    pub fn name(&self) -> &FieldName {
        self.name.reference()
    }

    pub fn type_parameters(&self) -> &[TypeParameterName] {
        self.type_parameters.as_slice()
    }

    pub fn parameters(&self) -> &[Parameter] {
        self.parameters.as_slice()
    }

    /// The type after `to`.
    pub fn to(&self) -> Option<&IsoType> {
        self.to.as_ref()
    }

    /// The parent with each parent type parameter replaced by its position
    /// in the list after `field`. `field<T> Result<T, T>.either` has the
    /// key `Result` applied to position 0 twice.
    pub fn parent_key(&self) -> ParentKey {
        todo!()
    }

    /// The scope of the field's selection set.
    pub fn scope(&self) -> Scope {
        todo!()
    }
}

/// The parent of a field with each parent type parameter replaced by its
/// position in the list after `field`. Two fields of one name whose parents
/// do not overlap have different parent keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParentKey {
    String,
    Number,
    Boolean,
    Array(Box<ParentKey>),
    Entity(ParentKeyEntity),
    /// The parent type parameter at this position.
    Position(usize),
}

/// An entity with the key of each of its type arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParentKeyEntity {
    pub name: EntityName,
    pub arguments: Vec<ParentKey>,
}

/// What a parent key says about the fields of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKeyKind<'a> {
    /// A position alone, as for `field<T> T.describe`: the field is on every
    /// type.
    EveryType,
    /// A name applied to distinct positions, as for `field User.name`,
    /// `field String.uppercase` and `field<T, E> Result<T, E>.isOk`. No other
    /// field of the name is on a record of this name.
    General(&'a str),
    /// Any other name and its arguments, as for `field Page<Number>.sum` and
    /// `field<T> Result<T, T>.either`.
    Specific(SpecificParent<'a>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecificParent<'a> {
    pub name: &'a str,
    pub arguments: &'a [ParentKey],
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_> {
        todo!()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedSelection {
    /// The index of the selected field's declaration.
    pub field: usize,
    /// The type of each parent type parameter of the field, then of each of
    /// its own type parameters.
    pub type_arguments: Vec<IsoType>,
    /// Each parameter of the field, with both lists of type parameters
    /// replaced in its type.
    pub parameters: Vec<Parameter>,
    /// The type after the field's `to`, with its type parameters replaced.
    pub record: Option<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct FieldError {
    /// The index of the field declaration in the input.
    pub field: usize,
    pub problem: FieldProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FieldProblem {
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("This field declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("The type parameter `{0}` is declared after `field` and is not in the parent.")]
    ParentTypeParameterNotInParent(TypeParameterName),
    #[error(
        "The type parameter `{0}` is declared after the name and is in no parameter type and not after `to`."
    )]
    UnusedTypeParameter(TypeParameterName),
    #[error("This field declares the parameter `{0}` more than once.")]
    DuplicateParameter(VariableName),
    #[error("{0}")]
    Overlap(FieldOverlap),
    #[error("{0}")]
    Type(Box<FieldTypeError>),
}

/// Two fields of one name whose parents both match one record type.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "A field of this name declared earlier is on a parent that a record of type `{record}` also matches."
)]
pub struct FieldOverlap {
    /// The index of the earlier field declaration.
    pub other: usize,
    /// The most general record type that matches both parents.
    pub record: IsoType,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct FieldTypeError {
    pub position: FieldTypePosition,
    pub error: TypeError,
}

/// The written type of a field declaration that has the error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldTypePosition {
    Parent,
    Parameter(VariableName),
    To,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SelectionError {
    #[error("No field is named `{0}`.")]
    UnknownField(FieldName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    TypeArgumentCount(TypeArgumentCountMismatch),
    #[error("{0}")]
    TypeArgument(TypeArgumentError),
    /// No field without an error of the name matches the record, and a
    /// field of the name has an error.
    #[error("A field named `{0}` has an error in its declaration.")]
    InvalidField(FieldName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentListError {
    #[error("This selection does not pass `{0}`.")]
    MissingArgument(VariableName),
    #[error("{0}")]
    ArgumentCount(SelectionArgumentCountMismatch),
    #[error("{0}")]
    Argument(ArgumentError),
}

/// A record whose type matches the parent of no field of the selected name.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` is on {}, and this record's type is `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: FieldName,
    /// The parent of each field of the name, in declaration order.
    pub parents: NonEmpty<IsoType>,
    pub record: IsoType,
}

/// `` `Page<Number>` ``, or `` `Page<Number>`, `T` and `Option<T>` ``.
fn parents_text(parents: &NonEmpty<IsoType>) -> String {
    let (first, rest) = parents.split_first();
    match rest.split_last() {
        None => format!("`{first}`"),
        Some((last, middle)) => format!(
            "{} and `{last}`",
            std::iter::once(first)
                .chain(middle)
                .map(|parent| format!("`{parent}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` takes {}, and this selection writes {written}.",
    counted(*expected, "type argument")
)]
pub struct TypeArgumentCountMismatch {
    pub field: FieldName,
    pub expected: usize,
    pub written: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct TypeArgumentError {
    /// The index of the type argument in the selection.
    pub type_argument: usize,
    pub error: TypeError,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "The field takes {}, and this selection passes {written}.",
    counted(*expected, "argument")
)]
pub struct SelectionArgumentCountMismatch {
    pub expected: usize,
    pub written: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct ArgumentError {
    /// The index of the argument in the selection.
    pub argument: usize,
    pub error: ValueError,
}
