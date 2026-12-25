use std::collections::BTreeMap;
use std::fmt;

use prelude::Postfix;

use crate::{EntityName, ROOT, TypeParameterName, UNIT, built_in};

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
    parameters: TypeParameterCount,
}

/// How many type parameters an entity declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeParameterCount {
    Exact(usize),
    /// The number of those that parsed, next to text that did not parse.
    Incomplete(usize),
}

impl TypeParameterCount {
    pub fn parsed(self) -> usize {
        match self {
            Self::Exact(count) | Self::Incomplete(count) => count,
        }
    }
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
    pub fn resolve(
        name: EntityName,
        declared: impl FnOnce() -> Option<TypeParameterCount>,
    ) -> Option<Self> {
        let parameters = built_in(name)
            .map(|entry| TypeParameterCount::Exact(entry.entity.type_parameters.len()))
            .or_else(declared)?;
        Self { name, parameters }.wrap_some()
    }

    pub fn parameters(&self) -> TypeParameterCount {
        self.parameters
    }

    /// `arguments` has one result for each argument, so that an argument with
    /// an error counts too. The inner error is the first of these. The outer
    /// error is `None` when the number of type parameters is not known.
    pub fn apply<E>(
        self,
        arguments: Vec<Result<IsoType, E>>,
    ) -> Result<Result<EntityType, E>, Option<TypeArgumentCountError>> {
        if self.parameters.parsed() != arguments.len() {
            return match self.parameters {
                TypeParameterCount::Exact(declared) => TypeArgumentCountError {
                    entity: self.name,
                    declared,
                    passed: arguments.len(),
                }
                .wrap_some(),
                TypeParameterCount::Incomplete(_) => None,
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

    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, IsoType>) -> Self {
        self.substitute_with(&|name| substitution.get(name))
    }

    /// `None` when the type names a parameter that `substitution` lacks.
    pub fn substitute_all(
        &self,
        substitution: &BTreeMap<TypeParameterName, IsoType>,
    ) -> Option<Self> {
        match self {
            Self::Parameter(name) => substitution.get(name).cloned(),
            Self::Entity(entity) => Self::Entity(EntityType {
                name: entity.name,
                arguments: entity
                    .arguments
                    .iter()
                    .map(|argument| argument.substitute_all(substitution))
                    .collect::<Option<Vec<_>>>()?,
            })
            .wrap_some(),
        }
    }

    pub(crate) fn substitute_with<'a>(
        &self,
        lookup: &impl Fn(&TypeParameterName) -> Option<&'a IsoType>,
    ) -> Self {
        match self {
            Self::Parameter(name) => lookup(name).unwrap_or(self).clone(),
            Self::Entity(entity) => {
                Self::Entity(entity.map_arguments(|argument| argument.substitute_with(lookup)))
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
    use super::{EntityHead, TypeArgumentCountError, TypeParameterCount};
    use crate::test_types::{
        array, entity, entity_name, number, parameter, string, type_parameter,
    };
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
        let head = EntityHead::resolve(entity_name("Array"), || {
            TypeParameterCount::Exact(0).wrap_some()
        })
        .expect("Array is built in");
        let mismatch = |passed| {
            TypeArgumentCountError {
                entity: head.name,
                declared: 1,
                passed,
            }
            .wrap_some()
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
    fn substitution_replaces_only_bound_parameters_and_does_so_simultaneously() {
        let substitutions = BTreeMap::from([
            (type_parameter("T"), parameter("U")),
            (type_parameter("U"), number()),
        ]);
        let ty = entity(
            "Triple",
            vec![array(parameter("T")), parameter("U"), parameter("V")],
        );
        assert_eq!(
            ty.substitute(substitutions.reference()),
            entity(
                "Triple",
                vec![array(parameter("U")), number(), parameter("V")]
            )
        );
    }
}
