use std::collections::BTreeMap;

use common_lang_types::{TypeParameterName, VariableName};
use indexmap::{IndexMap, IndexSet};
use isograph_parser::{
    ArgumentListParent, EntityDeclaration, EntityNameWrapperParent, EntityNameWrapperPath,
    IsographFieldDirectiveListParent, IsographResolutionNode as Node, LoadableDeclarationParent,
    LoadableDeclarationPath, NonConstantValueParent, SelectableDeclaration, SelectionBodyParent,
    SelectionItemParent, SelectionSetParent, TypeAnnotationParent, TypeAnnotationPath,
    TypeArgumentListParent, TypeParameterList, TypeParameterNameWrapper, VariableDeclaration,
    VariableDeclarationList, VariableDeclarationListParent, VariableDeclarationPath,
    VariableNameWrapperParent, VariableNameWrapperPath, WrappedTypeParent, complete,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::growing_argument::enclosing_argument;
use crate::validation::variable_name_error;
use crate::{CompilationProfile, IsographDb, LiteralSpan, parsed_iso_literal};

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

/// A name refers to the first parameter that has it, those of the innermost
/// declaration first.
fn declaration_of_used_variable<'p, 'a>(
    name: VariableName,
    parent: &'p NonConstantValueParent<'a>,
) -> Option<(SelectingDeclaration<'p, 'a>, &'a VariableDeclaration)> {
    declarations_around_value(parent)
        .flat_map(|declaration| {
            declaration
                .variables()
                .map(move |variable| (declaration, variable))
        })
        .find(|(_, variable)| variable.name.item.0 == name)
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
    let declarations = declarations_around_value(parent).collect::<Vec<_>>();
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
    let name = path.inner.0;
    declarations_around_item(selection.parent.reference())
        .all(|declaration| {
            declaration
                .every_variable()
                .is_some_and(|mut variables| variables.all(|variable| variable.name.item.0 != name))
        })
        .to_option()
        .map(|()| name)
}

/// A declaration whose parameters its selection can use.
#[derive(Clone, Copy)]
enum SelectingDeclaration<'p, 'a> {
    Selectable(&'a SelectableDeclaration),
    Loadable(&'p LoadableDeclarationPath<'a>),
}

impl<'a> SelectingDeclaration<'_, 'a> {
    /// The innermost declaration around this one.
    fn enclosing(self) -> Option<Self> {
        match self {
            Self::Selectable(_) => None,
            Self::Loadable(loadable) => match loadable.parent.reference() {
                LoadableDeclarationParent::Literal(_) => None,
                LoadableDeclarationParent::Selection(parent) => {
                    declaration_around_item(parent).wrap_some()
                }
            },
        }
    }

    fn variable_definitions(self) -> Option<&'a WithSpan<VariableDeclarationList>> {
        match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable.inner.variable_definitions.as_ref().ok(),
        }
    }

    fn variables(self) -> impl Iterator<Item = &'a VariableDeclaration> {
        parsed_variables(self.variable_definitions()).map(|variable| variable.item.reference())
    }

    /// `None` when text of the parameters did not parse.
    fn every_variable(self) -> Option<impl Iterator<Item = &'a VariableDeclaration>> {
        let list = match self {
            Self::Selectable(field) => field.variable_definitions.as_ref(),
            Self::Loadable(loadable) => loadable
                .inner
                .variable_definitions
                .as_ref()
                .ok()?
                .wrap_some(),
        };
        complete(list.into_iter().flat_map(|list| list.item.0.iter()))?;
        self.variables().wrap_some()
    }

    fn declared_type_parameters(
        self,
    ) -> impl Iterator<Item = &'a WithSpan<TypeParameterNameWrapper>> {
        let (of_parent, own) = match self {
            Self::Selectable(field) => (
                field.parent_type_parameters.as_ref(),
                field.type_parameters.as_ref(),
            ),
            Self::Loadable(loadable) => (None, loadable.inner.type_parameters.as_ref()),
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
    type_parameters_around_type(annotation.parent.reference())
        .find(|parameter| parameter.item.0 == name)
}

/// Maps each use of a parameter and of a type parameter in the literal to the
/// name in its declaration.
#[memo]
pub fn parameter_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    iso_literal_text: String,
) -> BTreeMap<LiteralSpan, LiteralSpan> {
    let mut uses = BTreeMap::new();
    parsed_iso_literal(db, iso_literal_text).for_each_path(|path| {
        let declared = match path.item.reference() {
            Node::VariableNameWrapper(name) => match name.parent {
                VariableNameWrapperParent::Usage(_) => {
                    variable_for_path(name).map(|variable| variable.name.location)
                }
                VariableNameWrapperParent::Declaration(_) => None,
            },
            Node::EntityNameWrapper(name) => {
                type_parameter_for_path(name).map(|parameter| parameter.location)
            }
            _ => None,
        };
        uses.extend(declared.map(|declared| (LiteralSpan(path.location), LiteralSpan(declared))));
    });
    uses
}

/// The names of the type parameters that the type at `annotation` can name.
pub fn type_parameters_for_annotation(
    annotation: &TypeAnnotationPath<'_>,
) -> IndexSet<TypeParameterName> {
    type_parameters_around_type(annotation.parent.reference())
        .map(|parameter| parameter.item.0)
        .collect()
}

/// The type parameters that a type at `parent` can name, those of the innermost
/// declaration first. A name refers to the first type parameter that has it.
fn type_parameters_around_type<'p, 'a>(
    parent: &'p TypeAnnotationParent<'a>,
) -> Box<dyn Iterator<Item = &'a WithSpan<TypeParameterNameWrapper>> + 'p> {
    let innermost = match parent {
        TypeAnnotationParent::FieldParent(field) => {
            return parameters(field.inner.parent_type_parameters.as_ref()).boxed();
        }
        TypeAnnotationParent::RecordKeyDeclaration(key) => {
            return entity_type_parameters(key.parent.parent.parent.inner).boxed();
        }
        TypeAnnotationParent::WrappedTypeItem(item) => {
            let entity = match item.parent.parent.parent.reference() {
                WrappedTypeParent::Struct(entity) => entity.inner,
                WrappedTypeParent::Variant(variant) => variant.parent.parent.parent.inner,
            };
            return entity_type_parameters(entity).boxed();
        }
        TypeAnnotationParent::SelectableDeclaration(field) => {
            SelectingDeclaration::Selectable(field.inner).wrap_some()
        }
        TypeAnnotationParent::VariableDeclaration(variable) => {
            declaration_of_variable(variable).wrap_some()
        }
        TypeAnnotationParent::TypeArgumentSlot(slot) => match slot.parent.parent.reference() {
            TypeArgumentListParent::TypeAnnotation(annotation) => {
                return type_parameters_around_type(annotation.parent.reference());
            }
            TypeArgumentListParent::Selection(selection) => {
                declaration_around_item(selection.parent.reference()).wrap_some()
            }
        },
        TypeAnnotationParent::Entity(value) => declaration_around_value(value.parent.reference()),
        TypeAnnotationParent::Variant(value) => declaration_around_value(value.parent.reference()),
    };
    declarations_from(innermost)
        .flat_map(SelectingDeclaration::declared_type_parameters)
        .boxed()
}

/// The type parameters that a type in a selection at `parent` can name.
pub(crate) fn type_parameters_in_scope(
    parent: &SelectionItemParent<'_>,
) -> IndexSet<TypeParameterName> {
    declarations_around_item(parent)
        .flat_map(SelectingDeclaration::declared_type_parameters)
        .map(|parameter| parameter.item.0)
        .collect()
}

/// The type parameters that a type in a value at `parent` can name.
pub(crate) fn type_parameters_around_value(
    parent: &NonConstantValueParent<'_>,
) -> IndexSet<TypeParameterName> {
    declarations_around_value(parent)
        .flat_map(SelectingDeclaration::declared_type_parameters)
        .map(|parameter| parameter.item.0)
        .collect()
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

pub(crate) fn parsed_variables(
    list: Option<&WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = &WithSpan<VariableDeclaration>> {
    list.into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
}

/// Each `fn` that contains a selection at `parent`, innermost first, and then
/// the field that contains it.
fn declarations_around_item<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> impl Iterator<Item = SelectingDeclaration<'p, 'a>> {
    declarations_from(declaration_around_item(parent).wrap_some())
}

fn declarations_around_value<'p, 'a>(
    parent: &'p NonConstantValueParent<'a>,
) -> impl Iterator<Item = SelectingDeclaration<'p, 'a>> {
    declarations_from(declaration_around_value(parent))
}

fn declarations_from<'p, 'a>(
    innermost: Option<SelectingDeclaration<'p, 'a>>,
) -> impl Iterator<Item = SelectingDeclaration<'p, 'a>> {
    std::iter::successors(innermost, |declaration| declaration.enclosing())
}

fn declaration_around_item<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> SelectingDeclaration<'p, 'a> {
    match parent {
        SelectionItemParent::AliasedSelection(selection) => {
            match selection.parent.parent.parent.reference() {
                SelectionSetParent::SelectableDeclaration(field) => {
                    SelectingDeclaration::Selectable(field.inner)
                }
                SelectionSetParent::Selection(parent) => declaration_around_body(parent),
                SelectionSetParent::VariantSelection(variant) => {
                    declaration_around_item(variant.parent.reference())
                }
                SelectionSetParent::Item(parent) => declaration_around_item(parent),
            }
        }
        SelectionItemParent::Loadable(loadable) => SelectingDeclaration::Loadable(loadable),
    }
}

fn declaration_around_body<'p, 'a>(
    parent: &'p SelectionBodyParent<'a>,
) -> SelectingDeclaration<'p, 'a> {
    match parent {
        SelectionBodyParent::Field(selection) => {
            declaration_around_item(selection.parent.reference())
        }
        SelectionBodyParent::MatchArm(arm) => {
            declaration_around_body(arm.parent.parent.parent.reference())
        }
    }
}

fn declaration_of_variable<'p, 'a>(
    variable: &'p VariableDeclarationPath<'a>,
) -> SelectingDeclaration<'p, 'a> {
    match variable.parent.parent.parent.reference() {
        VariableDeclarationListParent::SelectableDeclaration(field) => {
            SelectingDeclaration::Selectable(field.inner)
        }
        VariableDeclarationListParent::Loadable(loadable) => {
            SelectingDeclaration::Loadable(loadable)
        }
    }
}

/// `None` in a directive of an entity, a record key or a variant.
fn declaration_around_value<'p, 'a>(
    parent: &'p NonConstantValueParent<'a>,
) -> Option<SelectingDeclaration<'p, 'a>> {
    match enclosing_argument(parent).parent.parent.parent.reference() {
        ArgumentListParent::Selection(selection) => {
            declaration_around_item(selection.parent.reference())
        }
        ArgumentListParent::IsographFieldDirective(directive) => {
            match directive.parent.parent.reference() {
                IsographFieldDirectiveListParent::SelectableDeclaration(field) => {
                    SelectingDeclaration::Selectable(field.inner)
                }
                IsographFieldDirectiveListParent::VariantSelection(selection) => {
                    declaration_around_item(selection.parent.reference())
                }
                IsographFieldDirectiveListParent::Selection(selection) => {
                    declaration_around_item(selection.parent.reference())
                }
                IsographFieldDirectiveListParent::VariableDeclaration(variable) => {
                    declaration_of_variable(variable)
                }
                IsographFieldDirectiveListParent::EntityDeclaration(_)
                | IsographFieldDirectiveListParent::RecordKeyDeclaration(_)
                | IsographFieldDirectiveListParent::VariantDeclaration(_) => return None,
            }
        }
    }
    .wrap_some()
}
