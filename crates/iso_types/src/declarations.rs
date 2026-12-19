use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use nonempty::NonEmpty;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};

use crate::iso_type::TypeKind;
use crate::{
    DeclarationBody, EntityDeclaration, EntityName, EntityType, IsoType, PayloadDeclaration,
    RecordKey, Scope, TypeParameterName, VariantName, WrittenType,
};

/// The built-in types that are not enums.
const BUILT_IN_TYPES: [&str; 4] = ["String", "Boolean", "Number", "Array"];

/// A set of entity declarations in which every name is declared once and
/// every written type resolves. It holds the built-in enums `Option`,
/// `Result` and `Never` with the declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations(pub(crate) BTreeMap<EntityName, Entity>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub(crate) type_parameters: Vec<TypeParameterName>,
    pub(crate) shape: Shape,
}

impl Entity {
    pub fn type_parameters(&self) -> &[TypeParameterName] {
        self.type_parameters.as_slice()
    }

    pub fn shape(&self) -> &Shape {
        self.shape.reference()
    }
}

/// The types in a shape may be the entity's type parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Opaque,
    Payload(Payload),
    /// Each variant in declaration order, and the type of its payload when
    /// it has one.
    Enum(IndexMap<VariantName, Option<IsoType>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Wrapper(IsoType),
    /// Each key in declaration order.
    Record(IndexMap<RecordKey, IsoType>),
}

/// `declarations` with the built-in enums, or every error of every
/// declaration.
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
) -> Result<Declarations, NonEmpty<DeclarationError>> {
    let built_in_enums = built_in_enums();
    let mut declared = BTreeSet::new();
    let name_problems = declarations
        .iter()
        .enumerate()
        .filter_map(|(index, declaration)| {
            if is_built_in(declaration.name.reference()) {
                (index, DeclarationProblem::ReservedName).wrap_some()
            } else if insert_into_set_if_unique(&mut declared, declaration.name.reference())
                .is_err()
            {
                (index, DeclarationProblem::Redeclared).wrap_some()
            } else {
                None
            }
        })
        .collect::<BTreeMap<_, _>>();
    let named = declarations
        .iter()
        .enumerate()
        .filter(|(index, _)| !name_problems.contains_key(index))
        .collect::<Vec<_>>();
    let arities =
        built_in_enums
            .iter()
            .map(|(name, entity)| (name.clone(), entity.type_parameters.len()))
            .chain(named.iter().map(|(_, declaration)| {
                (declaration.name.clone(), declaration.type_parameters.len())
            }))
            .collect::<BTreeMap<_, _>>();
    let arity = |name: &EntityName| arities.get(name).copied();
    let mut errors = name_problems
        .into_iter()
        .map(|(declaration, problem)| DeclarationError {
            declaration,
            problem,
        })
        .collect::<Vec<_>>();
    let entities = named
        .into_iter()
        .filter_map(|(index, declaration)| {
            validate_declaration(arity.reference(), declaration)
                .map(|entity| (declaration.name.clone(), entity))
                .map_err(|problems| {
                    errors.extend(problems.into_iter().map(|problem| DeclarationError {
                        declaration: index,
                        problem,
                    }))
                })
                .ok()
        })
        .collect::<Vec<_>>();
    errors.sort_by_key(|error| error.declaration);
    match NonEmpty::from_vec(errors) {
        Some(errors) => errors.wrap_err(),
        None => Declarations(built_in_enums.into_iter().chain(entities).collect()).wrap_ok(),
    }
}

fn is_built_in(name: &EntityName) -> bool {
    BUILT_IN_TYPES.contains(&name.0.as_str())
        || matches!(name.0.as_str(), "Option" | "Result" | "Never")
}

/// Whether `parameter` has the name of a built-in type or of an entity.
pub(crate) fn has_the_name_of_a_type(
    arity: &impl Fn(&EntityName) -> Option<usize>,
    parameter: &TypeParameterName,
) -> bool {
    let name = EntityName(parameter.0.clone());
    is_built_in(name.reference()) || arity(name.reference()).is_some()
}

/// `enum Option<T> { Some(T), None }`, `enum Result<T, E> { Ok(T), Err(E) }`
/// and `enum Never {}`.
fn built_in_enums() -> BTreeMap<EntityName, Entity> {
    let parameter = |name: &str| TypeParameterName(name.to_string());
    let enumeration = |type_parameters: &[&str], variants: &[(&str, Option<&str>)]| Entity {
        type_parameters: type_parameters.iter().map(|name| parameter(name)).collect(),
        shape: Shape::Enum(
            variants
                .iter()
                .map(|(name, payload)| {
                    (
                        VariantName(name.to_string()),
                        payload.map(|payload| IsoType::parameter(parameter(payload))),
                    )
                })
                .collect(),
        ),
    };
    BTreeMap::from([
        (
            EntityName("Option".to_string()),
            enumeration(&["T"], &[("Some", "T".wrap_some()), ("None", None)]),
        ),
        (
            EntityName("Result".to_string()),
            enumeration(
                &["T", "E"],
                &[("Ok", "T".wrap_some()), ("Err", "E".wrap_some())],
            ),
        ),
        (EntityName("Never".to_string()), enumeration(&[], &[])),
    ])
}

/// The entity that `declaration` declares, or each problem of it.
fn validate_declaration(
    arity: &impl Fn(&EntityName) -> Option<usize>,
    declaration: &EntityDeclaration,
) -> Result<Entity, NonEmpty<DeclarationProblem>> {
    let type_parameters = declaration.type_parameters.as_slice();
    let scope = type_parameters.iter().cloned().collect::<BTreeSet<_>>();
    let resolve = |position: TypePosition, written: &WrittenType| {
        resolve_written(arity, scope.reference(), written).map_err(|errors| {
            errors.map(|error| {
                DeclarationProblem::Type(
                    DeclaredTypeError {
                        position: position.clone(),
                        error,
                    }
                    .boxed(),
                )
            })
        })
    };
    let mut problems = repeated(type_parameters.iter())
        .map(DeclarationProblem::DuplicateTypeParameter)
        .chain(
            type_parameters
                .iter()
                .filter(|parameter| has_the_name_of_a_type(arity, parameter))
                .cloned()
                .map(DeclarationProblem::ShadowingTypeParameter),
        )
        .collect::<Vec<_>>();
    let shape = match declaration.body.reference() {
        DeclarationBody::Opaque => Shape::Opaque.wrap_ok(),
        DeclarationBody::Payload(PayloadDeclaration::Wrapper(written)) => {
            resolve(TypePosition::Wrapped(PayloadPosition::Entity), written)
                .map(|payload| Shape::Payload(Payload::Wrapper(payload)))
        }
        DeclarationBody::Payload(PayloadDeclaration::Record(entries)) => {
            problems.extend(
                repeated(entries.iter().map(|entry| entry.key.reference()))
                    .map(DeclarationProblem::DuplicateKey)
                    .chain(
                        entries
                            .iter()
                            .filter(|entry| entry.key.0 == "kind")
                            .map(|_| DeclarationProblem::KindKey),
                    ),
            );
            all_ok(entries.iter().map(|entry| {
                resolve(
                    TypePosition::Key(entry.key.clone()),
                    entry.type_.reference(),
                )
                .map(|type_| (entry.key.clone(), type_))
            }))
            .map(|keys| Shape::Payload(Payload::Record(keys.into_iter().collect())))
        }
        DeclarationBody::Enum(variants) => {
            problems.extend(
                repeated(variants.iter().map(|variant| variant.name.reference()))
                    .map(DeclarationProblem::DuplicateVariant),
            );
            all_ok(variants.iter().map(|variant| {
                match variant.payload.reference() {
                    Some(written) => resolve(
                        TypePosition::Wrapped(PayloadPosition::Variant(variant.name.clone())),
                        written,
                    )
                    .map(|payload| (variant.name.clone(), payload.wrap_some())),
                    None => (variant.name.clone(), None).wrap_ok(),
                }
            }))
            .map(|variants| Shape::Enum(variants.into_iter().collect()))
        }
    };
    match (shape, NonEmpty::from_vec(problems)) {
        (Ok(shape), None) => Entity {
            type_parameters: type_parameters.to_vec(),
            shape,
        }
        .wrap_ok(),
        (Ok(_), Some(problems)) => problems.wrap_err(),
        (Err(errors), None) => errors.wrap_err(),
        (Err(errors), Some(mut problems)) => {
            problems.extend(errors);
            problems.wrap_err()
        }
    }
}

/// Each item that equals an earlier item, in order.
pub(crate) fn repeated<'a, T: Ord + Clone + 'a>(
    items: impl Iterator<Item = &'a T>,
) -> impl Iterator<Item = T> {
    let mut seen = BTreeSet::new();
    items.filter_map(move |item| {
        insert_into_set_if_unique(&mut seen, item)
            .err()
            .map(|DuplicateKey(item)| item.clone())
    })
}

/// Every success of `results`, or every error.
pub(crate) fn all_ok<T, E>(
    results: impl Iterator<Item = Result<T, NonEmpty<E>>>,
) -> Result<Vec<T>, NonEmpty<E>> {
    results.fold(Vec::new().wrap_ok(), |all, result| match (all, result) {
        (Ok(mut items), Ok(item)) => {
            items.push(item);
            items.wrap_ok()
        }
        (Ok(_), Err(errors)) | (Err(errors), Ok(_)) => errors.wrap_err(),
        (Err(mut errors), Err(more)) => {
            errors.extend(more);
            errors.wrap_err()
        }
    })
}

/// Both successes, or every error of both.
pub(crate) fn both<A, B, E>(
    first: Result<A, NonEmpty<E>>,
    second: Result<B, NonEmpty<E>>,
) -> Result<(A, B), NonEmpty<E>> {
    match (first, second) {
        (Ok(first), Ok(second)) => (first, second).wrap_ok(),
        (Err(errors), Ok(_)) | (Ok(_), Err(errors)) => errors.wrap_err(),
        (Err(mut errors), Err(more)) => {
            errors.extend(more);
            errors.wrap_err()
        }
    }
}

/// The first part of a written type: the type that its name refers to,
/// before its type arguments are applied.
enum Head {
    String,
    Boolean,
    Number,
    Array,
    /// An entity and the number of type arguments that it takes.
    Entity(usize),
    Parameter,
}

/// `written` with each name resolved to a type parameter of
/// `type_parameters`, to a built-in type or to an entity that `arity`
/// knows, in that order.
pub(crate) fn resolve_written(
    arity: &impl Fn(&EntityName) -> Option<usize>,
    type_parameters: &BTreeSet<TypeParameterName>,
    written: &WrittenType,
) -> Result<IsoType, NonEmpty<TypeError>> {
    let name = written.name.reference();
    let head = if type_parameters.contains(TypeParameterName(name.0.clone()).reference()) {
        Head::Parameter.wrap_ok()
    } else {
        match name.0.as_str() {
            "String" => Head::String.wrap_ok(),
            "Boolean" => Head::Boolean.wrap_ok(),
            "Number" => Head::Number.wrap_ok(),
            "Array" => Head::Array.wrap_ok(),
            _ => arity(name)
                .map(Head::Entity)
                .ok_or_else(|| TypeProblem::UnknownName(name.clone())),
        }
    };
    let arguments = all_ok(
        written
            .arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                resolve_written(arity, type_parameters, argument).map_err(|errors| {
                    errors.map(|mut error| {
                        error.path.insert(0, index);
                        error
                    })
                })
            }),
    );
    let at_name = |problem| TypeError {
        path: Vec::new(),
        problem,
    };
    match (head, arguments) {
        (Ok(head), Ok(arguments)) => {
            apply(head, name, arguments).map_err(|problem| NonEmpty::new(at_name(problem)))
        }
        (Ok(_), Err(errors)) => errors.wrap_err(),
        (Err(problem), Ok(_)) => NonEmpty::new(at_name(problem)).wrap_err(),
        (Err(problem), Err(errors)) => NonEmpty {
            head: at_name(problem),
            tail: errors.to(),
        }
        .wrap_err(),
    }
}

/// The type that `head` names applied to `arguments`.
fn apply(head: Head, name: &EntityName, arguments: Vec<IsoType>) -> Result<IsoType, TypeProblem> {
    let written = arguments.len();
    let count = |expected| {
        TypeProblem::ArgumentCount(ArgumentCountMismatch {
            name: name.clone(),
            expected,
            written,
        })
    };
    let without_arguments = |kind: TypeKind| {
        if written == 0 {
            IsoType(kind).wrap_ok()
        } else {
            count(0).wrap_err()
        }
    };
    match head {
        Head::String => without_arguments(TypeKind::String),
        Head::Boolean => without_arguments(TypeKind::Boolean),
        Head::Number => without_arguments(TypeKind::Number),
        Head::Parameter => {
            without_arguments(TypeKind::Parameter(TypeParameterName(name.0.clone())))
        }
        Head::Array => <[IsoType; 1]>::try_from(arguments)
            .map(|[item]| IsoType(TypeKind::Array(item.boxed())))
            .map_err(|_| count(1)),
        Head::Entity(expected) if expected == written => {
            IsoType::entity(name.clone(), arguments).wrap_ok()
        }
        Head::Entity(expected) => count(expected).wrap_err(),
    }
}

impl Declarations {
    /// `written` with each name resolved to a type parameter of `scope`, to
    /// a built-in type or to an entity of `self`, in that order.
    pub fn resolve_type(
        &self,
        scope: &Scope,
        written: &WrittenType,
    ) -> Result<IsoType, NonEmpty<TypeError>> {
        resolve_written(
            self.arity().reference(),
            scope.type_parameters.reference(),
            written,
        )
    }

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare, a built-in type other than an enum included.
    pub fn entity(&self, name: &EntityName) -> Option<&Entity> {
        self.0.get(name)
    }

    /// The shape of the entity that `entity` names, with its type parameters
    /// replaced by the type arguments of `entity`. `None` for an entity that
    /// `self` does not declare.
    pub fn applied_shape(&self, entity: &EntityType) -> Option<Shape> {
        let declared = self.entity(entity.name())?;
        let substitution = declared
            .type_parameters
            .iter()
            .cloned()
            .zip(entity.arguments().iter().cloned())
            .collect::<BTreeMap<_, _>>();
        let substitute = |type_: &IsoType| type_.substitute(substitution.reference());
        match declared.shape.reference() {
            Shape::Opaque => Shape::Opaque,
            Shape::Payload(Payload::Wrapper(payload)) => {
                Shape::Payload(Payload::Wrapper(substitute(payload)))
            }
            Shape::Payload(Payload::Record(keys)) => Shape::Payload(Payload::Record(
                keys.iter()
                    .map(|(key, type_)| (key.clone(), substitute(type_)))
                    .collect(),
            )),
            Shape::Enum(variants) => Shape::Enum(
                variants
                    .iter()
                    .map(|(variant, payload)| (variant.clone(), payload.as_ref().map(substitute)))
                    .collect(),
            ),
        }
        .wrap_some()
    }

    /// Whether `name` is the name of a built-in type or of an entity.
    pub(crate) fn names_a_type(&self, name: &EntityName) -> bool {
        BUILT_IN_TYPES.contains(&name.0.as_str()) || self.0.contains_key(name)
    }

    pub(crate) fn arity(&self) -> impl Fn(&EntityName) -> Option<usize> {
        |name| self.0.get(name).map(|entity| entity.type_parameters.len())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct DeclarationError {
    /// The index of the declaration in the input.
    pub declaration: usize,
    pub problem: DeclarationProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclarationProblem {
    #[error(
        "This name is a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or `Never`) and cannot be declared."
    )]
    ReservedName,
    #[error("An earlier declaration declares this name.")]
    Redeclared,
    #[error(
        "The type parameter `{0}` has the name of a type, so the name would refer to two types."
    )]
    ShadowingTypeParameter(TypeParameterName),
    #[error("This declaration declares the type parameter `{0}` more than once.")]
    DuplicateTypeParameter(TypeParameterName),
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateKey(RecordKey),
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
    #[error("This enum declares the variant `{0}` more than once.")]
    DuplicateVariant(VariantName),
    #[error("{0}")]
    Type(Box<DeclaredTypeError>),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{error}")]
pub struct DeclaredTypeError {
    pub position: TypePosition,
    pub error: TypeError,
}

/// The written type of a declaration that has the error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypePosition {
    /// The type of a wrapper's payload.
    Wrapped(PayloadPosition),
    /// The type of a key of a record.
    Key(RecordKey),
}

/// The entity itself, or one variant of an enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayloadPosition {
    Entity,
    Variant(VariantName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct TypeError {
    /// The index of each type argument from the written type to the name
    /// that has the error. Empty for the outermost name.
    pub path: Vec<usize>,
    pub problem: TypeProblem,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeProblem {
    #[error("No type is named `{0}`.")]
    UnknownName(EntityName),
    #[error("{0}")]
    ArgumentCount(ArgumentCountMismatch),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("`{name}` takes {expected} type arguments, and this type writes {written}.")]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}
