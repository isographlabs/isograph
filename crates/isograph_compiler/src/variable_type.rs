use common_lang_types::EntityName;
use isograph_parser::{ListTypeAnnotation, NamedTypeAnnotation, TypeAnnotation, UnionVariant};
use prelude::Postfix;
use span::WithSpan;

/// A variable's type: a named type or a list, each nullable or not.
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

/// `annotation` as a variable type: `T` is non-null, `T | null` is nullable. `None` when the
/// annotation has a list whose inner type did not parse, or a union that is not one type and
/// `null`.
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

/// A variant of a union that is not `null`.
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
