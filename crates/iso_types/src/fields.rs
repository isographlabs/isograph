use std::collections::BTreeMap;

use nonempty::NonEmpty;
use prelude::Postfix;

use crate::{
    Declarations, FieldDeclaration, FieldName, IsoType, Scope, Selection, TypeError,
    TypeParameterName, Value, ValueError, VariableName,
};

/// A set of field declarations in which every type resolves against
/// `declarations`, every type parameter is used where it is declared, and
/// a selection of a name on a record matches at most one field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields<'a> {
    pub(crate) declarations: &'a Declarations,
    /// Each field, at the index of its declaration in the input.
    pub(crate) all: Vec<Field>,
    /// The index of each field of each name.
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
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
    /// `fields` with every type resolved, or every error of every field.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
    ) -> Result<Fields<'_>, NonEmpty<FieldError>> {
        unimplemented!()
    }
}

impl Declarations {
    /// An error for each of `arguments` that does not fit the parameter at
    /// its position in `parameters`, and for each argument that is missing
    /// or extra.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError> {
        unimplemented!()
    }
}

impl Fields<'_> {
    /// The field of the declaration at `index` in the input.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn field(&self, index: usize) -> Option<&Field> {
        unimplemented!()
    }

    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`. The arguments of `selection` are not read.
    #[expect(unused_variables, reason = "the body is unimplemented")]
    pub fn resolve_selection(
        &self,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
        unimplemented!()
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

    /// The type after `to`. `None` for a field written without `to`.
    pub fn to(&self) -> Option<&IsoType> {
        self.to.as_ref()
    }

    /// The scope of the field's selection set.
    pub fn scope(&self) -> Scope {
        unimplemented!()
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
    /// `None` for a field written without `to`.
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
    "This field and the field of the declaration at {other} have the same name, and a record of type `{record}` matches both parents."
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
    "`{field}` is on {}, and this record is a `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: FieldName,
    /// The parent of each field of the name, in declaration order.
    pub parents: Vec<IsoType>,
    pub record: IsoType,
}

/// `` `Page<Number>` `` or `` `Page<Number>` and `Option<T>` ``
#[expect(unused_variables, reason = "the body is unimplemented")]
fn parents_text(parents: &[IsoType]) -> String {
    unimplemented!()
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{field}` takes {expected} type arguments, and this selection writes {written}.")]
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
#[error("The field takes {expected} arguments, and this selection passes {written}.")]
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
