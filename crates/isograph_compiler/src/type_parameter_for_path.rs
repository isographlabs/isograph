use common_lang_types::{TypeParameterName, VariableName};
use isograph_parser::{
    ArgumentListParent, EntityDeclaration, EntityNameWrapperParent, EntityNameWrapperPath,
    IsographFieldDirectiveListParent, NonConstantValueParent, SelectableDeclaration,
    SelectionBodyParent, SelectionSetParent, TypeAnnotationParent, TypeArgumentListParent,
    TypeParameterList, TypeParameterNameWrapper, VariableDeclaration, VariableNameWrapperParent,
    VariableNameWrapperPath, WrappedTypeParent, WrappedValueParent, items_that_parsed,
};
use prelude::Postfix;
use span::WithSpan;

pub fn variable_for_path<'a>(
    path: &VariableNameWrapperPath<'a>,
) -> Option<&'a VariableDeclaration> {
    match path.parent.reference() {
        VariableNameWrapperParent::Declaration(variable) => variable.inner.wrap_some(),
        VariableNameWrapperParent::Usage(parent) => {
            field_variable(field_of_value(parent)?, path.inner.0)
        }
    }
}

fn field_variable(
    field: &SelectableDeclaration,
    name: VariableName,
) -> Option<&VariableDeclaration> {
    let list = field.variable_definitions.as_ref()?;
    items_that_parsed(list.item.0.reference())
        .map(|variable| variable.item.reference())
        .find(|variable| variable.name.item.0 == name)
}

pub fn type_parameter_for_path<'a>(
    path: &EntityNameWrapperPath<'a>,
) -> Option<&'a WithSpan<TypeParameterNameWrapper>> {
    let EntityNameWrapperParent::TypeAnnotation(annotation) = path.parent.reference() else {
        return None;
    };
    if matches!(
        annotation.parent,
        TypeAnnotationParent::Entity(_) | TypeAnnotationParent::Variant(_)
    ) {
        return None;
    }
    parameter_in(
        annotation.parent.reference(),
        path.inner.0.unchecked_conversion(),
    )
}

fn parameter_in<'a>(
    parent: &TypeAnnotationParent<'a>,
    name: TypeParameterName,
) -> Option<&'a WithSpan<TypeParameterNameWrapper>> {
    match parent {
        TypeAnnotationParent::FieldParent(field) => parent_type_parameter(field.inner, name),
        TypeAnnotationParent::SelectableDeclaration(field) => {
            field_type_parameter(field.inner, name)
        }
        TypeAnnotationParent::VariableDeclaration(variable) => {
            field_type_parameter(variable.parent.parent.parent.inner, name)
        }
        TypeAnnotationParent::RecordKeyDeclaration(key) => {
            entity_type_parameter(key.parent.parent.parent.inner, name)
        }
        TypeAnnotationParent::WrappedTypeItem(item) => {
            let entity = match item.parent.parent.parent.reference() {
                WrappedTypeParent::Struct(entity) => entity.inner,
                WrappedTypeParent::Variant(variant) => variant.parent.parent.parent.inner,
            };
            entity_type_parameter(entity, name)
        }
        TypeAnnotationParent::TypeArgumentSlot(slot) => match slot.parent.parent.reference() {
            TypeArgumentListParent::TypeAnnotation(annotation) => {
                parameter_in(annotation.parent.reference(), name)
            }
            TypeArgumentListParent::Selection(selection) => field_type_parameter(
                enclosing_field(selection.parent.parent.parent.parent.reference()),
                name,
            ),
            TypeArgumentListParent::LoadableDeclaration(_) => None,
        },
        TypeAnnotationParent::Entity(value) => {
            field_type_parameter(field_of_value(value.parent.reference())?, name)
        }
        TypeAnnotationParent::Variant(value) => {
            field_type_parameter(field_of_value(value.parent.reference())?, name)
        }
        TypeAnnotationParent::LoadableDeclaration(_) => None,
    }
}

fn entity_type_parameter(
    entity: &EntityDeclaration,
    name: TypeParameterName,
) -> Option<&WithSpan<TypeParameterNameWrapper>> {
    entity
        .type_parameters
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .find(|parameter| parameter.item.0 == name)
}

pub(crate) fn parameters(
    list: Option<&Result<WithSpan<Box<TypeParameterList>>, ()>>,
) -> impl Iterator<Item = &WithSpan<TypeParameterNameWrapper>> {
    list.into_iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
}

fn parent_type_parameter(
    field: &SelectableDeclaration,
    name: TypeParameterName,
) -> Option<&WithSpan<TypeParameterNameWrapper>> {
    parameters(field.parent_type_parameters.as_ref()).find(|parameter| parameter.item.0 == name)
}

fn field_type_parameter(
    field: &SelectableDeclaration,
    name: TypeParameterName,
) -> Option<&WithSpan<TypeParameterNameWrapper>> {
    parent_type_parameter(field, name).or_else(|| {
        parameters(field.type_parameters.as_ref()).find(|parameter| parameter.item.0 == name)
    })
}

fn enclosing_field<'a>(parent: &SelectionSetParent<'a>) -> &'a SelectableDeclaration {
    match parent {
        SelectionSetParent::SelectableDeclaration(field) => field.inner,
        SelectionSetParent::Selection(parent) => field_of_body(parent),
        SelectionSetParent::VariantSelection(parent) => {
            enclosing_field(parent.parent.parent.parent.parent.reference())
        }
        SelectionSetParent::AliasedSelection(selection) => {
            enclosing_field(selection.parent.parent.parent.reference())
        }
    }
}

fn field_of_value<'a>(parent: &NonConstantValueParent<'a>) -> Option<&'a SelectableDeclaration> {
    match parent {
        NonConstantValueParent::List(item) => field_of_value(item.parent.parent.parent.reference()),
        NonConstantValueParent::ObjectEntry(entry) => {
            field_of_value(entry.parent.parent.parent.parent.reference())
        }
        NonConstantValueParent::Payload(item) => match item.parent.parent.parent.reference() {
            WrappedValueParent::Entity(value) => field_of_value(value.parent.reference()),
            WrappedValueParent::Variant(value) => field_of_value(value.parent.reference()),
        },
        NonConstantValueParent::Argument(argument) => {
            field_of_arguments(argument.parent.parent.parent.reference())
        }
    }
}

fn field_of_arguments<'a>(parent: &ArgumentListParent<'a>) -> Option<&'a SelectableDeclaration> {
    match parent {
        ArgumentListParent::Selection(selection) => {
            enclosing_field(selection.parent.parent.parent.parent.reference()).wrap_some()
        }
        ArgumentListParent::IsographFieldDirective(directive) => {
            match directive.parent.parent.reference() {
                IsographFieldDirectiveListParent::SelectableDeclaration(field) => {
                    field.inner.wrap_some()
                }
                IsographFieldDirectiveListParent::VariantSelection(selection) => {
                    enclosing_field(selection.parent.parent.parent.parent.reference()).wrap_some()
                }
                IsographFieldDirectiveListParent::Selection(selection) => {
                    enclosing_field(selection.parent.parent.parent.parent.reference()).wrap_some()
                }
                IsographFieldDirectiveListParent::EntityDeclaration(_)
                | IsographFieldDirectiveListParent::LoadableDeclaration(_) => None,
            }
        }
    }
}

fn field_of_body<'a>(parent: &SelectionBodyParent<'a>) -> &'a SelectableDeclaration {
    match parent {
        SelectionBodyParent::Field(selection) => {
            enclosing_field(selection.parent.parent.parent.parent.reference())
        }
        SelectionBodyParent::MatchArm(arm) => field_of_body(arm.parent.parent.parent.reference()),
    }
}
