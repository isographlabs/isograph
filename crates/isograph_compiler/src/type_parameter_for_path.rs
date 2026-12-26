use common_lang_types::{TypeParameterName, VariableName};
use indexmap::{IndexMap, IndexSet};
use isograph_parser::{
    ArgumentListParent, EntityDeclaration, EntityNameWrapperParent, EntityNameWrapperPath,
    IsographFieldDirectiveListParent, LoadableDeclaration, LoadableDeclarationParent,
    LoadableDeclarationPath, NonConstantValueParent, SelectableDeclaration, SelectionBodyParent,
    SelectionItemParent, SelectionSetParent, TypeAnnotationParent, TypeAnnotationPath,
    TypeArgumentListParent, TypeParameterList, TypeParameterNameWrapper, VariableDeclaration,
    VariableDeclarationList, VariableDeclarationListParent, VariableDeclarationPath,
    VariableNameWrapperParent, VariableNameWrapperPath, WrappedTypeParent, WrappedValueParent,
    every_item, items_that_parsed,
};
use prelude::Postfix;
use span::WithSpan;

use crate::field_declaration::field_parameters;
use crate::growing_argument::enclosing_argument;
use crate::selectable_definition::SelectableDefinition;
use crate::validation::variable_name_error;

pub fn variable_for_path<'a>(
    path: &VariableNameWrapperPath<'a>,
) -> Option<&'a VariableDeclaration> {
    match path.parent.reference() {
        VariableNameWrapperParent::Declaration(variable) => variable.inner.wrap_some(),
        VariableNameWrapperParent::Usage(parent) => {
            declaration_of_used_variable(path.inner.0, parent).map(|(_, variable)| variable)
        }
    }
}

/// The parameter of the declared field that `path` uses. `None` when `path`
/// uses a parameter of a `fn`.
pub(crate) fn field_variable_for_path<'a>(
    path: &VariableNameWrapperPath<'a>,
) -> Option<&'a VariableDeclaration> {
    let VariableNameWrapperParent::Usage(parent) = path.parent.reference() else {
        return None;
    };
    match declaration_of_used_variable(path.inner.0, parent)? {
        (SelectingDeclaration::Selectable(_), variable) => variable.wrap_some(),
        (SelectingDeclaration::Loadable(_), _) => None,
    }
}

fn declaration_of_used_variable<'a>(
    name: VariableName,
    parent: &NonConstantValueParent<'a>,
) -> Option<(SelectingDeclaration<'a>, &'a VariableDeclaration)> {
    let mut nearest = None;
    variables_around_value(parent, &mut |declaration, variable| {
        if nearest.is_none() && variable.name.item.0 == name {
            nearest = (declaration, variable).wrap_some();
        }
    });
    nearest
}

/// The variables that a value at `parent` can use. A directive has no
/// variables, so a value in its arguments can use none.
pub fn variables_in_scope<'a>(
    parent: &NonConstantValueParent<'a>,
) -> impl Iterator<Item = &'a VariableDeclaration> {
    let mut variables = IndexMap::new();
    match enclosing_argument(parent).parent.parent.parent {
        ArgumentListParent::Selection(_) => {
            variables_around_value(parent, &mut |_, variable| {
                variables.entry(variable.name.item.0).or_insert(variable);
            });
        }
        ArgumentListParent::IsographFieldDirective(_) => {}
    }
    variables
        .into_values()
        .filter(|variable| variable_name_error(variable.name.item.0).is_none())
}

/// `visit` receives each parameter of the declarations around a value at
/// `parent`, those of the innermost declaration first. A name refers to the
/// first parameter that has it.
fn variables_around_value<'a>(
    parent: &NonConstantValueParent<'a>,
    visit: &mut impl FnMut(SelectingDeclaration<'a>, &'a VariableDeclaration),
) {
    declarations_around_value(parent, &mut |declaration| {
        declaration
            .variable_definitions()
            .into_iter()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .for_each(|variable| visit(declaration, variable.item.reference()));
    });
}

/// The variable that `path` uses in an argument of a selection, when no
/// declaration around the selection has a parameter with that name or a
/// parameter that did not parse.
pub(crate) fn undeclared_variable(path: &VariableNameWrapperPath<'_>) -> Option<VariableName> {
    let VariableNameWrapperParent::Usage(value) = path.parent.reference() else {
        return None;
    };
    let argument = enclosing_argument(value);
    let ArgumentListParent::Selection(selection) = argument.parent.parent.parent.reference() else {
        return None;
    };
    let mut undeclared = path.inner.0.wrap_some();
    declarations_around_item(selection.parent.reference(), &mut |declaration| {
        undeclared = undeclared.filter(|name| {
            declaration.every_variable().is_some_and(|variables| {
                variables
                    .iter()
                    .all(|variable| variable.item.name.item.0 != name.dereference())
            })
        });
    });
    undeclared
}

/// A declaration whose parameters its selection can use.
#[derive(Clone, Copy)]
pub(crate) enum SelectingDeclaration<'a> {
    Selectable(&'a SelectableDeclaration),
    Loadable(&'a LoadableDeclaration),
}

impl<'a> SelectingDeclaration<'a> {
    fn variable_definitions(self) -> Option<&'a WithSpan<VariableDeclarationList>> {
        match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable.variable_definitions.as_ref().ok(),
        }
    }

    /// `None` when a parameter did not parse.
    fn every_variable(self) -> Option<Vec<&'a WithSpan<VariableDeclaration>>> {
        let list = match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable.variable_definitions.as_ref().ok()?.wrap_some(),
        };
        every_item(list.into_iter().flat_map(|list| list.item.0.iter()))
    }

    pub(crate) fn type_parameters(self) -> IndexSet<TypeParameterName> {
        match self {
            Self::Selectable(field) => field_parameters(SelectableDefinition::Field(field)),
            Self::Loadable(loadable) => parameters(loadable.type_parameters.as_ref())
                .map(|parameter| parameter.item.0)
                .collect(),
        }
    }

    fn type_parameter(
        self,
        name: TypeParameterName,
    ) -> Option<&'a WithSpan<TypeParameterNameWrapper>> {
        match self {
            Self::Selectable(field) => field_type_parameter(field, name),
            Self::Loadable(loadable) => parameters(loadable.type_parameters.as_ref())
                .find(|parameter| parameter.item.0 == name),
        }
    }
}

/// The type annotation with the name at `path`, if the name can be a type
/// parameter. The name at the start of a value, as in `Item(1)`, cannot.
pub fn annotation_that_can_name_a_type_parameter<'b, 'a>(
    path: &'b EntityNameWrapperPath<'a>,
) -> Option<&'b TypeAnnotationPath<'a>> {
    let EntityNameWrapperParent::TypeAnnotation(annotation) = path.parent.reference() else {
        return None;
    };
    match annotation.parent {
        TypeAnnotationParent::Entity(_) | TypeAnnotationParent::Variant(_) => None,
        TypeAnnotationParent::FieldParent(_)
        | TypeAnnotationParent::SelectableDeclaration(_)
        | TypeAnnotationParent::VariableDeclaration(_)
        | TypeAnnotationParent::TypeArgumentSlot(_)
        | TypeAnnotationParent::RecordKeyDeclaration(_)
        | TypeAnnotationParent::WrappedTypeItem(_) => annotation.wrap_some(),
    }
}

pub fn type_parameter_for_path<'a>(
    path: &EntityNameWrapperPath<'a>,
) -> Option<&'a WithSpan<TypeParameterNameWrapper>> {
    let annotation = annotation_that_can_name_a_type_parameter(path)?;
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
            nearest_type_parameter(name, |visit| {
                declarations_around_variable(variable, visit);
            })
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
            TypeArgumentListParent::Selection(selection) => nearest_type_parameter(name, |visit| {
                declarations_around_item(selection.parent.reference(), visit);
            }),
        },
        TypeAnnotationParent::Entity(value) => nearest_type_parameter(name, |visit| {
            declarations_around_value(value.parent.reference(), visit);
        }),
        TypeAnnotationParent::Variant(value) => nearest_type_parameter(name, |visit| {
            declarations_around_value(value.parent.reference(), visit);
        }),
    }
}

/// `visit_declarations` passes the innermost declaration first.
fn nearest_type_parameter<'a>(
    name: TypeParameterName,
    visit_declarations: impl FnOnce(&mut dyn FnMut(SelectingDeclaration<'a>)),
) -> Option<&'a WithSpan<TypeParameterNameWrapper>> {
    let mut nearest = None;
    visit_declarations(&mut |declaration| {
        nearest = nearest.or_else(|| declaration.type_parameter(name));
    });
    nearest
}

/// The type parameters that a type in a selection at `parent` can name.
pub(crate) fn type_parameters_in_scope(
    parent: &SelectionItemParent<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = IndexSet::new();
    declarations_around_item(parent, &mut |declaration| {
        names.extend(declaration.type_parameters());
    });
    names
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

/// `visit` receives each `fn` that contains a selection at `parent`,
/// innermost first, and then the field that contains it.
pub(crate) fn declarations_around_item<'a>(
    parent: &SelectionItemParent<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match parent {
        SelectionItemParent::AliasedSelection(selection) => {
            declarations_around_set(selection.parent.parent.parent.reference(), visit);
        }
        SelectionItemParent::Loadable(loadable) => declarations_from_loadable(loadable, visit),
    }
}

/// `visit` receives `loadable` and then the declarations around it.
fn declarations_from_loadable<'a>(
    loadable: &LoadableDeclarationPath<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    visit(SelectingDeclaration::Loadable(loadable.inner));
    match loadable.parent.reference() {
        LoadableDeclarationParent::Literal(_) => {}
        LoadableDeclarationParent::Selection(parent) => declarations_around_item(parent, visit),
    }
}

/// `visit` receives the declaration that declares `variable` and then the
/// declarations around it.
fn declarations_around_variable<'a>(
    variable: &VariableDeclarationPath<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match variable.parent.parent.parent.reference() {
        VariableDeclarationListParent::SelectableDeclaration(field) => {
            visit(SelectingDeclaration::Selectable(field.inner));
        }
        VariableDeclarationListParent::Loadable(loadable) => {
            declarations_from_loadable(loadable, visit);
        }
    }
}

fn declarations_around_set<'a>(
    parent: &SelectionSetParent<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match parent {
        SelectionSetParent::SelectableDeclaration(field) => {
            visit(SelectingDeclaration::Selectable(field.inner));
        }
        SelectionSetParent::Selection(parent) => declarations_around_body(parent, visit),
        SelectionSetParent::VariantSelection(variant) => {
            declarations_around_item(variant.parent.reference(), visit);
        }
        SelectionSetParent::Item(parent) => declarations_around_item(parent, visit),
    }
}

fn declarations_around_value<'a>(
    parent: &NonConstantValueParent<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match parent {
        NonConstantValueParent::List(item) => {
            declarations_around_value(item.parent.parent.parent.reference(), visit);
        }
        NonConstantValueParent::ObjectEntry(entry) => {
            declarations_around_value(entry.parent.parent.parent.parent.reference(), visit);
        }
        NonConstantValueParent::Payload(item) => match item.parent.parent.parent.reference() {
            WrappedValueParent::Entity(value) => {
                declarations_around_value(value.parent.reference(), visit);
            }
            WrappedValueParent::Variant(value) => {
                declarations_around_value(value.parent.reference(), visit);
            }
        },
        NonConstantValueParent::Argument(argument) => {
            declarations_around_arguments(argument.parent.parent.parent.reference(), visit);
        }
    }
}

fn declarations_around_arguments<'a>(
    parent: &ArgumentListParent<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match parent {
        ArgumentListParent::Selection(selection) => {
            declarations_around_item(selection.parent.reference(), visit);
        }
        ArgumentListParent::IsographFieldDirective(directive) => {
            match directive.parent.parent.reference() {
                IsographFieldDirectiveListParent::SelectableDeclaration(field) => {
                    visit(SelectingDeclaration::Selectable(field.inner));
                }
                IsographFieldDirectiveListParent::VariantSelection(selection) => {
                    declarations_around_item(selection.parent.reference(), visit);
                }
                IsographFieldDirectiveListParent::Selection(selection) => {
                    declarations_around_item(selection.parent.reference(), visit);
                }
                IsographFieldDirectiveListParent::VariableDeclaration(variable) => {
                    declarations_around_variable(variable, visit);
                }
                IsographFieldDirectiveListParent::EntityDeclaration(_)
                | IsographFieldDirectiveListParent::RecordKeyDeclaration(_)
                | IsographFieldDirectiveListParent::VariantDeclaration(_) => {}
            }
        }
    }
}

pub(crate) fn declarations_around_body<'a>(
    parent: &SelectionBodyParent<'a>,
    visit: &mut dyn FnMut(SelectingDeclaration<'a>),
) {
    match parent {
        SelectionBodyParent::Field(selection) => {
            declarations_around_item(selection.parent.reference(), visit);
        }
        SelectionBodyParent::MatchArm(arm) => {
            declarations_around_body(arm.parent.parent.parent.reference(), visit);
        }
    }
}
