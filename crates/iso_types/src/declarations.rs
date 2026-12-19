use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use nonempty::NonEmpty;
use prelude::Postfix;

use crate::iso_type::TypeKind;
use crate::{
    DeclarationBody, EntityDeclaration, EntityName, EntityType, IsoType, PayloadDeclaration,
    RecordKey, Scope, TypeParameterName, VariantName, WrittenType,
};

/// The entities whose declarations have no error, with the built-in enums
/// `Option`, `Result` and `Never`, and the name of each declaration that
/// has an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations {
    pub(crate) valid: BTreeMap<EntityName, Entity>,
    pub(crate) invalid: BTreeSet<EntityName>,
}

/// The declarations without an error, and every error in declaration order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedDeclarations {
    pub declarations: Declarations,
    pub errors: Vec<DeclarationError>,
}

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

/// `declarations` with the built-in enums, and every error of every
/// declaration. The first declaration of a name is validated, and each
/// later one has `Redeclared`. `invalid_names` are the names whose first
/// declaration has a parse error: a declaration of `declarations` with one
/// of those names has `Redeclared`, and a type that names one has
/// `InvalidDeclaration`, as a type that names a declaration with an error.
/// An invalid name that is a built-in type has no effect.
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
    invalid_names: &[EntityName],
) -> ValidatedDeclarations {
    let built_in_enums = built_in_enums();
    let invalid_names = invalid_names.iter().filter(|name| !is_built_in(name));
    let mut declared = invalid_names.clone().collect::<BTreeSet<_>>();
    let name_problems = declarations
        .iter()
        .enumerate()
        .filter_map(|(index, declaration)| {
            if is_built_in(declaration.name.reference()) {
                (index, DeclarationProblem::ReservedName).wrap_some()
            } else if !declared.insert(declaration.name.reference()) {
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
    let mut invalid = invalid_names.cloned().collect::<BTreeSet<_>>();
    let mut errors = name_problems
        .into_iter()
        .map(|(declaration, problem)| DeclarationError {
            declaration,
            problem,
        })
        .collect::<Vec<_>>();
    let mut pending = named;
    let entities = loop {
        let lookup = |name: &EntityName| {
            if invalid.contains(name) {
                Declared::Invalid.wrap_some()
            } else {
                arities.get(name).copied().map(Declared::Valid)
            }
        };
        let (valid, failed) = pending.iter().fold(
            (Vec::new(), Vec::new()),
            |(mut valid, mut failed), (index, declaration)| {
                match validate_declaration(lookup.reference(), declaration) {
                    Ok(entity) => {
                        valid.push((index.dereference(), declaration.dereference(), entity))
                    }
                    Err(problems) => {
                        failed.push((index.dereference(), declaration.dereference(), problems))
                    }
                }
                (valid, failed)
            },
        );
        if failed.is_empty() {
            break valid
                .into_iter()
                .map(|(_, declaration, entity)| (declaration.name.clone(), entity))
                .collect::<Vec<_>>();
        }
        invalid.extend(
            failed
                .iter()
                .map(|(_, declaration, _)| declaration.name.clone()),
        );
        errors.extend(failed.into_iter().flat_map(|(index, _, problems)| {
            problems.into_iter().map(move |problem| DeclarationError {
                declaration: index,
                problem,
            })
        }));
        pending = valid
            .into_iter()
            .map(|(index, declaration, _)| (index, declaration))
            .collect();
    };
    errors.sort_by_key(|error| error.declaration);
    ValidatedDeclarations {
        declarations: Declarations {
            valid: built_in_enums.into_iter().chain(entities).collect(),
            invalid,
        },
        errors,
    }
}

/// Whether `name` is a built-in type: `String`, `Boolean`, `Number`,
/// `Array`, `Option`, `Result` or `Never`.
pub fn is_built_in(name: &EntityName) -> bool {
    primitive(name).is_some() || built_in_enums().contains_key(name)
}

/// What a name that is not a built-in type or a type parameter refers to.
#[derive(Clone, Copy)]
pub(crate) enum Declared {
    /// An entity without an error, with the number of type arguments that it
    /// takes.
    Valid(usize),
    /// A declaration that has an error.
    Invalid,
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
    lookup: &impl Fn(&EntityName) -> Option<Declared>,
    declaration: &EntityDeclaration,
) -> Result<Entity, NonEmpty<DeclarationProblem>> {
    let type_parameters = declaration.type_parameters.as_slice();
    let scope = type_parameters.iter().cloned().collect::<BTreeSet<_>>();
    let resolve = |position: TypePosition, written: &WrittenType| {
        resolve_written(lookup, scope.reference(), written).map_err(|errors| {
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
            distinct(type_parameters.iter())
                .filter(|parameter| names_a_type(lookup, parameter))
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
                            .any(|entry| entry.key.0 == "kind")
                            .to_option()
                            .map(|()| DeclarationProblem::KindKey),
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
    both(no_problems(problems), shape).map(|((), shape)| Entity {
        type_parameters: type_parameters.to_vec(),
        shape,
    })
}

/// `Ok` when `problems` is empty, and every problem otherwise.
pub(crate) fn no_problems<E>(problems: Vec<E>) -> Result<(), NonEmpty<E>> {
    match NonEmpty::from_vec(problems) {
        Some(problems) => problems.wrap_err(),
        None => ().wrap_ok(),
    }
}

/// Each item that equals an earlier item, once, in the order of its second
/// occurrence.
pub(crate) fn repeated<'a, T: Ord + Clone + 'a>(
    items: impl Iterator<Item = &'a T>,
) -> impl Iterator<Item = T> {
    let mut seen = BTreeSet::new();
    let mut reported = BTreeSet::new();
    items.filter_map(move |item| {
        (!seen.insert(item) && reported.insert(item))
            .to_option()
            .map(|()| item.clone())
    })
}

/// Each item that equals no earlier item, in order.
pub(crate) fn distinct<'a, T: Ord + 'a>(
    items: impl Iterator<Item = &'a T>,
) -> impl Iterator<Item = &'a T> {
    let mut seen = BTreeSet::new();
    items.filter(move |item| seen.insert(item.dereference()))
}

/// Every success of `results`, or every error.
pub(crate) fn all_ok<T, E>(
    results: impl Iterator<Item = Result<T, NonEmpty<E>>>,
) -> Result<Vec<T>, NonEmpty<E>> {
    results.fold(Vec::new().wrap_ok(), |all, result| {
        both(all, result).map(|(mut items, item)| {
            items.push(item);
            items
        })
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

/// The type that a name refers to, before its type arguments are applied.
#[derive(Clone, Copy)]
pub(crate) enum Head {
    String,
    Boolean,
    Number,
    Array,
    /// An entity and the number of type arguments that it takes.
    Entity(usize),
    Parameter,
}

/// The built-in type `name` other than an enum.
fn primitive(name: &EntityName) -> Option<Head> {
    match name.0.as_str() {
        "String" => Head::String.wrap_some(),
        "Boolean" => Head::Boolean.wrap_some(),
        "Number" => Head::Number.wrap_some(),
        "Array" => Head::Array.wrap_some(),
        _ => None,
    }
}

/// What `name` refers to: a type parameter of `type_parameters`, a built-in
/// type or a declaration that `lookup` knows, in that order.
pub(crate) fn head(
    lookup: &impl Fn(&EntityName) -> Option<Declared>,
    type_parameters: &BTreeSet<TypeParameterName>,
    name: &EntityName,
) -> Result<Head, TypeProblem> {
    if type_parameters.contains(TypeParameterName(name.0.clone()).reference()) {
        return Head::Parameter.wrap_ok();
    }
    if let Some(head) = primitive(name) {
        return head.wrap_ok();
    }
    match lookup(name) {
        Some(Declared::Valid(arity)) => Head::Entity(arity).wrap_ok(),
        Some(Declared::Invalid) => TypeProblem::InvalidDeclaration(name.clone()).wrap_err(),
        None => TypeProblem::UnknownName(name.clone()).wrap_err(),
    }
}

/// Whether `parameter` has the name of a built-in type or of a declaration.
pub(crate) fn names_a_type(
    lookup: &impl Fn(&EntityName) -> Option<Declared>,
    parameter: &TypeParameterName,
) -> bool {
    let name = EntityName(parameter.0.clone());
    primitive(name.reference()).is_some() || lookup(name.reference()).is_some()
}

/// `written` with each name resolved by `head`.
pub(crate) fn resolve_written(
    lookup: &impl Fn(&EntityName) -> Option<Declared>,
    type_parameters: &BTreeSet<TypeParameterName>,
    written: &WrittenType,
) -> Result<IsoType, NonEmpty<TypeError>> {
    let name = written.name.reference();
    let at_name = |problem| {
        NonEmpty::new(TypeError {
            path: Vec::new(),
            problem,
        })
    };
    let head = head(lookup, type_parameters, name).map_err(at_name);
    let arguments = all_ok(
        written
            .arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                resolve_written(lookup, type_parameters, argument).map_err(|errors| {
                    errors.map(|mut error| {
                        error.path.insert(0, index);
                        error
                    })
                })
            }),
    );
    let (head, arguments) = both(head, arguments)?;
    apply(head, name, arguments).map_err(|mismatch| at_name(TypeProblem::ArgumentCount(mismatch)))
}

/// The type that `head`, the head of `name`, gives applied to `arguments`.
fn apply(
    head: Head,
    name: &EntityName,
    arguments: Vec<IsoType>,
) -> Result<IsoType, ArgumentCountMismatch> {
    let written = arguments.len();
    let count = |expected| ArgumentCountMismatch {
        name: name.clone(),
        expected,
        written,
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
            self.lookup().reference(),
            scope.type_parameters.reference(),
            written,
        )
    }

    /// The name of each entity without an error, the built-in enums
    /// included, in name order.
    pub fn names(&self) -> impl Iterator<Item = &EntityName> {
        self.valid.keys()
    }

    /// The entity named `name`. `None` for a name that `self` does not
    /// declare without an error, a built-in type other than an enum
    /// included.
    pub fn entity(&self, name: &EntityName) -> Option<&Entity> {
        self.valid.get(name)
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

    pub(crate) fn lookup(&self) -> impl Fn(&EntityName) -> Option<Declared> {
        |name| {
            if self.invalid.contains(name) {
                Declared::Invalid.wrap_some()
            } else {
                self.valid
                    .get(name)
                    .map(|entity| Declared::Valid(entity.type_parameters.len()))
            }
        }
    }
}

/// `1 {noun}`, or `{count} {noun}s` for another count.
pub(crate) fn counted(count: usize, noun: &str) -> String {
    match count {
        1 => format!("1 {noun}"),
        count => format!("{count} {noun}s"),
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
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{name}` takes {}, and this type writes {written}.",
    counted(*expected, "type argument")
)]
pub struct ArgumentCountMismatch {
    pub name: EntityName,
    pub expected: usize,
    pub written: usize,
}
