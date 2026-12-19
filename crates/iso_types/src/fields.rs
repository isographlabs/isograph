use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use nonempty::NonEmpty;
use prelude::Postfix;

use crate::declarations::{
    Declared, all_ok, both, counted, distinct, names_a_type, no_problems, repeated, resolve_written,
};
use crate::iso_type::TypeKind;
use crate::{
    Declarations, EntityName, FieldDeclaration, FieldName, IsoType, Scope, Selection, TypeError,
    TypeParameterName, Value, ValueError, VariableName, WrittenType,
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
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
        invalid_names: &[FieldName],
    ) -> ValidatedFields {
        let lookup = self.lookup();
        let mut errors = Vec::new();
        let validated = fields
            .iter()
            .enumerate()
            .filter_map(|(index, field)| {
                validate_field(lookup.reference(), field)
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
        let mut accepted = without_overlaps(validated, &mut errors)
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        errors.sort_by_key(|error| error.field);
        let by_name = accepted.iter().fold(
            BTreeMap::<FieldName, Vec<usize>>::new(),
            |mut by_name, (index, field)| {
                by_name
                    .entry(field.name.clone())
                    .or_default()
                    .push(index.dereference());
                by_name
            },
        );
        let invalid = fields
            .iter()
            .enumerate()
            .filter(|(index, _)| !accepted.contains_key(index))
            .map(|(_, field)| field.name.clone())
            .chain(invalid_names.iter().cloned())
            .collect();
        let all = (0..fields.len())
            .map(|index| accepted.remove(index.reference()))
            .collect();
        ValidatedFields {
            fields: Fields {
                all,
                by_name,
                invalid,
            },
            errors,
        }
    }
}

/// The field that `field` declares, or each problem of it.
fn validate_field(
    lookup: &impl Fn(&EntityName) -> Option<Declared>,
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
            distinct(binders)
                .filter(|binder| names_a_type(lookup, binder))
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
    let parent = resolve_written(lookup, parent_scope.reference(), field.parent.reference())
        .map_err(type_problem(FieldTypePosition::Parent));
    let parameters = all_ok(field.parameters.iter().map(|parameter| {
        resolve_written(lookup, scope.reference(), parameter.type_.reference())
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
            resolve_written(lookup, scope.reference(), to)
                .map_err(type_problem(FieldTypePosition::To))
        })
        .transpose();
    both(no_problems(problems), both(both(parent, parameters), to)).map(
        |((), ((parent, parameters), to))| Field {
            parent_type_parameters: field.parent_type_parameters.clone(),
            parent,
            name: field.name.clone(),
            type_parameters: field.type_parameters.clone(),
            parameters,
            to,
        },
    )
}

/// Whether `written` names `binder` anywhere.
fn names(written: &WrittenType, binder: &TypeParameterName) -> bool {
    written.name.0 == binder.0
        || written
            .arguments
            .iter()
            .any(|argument| names(argument, binder))
}

/// The fields of `fields` whose parent overlaps the parent of no earlier
/// field of their name in the result, in order. Each field is with the
/// index of its declaration. Pushes the error of each other field to
/// `errors`.
fn without_overlaps(
    fields: Vec<(usize, Field)>,
    errors: &mut Vec<FieldError>,
) -> Vec<(usize, Field)> {
    fields
        .into_iter()
        .fold(Vec::new(), |mut accepted, (index, field)| {
            let before = errors.len();
            errors.extend(
                accepted
                    .iter()
                    .filter(|(_, earlier)| earlier.name == field.name)
                    .filter_map(|(earlier_index, earlier)| {
                        common_record(earlier, field.reference()).map(|record| FieldError {
                            field: index,
                            problem: FieldProblem::Overlap(FieldOverlap {
                                other: earlier_index.dereference(),
                                record,
                            }),
                        })
                    }),
            );
            if errors.len() == before {
                accepted.push((index, field));
            }
            accepted
        })
}

/// The most general record type that both parents match, with the parent
/// type parameters of `second` renamed apart from those of `first`. `None`
/// when no record type matches both.
fn common_record(first: &Field, second: &Field) -> Option<IsoType> {
    let suffix = "'".repeat(
        1 + first
            .parent_type_parameters
            .iter()
            .map(|binder| binder.0.len() - binder.0.trim_end_matches('\'').len())
            .max()
            .unwrap_or_default(),
    );
    let renaming = second
        .parent_type_parameters
        .iter()
        .map(|binder| {
            (
                binder.clone(),
                IsoType::parameter(TypeParameterName(format!("{}{suffix}", binder.0))),
            )
        })
        .collect::<BTreeMap<_, _>>();
    unify(
        first.parent.reference(),
        second.parent.substitute(renaming.reference()).reference(),
        BTreeMap::new(),
    )
    .map(|unifier| applied(first.parent.reference(), unifier.reference()))
}

/// `unifier` extended so that `first` and `second` become equal, where each
/// type parameter may stand for any type. A type parameter of `second` binds
/// to a type parameter of `first`. `None` when no extension does.
fn unify(
    first: &IsoType,
    second: &IsoType,
    unifier: BTreeMap<TypeParameterName, IsoType>,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let first = bound(first, unifier.reference());
    let second = bound(second, unifier.reference());
    match (first.kind(), second.kind()) {
        (TypeKind::Parameter(first), TypeKind::Parameter(second)) if first == second => {
            unifier.wrap_some()
        }
        (_, TypeKind::Parameter(variable)) => bind_variable(variable, first.reference(), unifier),
        (TypeKind::Parameter(variable), _) => bind_variable(variable, second.reference(), unifier),
        (TypeKind::String, TypeKind::String)
        | (TypeKind::Number, TypeKind::Number)
        | (TypeKind::Boolean, TypeKind::Boolean) => unifier.wrap_some(),
        (TypeKind::Array(first), TypeKind::Array(second)) => unify(first, second, unifier),
        (TypeKind::Entity(first), TypeKind::Entity(second)) if first.name == second.name => first
            .arguments
            .iter()
            .zip(second.arguments.iter())
            .try_fold(unifier, |unifier, (first, second)| {
                unify(first, second, unifier)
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
    if occurs(type_.reference(), variable) {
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

/// Whether the type parameter `variable` occurs in `type_`.
fn occurs(type_: &IsoType, variable: &TypeParameterName) -> bool {
    match type_.kind() {
        TypeKind::String | TypeKind::Number | TypeKind::Boolean => false,
        TypeKind::Array(item) => occurs(item, variable),
        TypeKind::Entity(entity) => entity
            .arguments
            .iter()
            .any(|argument| occurs(argument, variable)),
        TypeKind::Parameter(name) => name == variable,
    }
}

impl Fields {
    /// The field of the declaration at `index` in the input. `None` when
    /// that declaration has an error.
    pub fn field(&self, index: usize) -> Option<&Field> {
        self.all.get(index)?.as_ref()
    }

    /// The field that `selection` selects on a record of type `record`, with
    /// its type arguments, its parameters and the type of the record under
    /// it. `scope` is the scope of the field whose selection set holds
    /// `selection`, and `declarations` resolve its type arguments. The
    /// arguments of `selection` are not read.
    pub fn resolve_selection(
        &self,
        declarations: &Declarations,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
        let name = selection.field.reference();
        let invalid = || NonEmpty::new(SelectionError::InvalidField(name.clone()));
        let candidates = self
            .by_name
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|index| {
                self.field(index.dereference())
                    .map(|field| (index.dereference(), field))
            })
            .collect::<Vec<_>>();
        let Some(candidates) = NonEmpty::from_vec(candidates) else {
            if self.invalid.contains(name) {
                return invalid().wrap_err();
            }
            return NonEmpty::new(SelectionError::UnknownField(name.clone())).wrap_err();
        };
        let matched = candidates.iter().find_map(|(index, field)| {
            bind(field.parent.reference(), record, BTreeMap::new())
                .map(|bindings| (index.dereference(), field.dereference(), bindings))
        });
        let (index, field, bindings) = matched.ok_or_else(|| {
            if self.invalid.contains(name) {
                return invalid();
            }
            NonEmpty::new(SelectionError::ParentMismatch(
                ParentMismatch {
                    field: name.clone(),
                    parents: candidates.map(|(_, field)| field.parent.clone()),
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
                declarations.resolve_type(scope, written).map_err(|errors| {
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

/// `bindings` with each type parameter of `pattern`, a parent, bound to the
/// part of `record` at its position, or `None` when `record` does not match
/// `pattern`. A type parameter that `pattern` repeats binds to equal types.
fn bind(
    pattern: &IsoType,
    record: &IsoType,
    mut bindings: BTreeMap<TypeParameterName, IsoType>,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    match (pattern.kind(), record.kind()) {
        (TypeKind::Parameter(binder), _) => {
            match bindings.entry(binder.clone()) {
                Entry::Occupied(bound) if bound.get() != record => return None,
                Entry::Occupied(_) => {}
                Entry::Vacant(slot) => {
                    slot.insert(record.clone());
                }
            }
            bindings.wrap_some()
        }
        (TypeKind::String, TypeKind::String)
        | (TypeKind::Number, TypeKind::Number)
        | (TypeKind::Boolean, TypeKind::Boolean) => bindings.wrap_some(),
        (TypeKind::Array(pattern), TypeKind::Array(record)) => bind(pattern, record, bindings),
        (TypeKind::Entity(pattern), TypeKind::Entity(record)) if pattern.name == record.name => {
            pattern
                .arguments
                .iter()
                .zip(record.arguments.iter())
                .try_fold(bindings, |bindings, (pattern, record)| {
                    bind(pattern, record, bindings)
                })
        }
        _ => None,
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
        parent_key(
            self.parent.reference(),
            self.parent_type_parameters.as_slice(),
        )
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

/// `type_` with each of `parent_type_parameters` replaced by the position of
/// its first occurrence in that list.
fn parent_key(type_: &IsoType, parent_type_parameters: &[TypeParameterName]) -> ParentKey {
    match type_.kind() {
        TypeKind::String => ParentKey::String,
        TypeKind::Number => ParentKey::Number,
        TypeKind::Boolean => ParentKey::Boolean,
        TypeKind::Array(item) => ParentKey::Array(parent_key(item, parent_type_parameters).boxed()),
        TypeKind::Entity(entity) => ParentKey::Entity(ParentKeyEntity {
            name: entity.name.clone(),
            arguments: entity
                .arguments
                .iter()
                .map(|argument| parent_key(argument, parent_type_parameters))
                .collect(),
        }),
        TypeKind::Parameter(name) => ParentKey::Position(
            parent_type_parameters
                .iter()
                .take_while(|binder| *binder != name)
                .count(),
        ),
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
        let (name, arguments) = match self {
            ParentKey::Position(_) => return ParentKeyKind::EveryType,
            ParentKey::String => ("String", [].as_slice()),
            ParentKey::Number => ("Number", [].as_slice()),
            ParentKey::Boolean => ("Boolean", [].as_slice()),
            ParentKey::Array(item) => ("Array", std::slice::from_ref(item.as_ref())),
            ParentKey::Entity(entity) => (entity.name.0.as_str(), entity.arguments.as_slice()),
        };
        let mut seen = BTreeSet::new();
        let general = arguments.iter().all(
            |argument| matches!(argument, ParentKey::Position(position) if seen.insert(position)),
        );
        if general {
            ParentKeyKind::General(name)
        } else {
            ParentKeyKind::Specific(SpecificParent { name, arguments })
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
