use std::collections::BTreeMap;
use std::fmt;

use indexmap::set::Slice;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{ARRAY, EntityName, OPTION, ROOT, SOURCE_POSITION, STRING, TypeParameterName, UNIT};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display)]
pub enum IsoType {
    #[strum(transparent)]
    Entity(EntityType),
    #[strum(transparent)]
    Parameter(TypeParameterName),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType {
    name: EntityName,
    arguments: Vec<IsoType>,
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
    /// an error counts too. The inner error is the first of these.
    pub fn apply<E>(
        self,
        arguments: Vec<Result<IsoType, E>>,
    ) -> Result<Result<EntityType, E>, TypeArgumentCountError> {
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
    /// The type with its own type parameters as the arguments, like
    /// `Option<T>`.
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

    pub fn name(&self) -> EntityName {
        self.name
    }

    pub fn arguments(&self) -> &[IsoType] {
        self.arguments.as_slice()
    }

    pub(crate) fn map_arguments<'a>(&'a self, map: impl FnMut(&'a IsoType) -> IsoType) -> Self {
        Self {
            name: self.name,
            arguments: self.arguments.iter().map(map).collect(),
        }
    }
}

impl IsoType {
    pub fn entity_name(&self) -> Option<EntityName> {
        match self {
            Self::Entity(entity) => entity.name().wrap_some(),
            Self::Parameter(_) => None,
        }
    }

    /// The type with the argument at the same position in place of each of
    /// `parameters`. `None` when the numbers differ.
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

    /// `None` when `substitution` has no type for a type parameter of the type.
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> Option<Self> {
        match self {
            Self::Parameter(name) => substitution.get(name).cloned(),
            Self::Entity(entity) => {
                let arguments = entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute(substitution))
                    .collect::<Option<_>>()?;
                Self::Entity(EntityType {
                    name: entity.name,
                    arguments,
                })
                .wrap_some()
            }
        }
    }
}

/// The built-in entity `Root` as a type.
pub fn root_type() -> IsoType {
    IsoType::Entity(EntityType {
        name: *ROOT,
        arguments: Vec::new(),
    })
}

/// The built-in entity `Unit` as a type.
pub fn unit_type() -> IsoType {
    IsoType::Entity(EntityType {
        name: *UNIT,
        arguments: Vec::new(),
    })
}

/// The built-in entity `String` as a type.
pub fn string_type() -> IsoType {
    IsoType::Entity(EntityType {
        name: STRING.intern().to(),
        arguments: Vec::new(),
    })
}

/// The built-in entity `Option` as a type, with `value` as its argument.
pub fn option_type(value: IsoType) -> IsoType {
    IsoType::Entity(EntityType {
        name: OPTION.intern().to(),
        arguments: value.wrap_vec(),
    })
}

/// The built-in entity `Array` as a type, with `item` as its argument.
pub fn array_type(item: IsoType) -> IsoType {
    IsoType::Entity(EntityType {
        name: *ARRAY,
        arguments: item.wrap_vec(),
    })
}

/// The built-in entity `SourcePosition` as a type.
pub fn source_position_type() -> IsoType {
    IsoType::Entity(EntityType {
        name: SOURCE_POSITION.intern().to(),
        arguments: Vec::new(),
    })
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
    use super::{EntityHead, TypeArgumentCountError};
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
                entity("Result", vec![string(), entity("Cursor", Vec::new())]),
            ],
        );
        assert_eq!(
            type_.to_string(),
            "Either<Array<Option<Number>>, Result<String, Cursor>>"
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
        assert_eq!(head.apply::<()>(Vec::new()), mismatch(0));
        assert_eq!(
            head.apply(vec![string().wrap_ok(), ().wrap_err()]),
            mismatch(2)
        );
        let applied = head
            .apply::<()>(number().wrap_ok().wrap_vec())
            .expect("Array takes one argument")
            .expect("the argument has no error");
        assert_eq!(applied.name(), head.name);
        assert_eq!(applied.arguments(), [number()]);
    }

    #[test]
    fn arguments_replace_the_parameters_at_their_positions() {
        let parameters = IndexSet::from([type_parameter("T"), type_parameter("E")]);
        let ty = entity("Pair", vec![array(parameter("E")), parameter("T")]);
        assert_eq!(
            ty.with_arguments(parameters.as_slice(), [string(), number()].as_slice()),
            entity("Pair", vec![array(number()), string()]).wrap_some()
        );
        assert_eq!(
            ty.with_arguments(parameters.as_slice(), [string()].as_slice()),
            None
        );
    }

    #[test]
    fn substitution_is_simultaneous_and_needs_a_type_for_every_parameter() {
        let substitutions = BTreeMap::from([
            (type_parameter("T"), parameter("U")),
            (type_parameter("U"), number()),
        ]);
        let ty = entity("Pair", vec![array(parameter("T")), parameter("U")]);
        assert_eq!(
            ty.substitute(substitutions.reference()),
            entity("Pair", vec![array(parameter("U")), number()]).wrap_some()
        );
        assert_eq!(
            array(parameter("V")).substitute(substitutions.reference()),
            None
        );
    }
}
