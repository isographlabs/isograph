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
    complete, items_that_parsed,
};
use prelude::Postfix;
use span::WithSpan;

use crate::growing_argument::enclosing_argument;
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

/// The variables that a value at `parent` can use, each with the type
/// parameters that its type can name. `None` in the arguments of a directive,
/// which accept no variable.
pub(crate) fn variables_in_scope<'a>(
    parent: &NonConstantValueParent<'a>,
) -> Option<impl Iterator<Item = (&'a VariableDeclaration, IndexSet<TypeParameterName>)>> {
    if let ArgumentListParent::IsographFieldDirective(_) =
        enclosing_argument(parent).parent.parent.parent
    {
        return None;
    }
    let mut declarations = Vec::new();
    declarations_around_value(parent, &mut |declaration| declarations.push(declaration));
    let mut variables = IndexMap::new();
    declarations
        .iter()
        .enumerate()
        .flat_map(|(depth, declaration)| {
            declaration
                .variables()
                .map(move |variable| (depth, variable))
        })
        .for_each(|(depth, variable)| {
            variables
                .entry(variable.name.item.0)
                .or_insert((depth, variable));
        });
    variables
        .into_values()
        .filter(|(_, variable)| variable_name_error(variable.name.item.0).is_none())
        .map(move |(depth, variable)| {
            let type_parameters = declarations[depth..]
                .iter()
                .flat_map(|declaration| declaration.declared_type_parameters())
                .map(|parameter| parameter.item.0)
                .collect();
            (variable, type_parameters)
        })
        .wrap_some()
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
            .variables()
            .for_each(|variable| visit(declaration, variable));
    });
}

/// The variable that `path` uses in an argument of a selection, when no
/// declaration around the selection has a parameter with that name or text in
/// its parameters that did not parse.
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
            declaration.every_variable().is_some_and(|mut variables| {
                variables.all(|variable| variable.name.item.0 != name.dereference())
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

    fn variables(self) -> impl Iterator<Item = &'a VariableDeclaration> {
        self.variable_definitions()
            .into_iter()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .map(|variable| variable.item.reference())
    }

    /// `None` when text of the parameters did not parse.
    fn every_variable(self) -> Option<impl Iterator<Item = &'a VariableDeclaration>> {
        let list = match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable.variable_definitions.as_ref().ok()?.wrap_some(),
        };
        complete(list.into_iter().flat_map(|list| list.item.0.iter()))?;
        self.variables().wrap_some()
    }

    pub(crate) fn type_parameters(self) -> IndexSet<TypeParameterName> {
        self.declared_type_parameters()
            .map(|parameter| parameter.item.0)
            .collect()
    }

    fn declared_type_parameters(
        self,
    ) -> impl Iterator<Item = &'a WithSpan<TypeParameterNameWrapper>> {
        let (of_parent, own) = match self {
            Self::Selectable(field) => (
                field.parent_type_parameters.as_ref(),
                field.type_parameters.as_ref(),
            ),
            Self::Loadable(loadable) => (None, loadable.type_parameters.as_ref()),
        };
        parameters(of_parent).chain(parameters(own))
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
    let name = path.inner.0.unchecked_conversion::<TypeParameterName>();
    let mut nearest = None;
    type_parameters_around_type(annotation.parent.reference(), &mut |parameter| {
        if nearest.is_none() && parameter.item.0 == name {
            nearest = parameter.wrap_some();
        }
    });
    nearest
}

/// The names of the type parameters that the type at `annotation` can name.
pub fn type_parameters_for_annotation(
    annotation: &TypeAnnotationPath<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = IndexSet::new();
    type_parameters_around_type(annotation.parent.reference(), &mut |parameter| {
        names.insert(parameter.item.0);
    });
    names
}

/// `visit` receives each type parameter that a type at `parent` can name, those
/// of the innermost declaration first. A name refers to the first type
/// parameter that has it.
fn type_parameters_around_type<'a>(
    parent: &TypeAnnotationParent<'a>,
    visit: &mut dyn FnMut(&'a WithSpan<TypeParameterNameWrapper>),
) {
    match parent {
        TypeAnnotationParent::FieldParent(field) => {
            parameters(field.inner.parent_type_parameters.as_ref()).for_each(visit);
        }
        TypeAnnotationParent::SelectableDeclaration(field) => {
            SelectingDeclaration::Selectable(field.inner)
                .declared_type_parameters()
                .for_each(visit);
        }
        TypeAnnotationParent::VariableDeclaration(variable) => {
            declarations_around_variable(variable, &mut |declaration| {
                declaration.declared_type_parameters().for_each(&mut *visit);
            });
        }
        TypeAnnotationParent::RecordKeyDeclaration(key) => {
            entity_type_parameters(key.parent.parent.parent.inner).for_each(visit);
        }
        TypeAnnotationParent::WrappedTypeItem(item) => {
            let entity = match item.parent.parent.parent.reference() {
                WrappedTypeParent::Struct(entity) => entity.inner,
                WrappedTypeParent::Variant(variant) => variant.parent.parent.parent.inner,
            };
            entity_type_parameters(entity).for_each(visit);
        }
        TypeAnnotationParent::TypeArgumentSlot(slot) => match slot.parent.parent.reference() {
            TypeArgumentListParent::TypeAnnotation(annotation) => {
                type_parameters_around_type(annotation.parent.reference(), visit);
            }
            TypeArgumentListParent::Selection(selection) => {
                declarations_around_item(selection.parent.reference(), &mut |declaration| {
                    declaration.declared_type_parameters().for_each(&mut *visit);
                });
            }
        },
        TypeAnnotationParent::Entity(value) => {
            declarations_around_value(value.parent.reference(), &mut |declaration| {
                declaration.declared_type_parameters().for_each(&mut *visit);
            });
        }
        TypeAnnotationParent::Variant(value) => {
            declarations_around_value(value.parent.reference(), &mut |declaration| {
                declaration.declared_type_parameters().for_each(&mut *visit);
            });
        }
    }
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

/// The type parameters that a type in a value at `parent` can name.
pub(crate) fn type_parameters_around_value(
    parent: &NonConstantValueParent<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = IndexSet::new();
    declarations_around_value(parent, &mut |declaration| {
        names.extend(declaration.type_parameters());
    });
    names
}

fn entity_type_parameters(
    entity: &EntityDeclaration,
) -> impl Iterator<Item = &WithSpan<TypeParameterNameWrapper>> {
    entity
        .type_parameters
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
}

pub(crate) fn parameters(
    list: Option<&Result<WithSpan<Box<TypeParameterList>>, ()>>,
) -> impl Iterator<Item = &WithSpan<TypeParameterNameWrapper>> {
    list.into_iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
}

/// `visit` receives each `fn` that contains a selection at `parent`,
/// innermost first, and then the field that contains it.
fn declarations_around_item<'a>(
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

fn declarations_around_body<'a>(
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
