use std::collections::BTreeMap;
use std::fmt;

use indexmap::set::Slice;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{
    CELL, EntityName, OPTION, OpaqueBuiltIn, ROOT, SOURCE_POSITION, STRING, SelectableKey,
    TypeParameterName, UNIT,
};

/// A type everywhere except after `to`, such as the type of a parameter or of a
/// member.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::From, strum::Display)]
pub enum IsoType {
    /// An entity with its type arguments, such as `Option<User>`.
    #[strum(transparent)]
    Entity(EntityType),
    /// A type parameter in scope, such as `T`.
    #[strum(transparent)]
    Parameter(TypeParameterName),
}

/// The type after `to` of a field. It is also the type of a selection, because
/// the type arguments of the record can contain a `_`. `FieldType::from` takes
/// an `IsoType`. In a `FieldType<()>`, a `_` is `FieldType::Opaque(())`, and
/// the compiler finds out which `_` of which field it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::From, strum::Display)]
pub enum FieldType<TOpaque = OpaqueType> {
    /// An entity with its type arguments, such as `Option<User>` or
    /// `Option<_>`.
    #[strum(transparent)]
    #[from]
    Entity(EntityType<FieldType<TOpaque>>),
    /// A type parameter in scope, such as `T`.
    #[strum(transparent)]
    #[from]
    Parameter(TypeParameterName),
    /// `_`, a part whose type only TypeScript knows.
    #[strum(to_string = "_")]
    Opaque(TOpaque),
}

impl<TOpaque> From<IsoType> for FieldType<TOpaque> {
    fn from(type_: IsoType) -> Self {
        match type_ {
            IsoType::Entity(entity) => Self::Entity(entity.to()),
            IsoType::Parameter(name) => Self::Parameter(name),
        }
    }
}

/// One `_` in the type of one field. Its type is known to TypeScript, from the
/// function of that field.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OpaqueType {
    field: SelectableKey,
    index: usize,
    arguments: Vec<FieldType>,
}

impl OpaqueType {
    pub fn field(&self) -> SelectableKey {
        self.field
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn arguments(&self) -> &[FieldType] {
        self.arguments.as_slice()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
#[display(bound(TArgument: fmt::Display))]
pub struct EntityType<TArgument = IsoType> {
    name: EntityName,
    arguments: Vec<TArgument>,
}

impl<TOpaque> From<EntityType> for EntityType<FieldType<TOpaque>> {
    fn from(EntityType { name, arguments }: EntityType) -> Self {
        Self {
            name,
            arguments: arguments.into_iter().map(FieldType::from).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityHead {
    name: EntityName,
    arity: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Wrong number of type arguments: `{entity}` takes {declared}, and this type passes {passed}."
)]
pub struct TypeArgumentCountError {
    pub entity: EntityName,
    pub declared: usize,
    pub passed: usize,
}

impl EntityHead {
    pub fn new(name: EntityName, type_parameters: &Slice<TypeParameterName>) -> Self {
        Self {
            name,
            arity: type_parameters.len(),
        }
    }

    /// `arguments` has one result for each argument, so that an argument with
    /// an error counts too.
    pub fn apply<TArgument, E>(
        self,
        arguments: Vec<Result<TArgument, E>>,
    ) -> Result<Result<EntityType<TArgument>, E>, TypeArgumentCountError> {
        if self.arity != arguments.len() {
            return TypeArgumentCountError {
                entity: self.name,
                declared: self.arity,
                passed: arguments.len(),
            }
            .wrap_err();
        }
        arguments
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .map(|arguments| EntityType {
                name: self.name,
                arguments,
            })
            .wrap_ok()
    }
}

impl EntityType {
    pub fn declared(name: EntityName, type_parameters: &Slice<TypeParameterName>) -> Self {
        Self {
            name,
            arguments: type_parameters
                .iter()
                .copied()
                .map(IsoType::Parameter)
                .collect(),
        }
    }
}

impl<TArgument> EntityType<TArgument> {
    /// Does not check that `name` takes this number of arguments.
    pub fn new(name: EntityName, arguments: Vec<TArgument>) -> Self {
        Self { name, arguments }
    }

    pub fn name(&self) -> EntityName {
        self.name
    }

    pub fn arguments(&self) -> &[TArgument] {
        self.arguments.as_slice()
    }
}

fn substitute_each(
    types: &[FieldType],
    substitution: &BTreeMap<TypeParameterName, FieldType>,
) -> Option<Vec<FieldType>> {
    types
        .iter()
        .map(|type_| type_.substitute(substitution))
        .collect()
}

impl FieldType<()> {
    /// The type of `field`. `type_parameters` are those of the parent and then
    /// those of the field itself.
    pub fn of_field(
        self,
        field: SelectableKey,
        type_parameters: &Slice<TypeParameterName>,
    ) -> FieldType {
        let arguments = type_parameters.iter().copied().map(FieldType::Parameter);
        let arguments = arguments.collect::<Vec<_>>();
        let mut index = 0;
        self.with_opaque_types(&mut || {
            let opaque = OpaqueType {
                field,
                index,
                arguments: arguments.clone(),
            };
            index += 1;
            opaque
        })
    }

    fn with_opaque_types(self, next: &mut impl FnMut() -> OpaqueType) -> FieldType {
        match self {
            Self::Entity(EntityType { name, arguments }) => FieldType::Entity(EntityType {
                name,
                arguments: arguments
                    .into_iter()
                    .map(|argument| argument.with_opaque_types(next))
                    .collect(),
            }),
            Self::Parameter(name) => FieldType::Parameter(name),
            Self::Opaque(()) => FieldType::Opaque(next()),
        }
    }
}

impl FieldType {
    /// The `_` in the order in which they are written.
    pub fn opaque_types(&self) -> Vec<&OpaqueType> {
        match self {
            Self::Opaque(opaque) => opaque.wrap_vec(),
            Self::Entity(entity) => entity
                .arguments()
                .iter()
                .flat_map(Self::opaque_types)
                .collect(),
            Self::Parameter(_) => Vec::new(),
        }
    }

    pub fn entity_name(&self) -> Option<EntityName> {
        match self {
            Self::Entity(entity) => entity.name().wrap_some(),
            Self::Parameter(_) | Self::Opaque(_) => None,
        }
    }

    /// The type inside `count` layers, such as `Result<Pet>` for 2 and
    /// `Cell<Async<Result<Pet>>>`.
    pub fn inside_layers(&self, count: usize) -> Option<&Self> {
        (0..count).try_fold(self, |type_, _| match type_ {
            Self::Entity(entity) => match entity.arguments() {
                [inner] => inner.wrap_some(),
                _ => None,
            },
            Self::Parameter(_) | Self::Opaque(_) => None,
        })
    }

    /// The number of `Cell` layers at the outside, which is 2 for
    /// `Cell<Cell<Option<Cell<Pet>>>>`.
    pub fn cells_at_outside(&self) -> usize {
        match self {
            Self::Entity(entity) if entity.name == *CELL => entity
                .arguments
                .first()
                .map_or(0, |inner| inner.cells_at_outside() + 1),
            Self::Entity(_) | Self::Parameter(_) | Self::Opaque(_) => 0,
        }
    }

    pub fn with_arguments(
        &self,
        parameters: &Slice<TypeParameterName>,
        arguments: &[Self],
    ) -> Option<Self> {
        if parameters.len() != arguments.len() {
            return None;
        }
        let substitution = parameters
            .iter()
            .copied()
            .zip(arguments.iter().cloned())
            .collect::<BTreeMap<_, _>>();
        self.substitute(substitution.reference())
    }

    pub fn substitute(
        &self,
        substitution: &BTreeMap<TypeParameterName, FieldType>,
    ) -> Option<Self> {
        match self {
            Self::Parameter(name) => return substitution.get(name).cloned(),
            Self::Entity(entity) => Self::Entity(EntityType {
                name: entity.name,
                arguments: substitute_each(entity.arguments(), substitution)?,
            }),
            Self::Opaque(opaque) => Self::Opaque(OpaqueType {
                arguments: substitute_each(opaque.arguments(), substitution)?,
                ..opaque.clone()
            }),
        }
        .wrap_some()
    }
}

pub fn root_type() -> IsoType {
    IsoType::Entity(EntityType::new(*ROOT, Vec::new()))
}

pub fn unit_type() -> IsoType {
    IsoType::Entity(EntityType::new(*UNIT, Vec::new()))
}

pub fn string_type() -> IsoType {
    IsoType::Entity(EntityType::new(STRING.intern().to(), Vec::new()))
}

pub fn infallible_promise_type(value: IsoType) -> IsoType {
    let name = OpaqueBuiltIn::InfalliblePromise.into_str();
    IsoType::Entity(EntityType::new(name.intern().to(), value.wrap_vec()))
}

pub fn option_type(value: IsoType) -> IsoType {
    IsoType::Entity(EntityType::new(OPTION.intern().to(), value.wrap_vec()))
}

pub fn source_position_type() -> IsoType {
    IsoType::Entity(EntityType::new(SOURCE_POSITION.intern().to(), Vec::new()))
}

fn type_arguments_text(arguments: &[impl fmt::Display]) -> impl fmt::Display + '_ {
    fmt::from_fn(move |f| {
        if let Some((first, rest)) = arguments.split_first() {
            write!(f, "<{first}")?;
            rest.iter()
                .try_for_each(|argument| write!(f, ", {argument}"))?;
            f.write_str(">")?;
        }
        ().wrap_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::{EntityHead, FieldType, IsoType, TypeArgumentCountError};
    use crate::test_types::{
        array, entity, entity_name, number, parameter, string, type_parameter,
    };
    use indexmap::IndexSet;
    use prelude::Postfix;
    use std::collections::BTreeMap;

    #[test]
    fn a_type_prints_as_written() {
        let type_ = entity(
            "Either",
            vec![
                array(entity("Option", number().wrap_vec())),
                entity("Either", vec![string(), entity("Cursor", Vec::new())]),
            ],
        );
        assert_eq!(
            type_.to_string(),
            "Either<Array<Option<Number>>, Either<String, Cursor>>"
        );
    }

    #[test]
    fn applying_an_entity_checks_the_number_of_arguments() {
        let parameters = IndexSet::from([type_parameter("T")]);
        let head = EntityHead::new(entity_name("Array"), parameters.as_slice());
        let mismatch = |passed| {
            TypeArgumentCountError {
                entity: head.name,
                declared: 1,
                passed,
            }
            .wrap_err()
        };
        assert_eq!(head.apply::<IsoType, ()>(Vec::new()), mismatch(0));
        assert_eq!(
            head.apply(vec![string().wrap_ok(), ().wrap_err()]),
            mismatch(2)
        );
        let applied = head
            .apply::<_, ()>(number().wrap_ok().wrap_vec())
            .expect("Array takes one argument")
            .expect("the argument has no error");
        assert_eq!(applied.name(), head.name);
        assert_eq!(applied.arguments(), [number()]);
    }

    #[test]
    fn arguments_replace_the_parameters_at_their_positions() {
        let parameters = IndexSet::from([type_parameter("T"), type_parameter("E")]);
        let ty = FieldType::from(entity("Pair", vec![array(parameter("E")), parameter("T")]));
        let with_arguments = |arguments: Vec<IsoType>| {
            let arguments = arguments.into_iter().map(FieldType::from);
            let arguments = arguments.collect::<Vec<_>>();
            ty.with_arguments(parameters.as_slice(), arguments.as_slice())
        };
        assert_eq!(
            with_arguments(vec![string(), number()]),
            FieldType::from(entity("Pair", vec![array(number()), string()])).wrap_some()
        );
        assert_eq!(with_arguments(string().wrap_vec()), None);
    }

    #[test]
    fn substitution_is_simultaneous_and_needs_a_type_for_every_parameter() {
        let substitutions = BTreeMap::from([
            (type_parameter("T"), parameter("U").to::<FieldType>()),
            (type_parameter("U"), number().to()),
        ]);
        let ty = entity("Pair", vec![array(parameter("T")), parameter("U")]);
        assert_eq!(
            FieldType::from(ty).substitute(substitutions.reference()),
            FieldType::from(entity("Pair", vec![array(parameter("U")), number()])).wrap_some()
        );
        assert_eq!(
            FieldType::from(array(parameter("V"))).substitute(substitutions.reference()),
            None
        );
    }
}
