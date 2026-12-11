use common_lang_types::EntityName;
use isograph_parser::{TypeAnnotation, UnionVariant};
use prelude::Postfix;
use span::WithSpan;

/// A variable's type: GraphQL's type grammar, which iso type annotations also write.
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
            let (nulls, non_nulls): (Vec<_>, Vec<_>) = union
                .0
                .iter()
                .partition(|variant| matches!(variant.item, UnionVariant::Null(_)));
            match (nulls.as_slice(), non_nulls.as_slice()) {
                ([_], [variant]) => VariableType::Nullable(match variant.item.reference() {
                    UnionVariant::Named(named) => NonNullVariableType::Named(named.name.item.0),
                    UnionVariant::List(list) => {
                        NonNullVariableType::List(variable_type(list.inner.as_ref()?)?.boxed())
                    }
                    UnionVariant::Null(_) => return None,
                })
                .wrap_some(),
                _ => None,
            }
        }
    }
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
