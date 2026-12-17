use common_lang_types::EntityName;
use isograph_parser::{ListTypeAnnotation, NamedTypeAnnotation, TypeAnnotation, UnionVariant};
use prelude::Postfix;
use span::WithSpan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VariableType {
    NonNull(NonNullVariableType),
    Nullable(NonNullVariableType),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NonNullVariableType {
    Named(EntityName),
    List(Box<VariableType>),
}

/// `T` is non-null and `T | null` is nullable. Returns `None` when a list's
/// inner type did not parse, or when a union is not one type and `null`.
pub(crate) fn variable_type(annotation: &WithSpan<TypeAnnotation>) -> Option<VariableType> {
    match annotation.item.reference() {
        TypeAnnotation::Named(named) => {
            VariableType::NonNull(NonNullVariableType::Named(named.name.item.0)).wrap_some()
        }
        TypeAnnotation::List(list) => VariableType::NonNull(NonNullVariableType::List(
            variable_type(list.inner.as_ref()?)?.boxed(),
        ))
        .wrap_some(),
        TypeAnnotation::Union(union) => {
            let null_count = union
                .0
                .iter()
                .filter(|variant| matches!(variant.item, UnionVariant::Null(_)))
                .count();
            let non_nulls = union
                .0
                .iter()
                .filter_map(|variant| match variant.item.reference() {
                    UnionVariant::Named(named) => NonNullUnionVariant::Named(named).wrap_some(),
                    UnionVariant::List(list) => NonNullUnionVariant::List(list).wrap_some(),
                    UnionVariant::Null(_) => None,
                })
                .collect::<Vec<NonNullUnionVariant<'_>>>();
            match (null_count, non_nulls.as_slice()) {
                (1, [variant]) => VariableType::Nullable(match variant {
                    NonNullUnionVariant::Named(named) => {
                        NonNullVariableType::Named(named.name.item.0)
                    }
                    NonNullUnionVariant::List(list) => {
                        NonNullVariableType::List(variable_type(list.inner.as_ref()?)?.boxed())
                    }
                })
                .wrap_some(),
                _ => None,
            }
        }
    }
}

enum NonNullUnionVariant<'a> {
    Named(&'a NamedTypeAnnotation),
    List(&'a ListTypeAnnotation),
}

pub(crate) fn print_variable_type(variable_type: &VariableType) -> String {
    match variable_type {
        VariableType::NonNull(inner) => format!("{}!", print_non_null_variable_type(inner)),
        VariableType::Nullable(inner) => print_non_null_variable_type(inner),
    }
}

fn print_non_null_variable_type(variable_type: &NonNullVariableType) -> String {
    match variable_type {
        NonNullVariableType::Named(name) => name.to_string(),
        NonNullVariableType::List(inner) => format!("[{}]", print_variable_type(inner)),
    }
}

/// Whether a value of type `supplied` can fill a position of type `expected`:
/// the entity names are equal, the lists nest alike, and a nullable value
/// does not fill a non-null position.
pub(crate) fn variable_type_satisfies(supplied: &VariableType, expected: &VariableType) -> bool {
    match (supplied, expected) {
        (VariableType::Nullable(_), VariableType::NonNull(_)) => false,
        (
            VariableType::NonNull(supplied) | VariableType::Nullable(supplied),
            VariableType::NonNull(expected) | VariableType::Nullable(expected),
        ) => match (supplied, expected) {
            (NonNullVariableType::Named(supplied), NonNullVariableType::Named(expected)) => {
                supplied == expected
            }
            (NonNullVariableType::List(supplied), NonNullVariableType::List(expected)) => {
                variable_type_satisfies(supplied, expected)
            }
            (NonNullVariableType::Named(_), NonNullVariableType::List(_))
            | (NonNullVariableType::List(_), NonNullVariableType::Named(_)) => false,
        },
    }
}
