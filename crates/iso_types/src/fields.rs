use std::collections::{BTreeMap, BTreeSet};

use nonempty::NonEmpty;
use prelude::Postfix;

use crate::declarations::{all_ok, both, has_the_name_of_a_type, repeated, resolve_written};
use crate::iso_type::TypeKind;
use crate::{
    Declarations, EntityName, FieldDeclaration, FieldName, IsoType, Scope, Selection, TypeError,
    TypeParameterName, Value, ValueError, VariableName, WrittenType,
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
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
    ) -> Result<Fields<'_>, NonEmpty<FieldError>> {
        let arity = self.arity();
        let mut errors = Vec::new();
        let validated = fields
            .iter()
            .enumerate()
            .filter_map(|(index, field)| {
                validate_field(arity.reference(), field)
                    .map(|field| (index, field))
                    .map_err(|problems| {
                        errors.extend(problems.into_iter().map(|problem| FieldError {
                            field: index,
                            problem,
                        }))
                    })
                    .ok()
            })
            .collect::<Vec<_>>();
        errors.extend(overlaps(validated.as_slice()));
        errors.sort_by_key(|error| error.field);
        if let Some(errors) = NonEmpty::from_vec(errors) {
            return errors.wrap_err();
        }
        let all = validated
            .into_iter()
            .map(|(_, field)| field)
            .collect::<Vec<_>>();
        let by_name = all.iter().enumerate().fold(
            BTreeMap::<FieldName, Vec<usize>>::new(),
            |mut by_name, (index, field)| {
                by_name.entry(field.name.clone()).or_default().push(index);
                by_name
            },
        );
        Fields {
            declarations: self,
            all,
            by_name,
        }
        .wrap_ok()
    }
}

impl Declarations {
    /// An error for each of `arguments` that does not fit the parameter at
    /// its position in `parameters`, and for each argument that is missing
    /// or extra.
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError> {
        let mismatches = parameters.iter().zip(arguments).enumerate().flat_map(
            |(argument, (parameter, value))| {
                self.check_value(scope, value, parameter.type_.reference())
                    .into_iter()
                    .map(move |error| {
                        ArgumentListError::Argument(ArgumentError { argument, error })
                    })
            },
        );
        let missing = parameters
            .iter()
            .skip(arguments.len())
            .map(|parameter| ArgumentListError::MissingArgument(parameter.name.clone()));
        let extra = (arguments.len() > parameters.len()).to_option().map(|()| {
            ArgumentListError::ArgumentCount(SelectionArgumentCountMismatch {
                expected: parameters.len(),
                written: arguments.len(),
            })
        });
        mismatches.chain(missing).chain(extra).collect()
    }
}

/// The error of each field whose parent could match the same record type
/// as the parent of an earlier field of the same name. Each field is with
/// the index of its declaration.
fn overlaps(fields: &[(usize, Field)]) -> impl Iterator<Item = FieldError> {
    fields
        .iter()
        .enumerate()
        .flat_map(move |(position, (index, field))| {
            fields[..position]
                .iter()
                .filter(move |(_, earlier)| earlier.name == field.name)
                .filter_map(move |(earlier_index, earlier)| {
                    common_record(earlier, field).map(|record| FieldError {
                        field: index.dereference(),
                        problem: FieldProblem::Overlap(FieldOverlap {
                            other: earlier_index.dereference(),
                            record,
                        }),
                    })
                })
        })
}

/// The most general record type that both parents match, with the parent
/// type parameters of `second` renamed apart from those of `first`. `None`
/// when no record type matches both.
fn common_record(first: &Field, second: &Field) -> Option<IsoType> {
    let mut suffix = "'".to_string();
    while second.parent_type_parameters.iter().any(|binder| {
        first
            .parent_type_parameters
            .contains(TypeParameterName(format!("{}{suffix}", binder.0)).reference())
    }) {
        suffix.push('\'');
    }
    let renaming = second
        .parent_type_parameters
        .iter()
        .map(|binder| {
            (
                binder.clone(),
                TypeParameterName(format!("{}{suffix}", binder.0)),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let second_parent = second.parent.substitute(
        renaming
            .iter()
            .map(|(binder, renamed)| (binder.clone(), IsoType::parameter(renamed.clone())))
            .collect::<BTreeMap<_, _>>()
            .reference(),
    );
    let variables = first
        .parent_type_parameters
        .iter()
        .chain(renaming.values())
        .cloned()
        .collect::<BTreeSet<_>>();
    unify(
        first.parent.reference(),
        second_parent.reference(),
        variables.reference(),
        BTreeMap::new(),
    )
    .map(|unifier| applied(first.parent.reference(), unifier.reference()))
}

/// `unifier` extended so that `first` and `second` become equal, where
/// each type parameter of `variables` may stand for any type. `None` when
/// no extension does.
fn unify(
    first: &IsoType,
    second: &IsoType,
    variables: &BTreeSet<TypeParameterName>,
    unifier: BTreeMap<TypeParameterName, IsoType>,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let first = bound(first, unifier.reference());
    let second = bound(second, unifier.reference());
    match (first.kind(), second.kind()) {
        (TypeKind::Parameter(first), TypeKind::Parameter(second)) if first == second => {
            unifier.wrap_some()
        }
        (TypeKind::Parameter(variable), _) if variables.contains(variable) => {
            bind_variable(variable, second.reference(), unifier)
        }
        (_, TypeKind::Parameter(variable)) if variables.contains(variable) => {
            bind_variable(variable, first.reference(), unifier)
        }
        (TypeKind::String, TypeKind::String)
        | (TypeKind::Number, TypeKind::Number)
        | (TypeKind::Boolean, TypeKind::Boolean) => unifier.wrap_some(),
        (TypeKind::Array(first), TypeKind::Array(second)) => {
            unify(first, second, variables, unifier)
        }
        (TypeKind::Entity(first), TypeKind::Entity(second)) if first.name == second.name => first
            .arguments
            .iter()
            .zip(second.arguments.iter())
            .try_fold(unifier, |unifier, (first, second)| {
                unify(first, second, variables, unifier)
            }),
        _ => None,
    }
}

/// `unifier` with `variable` bound to `type_`, or `None` when `type_` holds
/// `variable`, which would make the type infinite.
fn bind_variable(
    variable: &TypeParameterName,
    type_: &IsoType,
    mut unifier: BTreeMap<TypeParameterName, IsoType>,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let type_ = applied(type_, unifier.reference());
    if holds(type_.reference(), variable) {
        return None;
    }
    unifier.insert(variable.clone(), type_);
    unifier.wrap_some()
}

/// `type_`, or the type that `unifier` binds it to when it is a bound type
/// parameter, followed to the end.
fn bound(type_: &IsoType, unifier: &BTreeMap<TypeParameterName, IsoType>) -> IsoType {
    match type_.kind() {
        TypeKind::Parameter(name) => match unifier.get(name) {
            Some(bound_type) => bound(bound_type, unifier),
            None => type_.clone(),
        },
        _ => type_.clone(),
    }
}

/// `type_` with every type parameter that `unifier` binds replaced, until
/// none is left.
fn applied(type_: &IsoType, unifier: &BTreeMap<TypeParameterName, IsoType>) -> IsoType {
    let once = type_.substitute(unifier);
    if once == *type_ {
        once
    } else {
        applied(once.reference(), unifier)
    }
}

/// Whether `type_` holds the type parameter `variable`.
fn holds(type_: &IsoType, variable: &TypeParameterName) -> bool {
    match type_.kind() {
        TypeKind::String | TypeKind::Number | TypeKind::Boolean => false,
        TypeKind::Array(item) => holds(item, variable),
        TypeKind::Entity(entity) => entity
            .arguments
            .iter()
            .any(|argument| holds(argument, variable)),
        TypeKind::Parameter(name) => name == variable,
    }
}

/// The field that `field` declares, or each problem of it.
fn validate_field(
    arity: &impl Fn(&EntityName) -> Option<usize>,
    field: &FieldDeclaration,
) -> Result<Field, NonEmpty<FieldProblem>> {
    let parent_scope = field
        .parent_type_parameters
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let scope = parent_scope
        .iter()
        .chain(field.type_parameters.iter())
        .cloned()
        .collect::<BTreeSet<_>>();
    let type_problem = |position: FieldTypePosition| {
        move |errors: NonEmpty<TypeError>| {
            errors.map(|error| {
                FieldProblem::Type(
                    FieldTypeError {
                        position: position.clone(),
                        error,
                    }
                    .boxed(),
                )
            })
        }
    };
    let binders = field
        .parent_type_parameters
        .iter()
        .chain(field.type_parameters.iter());
    let own_type_parameter_uses = field
        .parameters
        .iter()
        .map(|parameter| parameter.type_.reference())
        .chain(field.to.iter())
        .collect::<Vec<_>>();
    let problems = repeated(binders.clone())
        .map(FieldProblem::DuplicateTypeParameter)
        .chain(
            binders
                .filter(|binder| has_the_name_of_a_type(arity, binder))
                .cloned()
                .map(FieldProblem::ShadowingTypeParameter),
        )
        .chain(
            field
                .parent_type_parameters
                .iter()
                .filter(|binder| !names(field.parent.reference(), binder))
                .cloned()
                .map(FieldProblem::ParentTypeParameterNotInParent),
        )
        .chain(
            field
                .type_parameters
                .iter()
                .filter(|binder| {
                    !own_type_parameter_uses
                        .iter()
                        .any(|written| names(written, binder))
                })
                .cloned()
                .map(FieldProblem::UnusedTypeParameter),
        )
        .chain(
            repeated(
                field
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.reference()),
            )
            .map(FieldProblem::DuplicateParameter),
        )
        .collect::<Vec<_>>();
    let parent = resolve_written(arity, parent_scope.reference(), field.parent.reference())
        .map_err(type_problem(FieldTypePosition::Parent));
    let parameters = all_ok(field.parameters.iter().map(|parameter| {
        resolve_written(arity, scope.reference(), parameter.type_.reference())
            .map(|type_| Parameter {
                name: parameter.name.clone(),
                type_,
            })
            .map_err(type_problem(FieldTypePosition::Parameter(
                parameter.name.clone(),
            )))
    }));
    let to = field
        .to
        .as_ref()
        .map(|to| {
            resolve_written(arity, scope.reference(), to)
                .map_err(type_problem(FieldTypePosition::To))
        })
        .transpose();
    let problems = match NonEmpty::from_vec(problems) {
        Some(problems) => problems.wrap_err(),
        None => ().wrap_ok(),
    };
    both(problems, both(both(parent, parameters), to)).map(|((), ((parent, parameters), to))| {
        Field {
            parent_type_parameters: field.parent_type_parameters.clone(),
            parent,
            name: field.name.clone(),
            type_parameters: field.type_parameters.clone(),
            parameters,
            to,
        }
    })
}

/// `bindings` with each type parameter of `binders` in `pattern` bound to
/// the part of `record` at its position, or `None` when `record` does not
/// match `pattern`. A type parameter that `pattern` repeats binds to equal
/// types.
fn bind(
    pattern: &IsoType,
    record: &IsoType,
    binders: &[TypeParameterName],
    mut bindings: BTreeMap<TypeParameterName, IsoType>,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    match (pattern.kind(), record.kind()) {
        (TypeKind::Parameter(binder), _) if binders.contains(binder) => {
            match bindings.get(binder) {
                Some(bound) => (bound == record).to_option().map(|()| bindings),
                None => {
                    bindings.insert(binder.clone(), record.clone());
                    bindings.wrap_some()
                }
            }
        }
        (TypeKind::String, TypeKind::String)
        | (TypeKind::Number, TypeKind::Number)
        | (TypeKind::Boolean, TypeKind::Boolean) => bindings.wrap_some(),
        (TypeKind::Parameter(pattern), TypeKind::Parameter(record)) if pattern == record => {
            bindings.wrap_some()
        }
        (TypeKind::Array(pattern), TypeKind::Array(record)) => {
            bind(pattern, record, binders, bindings)
        }
        (TypeKind::Entity(pattern), TypeKind::Entity(record)) if pattern.name == record.name => {
            pattern
                .arguments
                .iter()
                .zip(record.arguments.iter())
                .try_fold(bindings, |bindings, (pattern, record)| {
                    bind(pattern, record, binders, bindings)
                })
        }
        _ => None,
    }
}

/// Whether `written` names `binder` anywhere.
fn names(written: &WrittenType, binder: &TypeParameterName) -> bool {
    written.name.0 == binder.0
        || written
            .arguments
            .iter()
            .any(|argument| names(argument, binder))
}

impl Fields<'_> {
    /// The field of the declaration at `index` in the input.
    pub fn field(&self, index: usize) -> Option<&Field> {
        self.all.get(index)
    }

    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`. The arguments of `selection` are not read.
    pub fn resolve_selection(
        &self,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
        let name = selection.field.reference();
        let candidates = self
            .by_name
            .get(name)
            .ok_or_else(|| NonEmpty::new(SelectionError::UnknownField(name.clone())))?
            .iter()
            .filter_map(|index| {
                self.all
                    .get(index.dereference())
                    .map(|field| (index.dereference(), field))
            })
            .collect::<Vec<_>>();
        let (index, field, bindings) = candidates
            .iter()
            .find_map(|(index, field)| {
                bind(
                    field.parent.reference(),
                    record,
                    field.parent_type_parameters.as_slice(),
                    BTreeMap::new(),
                )
                .map(|bindings| (index.dereference(), field.dereference(), bindings))
            })
            .ok_or_else(|| {
                NonEmpty::new(SelectionError::ParentMismatch(
                    ParentMismatch {
                        field: name.clone(),
                        parents: candidates
                            .iter()
                            .map(|(_, field)| field.parent.clone())
                            .collect(),
                        record: record.clone(),
                    }
                    .boxed(),
                ))
            })?;
        if selection.type_arguments.len() != field.type_parameters.len() {
            return NonEmpty::new(SelectionError::TypeArgumentCount(
                TypeArgumentCountMismatch {
                    field: name.clone(),
                    expected: field.type_parameters.len(),
                    written: selection.type_arguments.len(),
                },
            ))
            .wrap_err();
        }
        let own_type_arguments = all_ok(selection.type_arguments.iter().enumerate().map(
            |(type_argument, written)| {
                self.declarations
                    .resolve_type(scope, written)
                    .map_err(|errors| {
                        errors.map(|error| {
                            SelectionError::TypeArgument(TypeArgumentError {
                                type_argument,
                                error,
                            })
                        })
                    })
            },
        ))?;
        let substitution = bindings
            .into_iter()
            .chain(
                field
                    .type_parameters
                    .iter()
                    .cloned()
                    .zip(own_type_arguments),
            )
            .collect::<BTreeMap<_, _>>();
        ResolvedSelection {
            field: index,
            type_arguments: field
                .parent_type_parameters
                .iter()
                .chain(field.type_parameters.iter())
                .map(|binder| {
                    IsoType::parameter(binder.clone()).substitute(substitution.reference())
                })
                .collect(),
            parameters: field
                .parameters
                .iter()
                .map(|parameter| Parameter {
                    name: parameter.name.clone(),
                    type_: parameter.type_.substitute(substitution.reference()),
                })
                .collect(),
            record: field
                .to
                .as_ref()
                .map(|to| to.substitute(substitution.reference())),
        }
        .wrap_ok()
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
        Scope {
            type_parameters: self
                .parent_type_parameters
                .iter()
                .chain(self.type_parameters.iter())
                .cloned()
                .collect(),
            variables: self
                .parameters
                .iter()
                .map(|parameter| (parameter.name.clone(), parameter.type_.clone()))
                .collect(),
        }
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

/// `` `Page<Number>` ``, or `` `Page<Number>` and `Option<T>` ``.
fn parents_text(parents: &[IsoType]) -> String {
    let quoted = parents
        .iter()
        .map(|parent| format!("`{parent}`"))
        .collect::<Vec<_>>();
    match quoted.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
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
