mod accepted_directives;
mod expected_enum;
mod extra_arguments;
mod missing_field;
mod opaque_selection;

pub(crate) use accepted_directives::check_directives;
pub use accepted_directives::directives_to_add;
pub(crate) use expected_enum::{EnumSelection, NonEnumType, TypeSource, expected_enum_message};
pub(crate) use extra_arguments::extra_argument_removal;
use missing_field::closed_selection;
pub(crate) use missing_field::{ReplaceableSelection, field_to_create, selections_in_other_fields};
pub(crate) use opaque_selection::SELECTION_ON_OPAQUE_TYPE;
use opaque_selection::selection_set_removal;

use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, EntityName, RelatedInformation, RelativePathToSourceFile, SelectableName,
    VariableName, VariantName,
};
use indexmap::IndexSet;
use indexmap::set::Slice;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use iso_types::{
    FieldOwner, FieldType, IsoType, OpaqueBuiltIn, SelectableKey, field_key, root_type,
};
use iso_value_check::MemberNames;
use isograph_parser::{
    AliasedSelection, ArmPattern, Boolean, EntityDeclaration, EntityNameWrapper, IsoLiteralItem,
    IsographResolutionNode as Node, LoadableDeclaration, MatchArms, ParsedIsoLiteral,
    SelectableDeclaration, Selection, SelectionBody, SelectionItem, SelectionSet,
    UnparsedChunkItems, Unwrap, UnwrapForm, UnwrapParent, VariableDeclarationList, complete,
    every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{
    Callee, EnclosingSets, FieldCallee, Scope, SelectionOwner, check_arguments,
};
use crate::declaration::{
    check_type_parameter, declaration_errors, resolve_type_with, undefined_entity_message,
    unwrappable_error,
};
use crate::declaration_index::{
    definitions_of_entity, entity_names_ignoring_case, field_names_ignoring_case,
};
use crate::directive_set::provided_directive_of;
use crate::entity_definition::{
    CanBeUnwrapped, EntityDefinitionId, can_be_unwrapped, declared_type,
};
use crate::entry_layers::{LayersToRemove, ParentType};
use crate::field_declaration::{
    argument_definitions, field_header_check, field_literal, span_of_parameter,
};
use crate::globals::{global_type, reachable_globals};
use crate::growing_argument::growing_argument_errors;
use crate::plugin::{PluginFieldId, PluginKeyId};
use crate::resolve_selection::{
    definitions_of_field, definitions_on, earlier_definitions, enum_variants, resolve_selection,
    resolve_variant,
};
use crate::schema::{
    EntityKeyword, declared_keys, keyword_of_declaration, literal_context, literal_item,
};
use crate::selectable_definition::{
    SelectableDefinitionId, field_target, parameter_errors, selectable_parameters,
};
use crate::self_selection::self_selection_errors;
use crate::type_parameter_for_path::{
    parameter_uses, parameters, parsed_variables, undeclared_variable,
};
use crate::{
    ClientId, CompilationProfile, FileSpan, IsographDb, LiteralEdit, LiteralId, LiteralSpan,
    QuickFix, iso_literal, iso_literal_starts_in_file, parsed_iso_literal, written_field_name,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "Record keys")]
    RecordKey,
    #[strum(to_string = "Enum variants")]
    Variant,
    #[strum(to_string = "Parameters")]
    Parameter,
    #[strum(to_string = "`field` declarations")]
    Field,
    #[strum(to_string = "`fn` declarations")]
    Loadable,
    #[strum(to_string = "Selections")]
    Selection,
}

#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<Diagnostic<FileSpan>>> {
    iso_literal_starts_in_file(db, client, path)
        .as_ref()?
        .iter()
        .enumerate()
        .flat_map(|(index, start)| {
            let literal = LiteralId {
                client,
                path,
                index,
            };
            let start = start.dereference();
            iso_literal_validation_errors(db, literal)
                .iter()
                .map(move |error| error.clone().map_location(|span| span.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_validation_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Vec<Diagnostic<LiteralSpan>> {
    let source = iso_literal(db, literal)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its file");
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    parsed
        .declaration()
        .into_iter()
        .flat_map(|item| {
            let text = source.iso_literal_text.as_str();
            item_validation_errors(db, literal, text, item, parsed)
        })
        .collect()
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = Diagnostic<LiteralSpan>> + 'a>;

fn removal(span: Span, title: StringKey) -> QuickFix {
    QuickFix::EditLiteral(LiteralEdit {
        title,
        span: LiteralSpan(span),
        replacement: "".intern(),
    })
}

pub(crate) fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<()> {
    let mut definitions = definitions_of_field(db, client, field).into_iter();
    let first = definitions.next()?;
    definitions.next().is_none().to_option()?;
    let Some(literal) = first.literal() else {
        return ().wrap_some();
    };
    let source = literal_item(db, literal)?;
    let parsed = parsed_iso_literal(db, source.text.to_owned());
    let selection_set = source
        .field()
        .and_then(|field| field.item.selection_set.as_ref());
    let is_after_head = |error: &Diagnostic<LiteralSpan>| {
        selection_set.is_some_and(|set| error.location.0.start > set.location.start)
    };
    (parsed.extra().is_none() && parsed.errors.iter().all(is_after_head)).to_option()
}

fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    literal: LiteralId,
    text: &'a str,
    item: &'a IsoLiteralItem,
    parsed: &'a ParsedIsoLiteral,
) -> ValidationErrors<'a> {
    let client = literal.client;
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => {
            let duplicate = duplicate_entity_error(db, literal, declaration.name);
            let members = if duplicate.is_none()
                && let Some(parent) = declared_type(db, client, declaration.name.item.0)
            {
                let parent = IsoType::Entity(parent.clone());
                declared_keys(declaration)
                    .flat_map(|key| {
                        let name = key.key.map(|key| key.0.unchecked_conversion());
                        repeated_definition_errors(db, literal, parent.reference(), name)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let mut errors = duplicate
                .or_else(|| entity_case_error(db, literal, declaration.name))
                .into_iter()
                .chain(declaration_errors(db, client, declaration))
                .chain(members)
                .collect::<Vec<_>>();
            if let Some(list) = declaration.directive_set.as_ref() {
                let keyword = keyword_of_declaration(declaration);
                let target = DirectiveTarget::Entity(keyword);
                check_directives(db, client, target, list.item.reference(), &mut |error| {
                    errors.push(error);
                });
            }
            errors.extend(provided_error(db, literal, declaration));
            if errors.is_empty() {
                errors.extend(unwrappable_error(declaration));
            }
            errors.into_iter().boxed()
        }
        IsoLiteralItem::Selectable(declaration) => {
            let mut errors = Vec::new();
            check_parameter_directives(
                db,
                client,
                declaration.variable_definitions.as_ref(),
                &mut |error| errors.push(error),
            );
            if let Some(list) = declaration.directive_set.as_ref() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Field,
                    list.item.reference(),
                    &mut |error| errors.push(error),
                );
            }
            selectable_declaration_errors(db, literal, text, declaration, parsed)
                .chain(errors)
                .boxed()
        }
        IsoLiteralItem::Loadable(declaration) => {
            loadable_errors(db, literal, text, declaration, parsed).boxed()
        }
    };
    standalone_declaration_error(db, literal, item, parsed)
        .into_iter()
        .chain(errors)
        .boxed()
}

fn standalone_declaration_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    item: &IsoLiteralItem,
    parsed: &ParsedIsoLiteral,
) -> Option<Diagnostic<LiteralSpan>> {
    if literal_context(db, literal).is_some() {
        return None;
    }
    let message = match item {
        IsoLiteralItem::Entity(declaration) => {
            if declaration.body.is_some() {
                return None;
            }
            let Ok(None) = provided_directive_of(declaration) else {
                return None;
            };
            "An opaque entity needs a host type. Declare it in an embedded iso call."
        }
        IsoLiteralItem::Selectable(_) => {
            "A field needs a resolver. Declare it in an embedded iso call."
        }
        IsoLiteralItem::Loadable(_) => {
            "A function needs a host expression to expose its plan. Declare it in an embedded iso call."
        }
    };
    let keyword = parsed.keyword.as_ref()?;
    Diagnostic::new(message, LiteralSpan(keyword.location)).wrap_some()
}

fn loadable_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    text: &str,
    declaration: &LoadableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = Diagnostic<LiteralSpan>> + use<TProfile> {
    let mut problems = Vec::new();
    undeclared_variable_errors(SelectionOwner::Loadable, parsed, &mut |error| {
        problems.push(error);
    });
    let layer_errors = LayerErrors::of_literal(db, literal.client, parsed, &mut |error| {
        problems.push(error);
    });
    if let Ok(selection) = declaration.selection.as_ref() {
        check_names_in_item(db, literal, selection.item.reference(), &mut |error| {
            problems.push(error);
        });
    }
    validate_loadable(
        db,
        literal,
        Scope {
            owner: SelectionOwner::Loadable,
            type_parameters: Slice::new(),
            variables: &[],
            enclosing_sets: EnclosingSets::EachIsClosed,
        },
        ParentType::of_record(FieldType::from(root_type())).reference(),
        declaration,
        Surroundings {
            text,
            layer_errors,
            set: None,
            extra: parsed.extra(),
        },
        &mut |error| problems.push(error),
    );
    unused_parameter_errors(db, text, parsed, &mut |error| problems.push(error));
    problems.extend(global_type_errors(
        db,
        literal,
        text,
        SelectionOwner::Loadable,
        declaration.keyword.location,
    ));
    let directives = declaration
        .selection
        .as_ref()
        .ok()
        .and_then(|selection| selection.item.directive_set());
    if let Some(list) = directives {
        check_directives(
            db,
            literal.client,
            DirectiveTarget::Loadable,
            list.item.reference(),
            &mut |error| problems.push(error),
        );
    }
    problems.into_iter()
}

fn global_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    text: &str,
    owner: SelectionOwner<'_>,
    location: Span,
) -> impl Iterator<Item = Diagnostic<LiteralSpan>> {
    let client = literal.client;
    let place = move |field: Option<SelectableKey>| match field {
        Some(field) => format!("`{}`", written_field_name(db, client, field)),
        None => format!("`{owner}`"),
    };
    let parameter = move |name: VariableName, type_: &IsoType, field: Option<SelectableKey>| {
        let (literal, text) = match field {
            Some(field) => field_literal(db, client, field).map(|field| (field.id, field.text))?,
            None => (literal, text),
        };
        let parameter = parsed_iso_literal(db, text.to_owned())
            .parameters()
            .filter(|parameter| parameter.name.item.0 == name)
            .find(|parameter| global_type(db, client, parameter).as_ref() == type_.wrap_some())?;
        RelatedInformation {
            message: "A parameter with one of the types.",
            literal,
            span: LiteralSpan(parameter.name.location),
        }
        .wrap_some()
    };
    reachable_globals(db, client, text.to_owned())
        .iter()
        .filter_map(move |(name, types)| {
            let mut types = types.iter();
            let (first, first_field) = types.next()?;
            let (second, second_field) = types.next()?;
            Diagnostic {
                related_information: [(first, first_field), (second, second_field)]
                    .into_iter()
                    .filter_map(|(type_, field)| {
                        parameter(name.dereference(), type_, field.dereference())
                    })
                    .collect(),
                ..Diagnostic::new(
                    format!(
                        "The global `{name}` has the type `{first}` in {} and the type `{second}` in {}. A field or a `fn` can reach only one type for each global.",
                        place(first_field.dereference()),
                        place(second_field.dereference())
                    ),
                    LiteralSpan(location),
                )
            }
            .wrap_some()
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LayerErrors {
    Reported,
    /// The type of an unwrap or of the parent of a selection is not known.
    NotReported,
}

impl LayerErrors {
    fn of_literal<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        parsed: &ParsedIsoLiteral,
        report: &mut impl FnMut(Diagnostic<LiteralSpan>),
    ) -> Self {
        match check_unwraps(db, client, parsed, report) {
            Some(()) => Self::Reported,
            None => Self::NotReported,
        }
    }
}

#[derive(Clone, Copy)]
struct Surroundings<'a> {
    text: &'a str,
    layer_errors: LayerErrors,
    set: Option<&'a SelectionSet>,
    extra: Option<&'a WithSpan<UnparsedChunkItems>>,
}

fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: &ParentType,
    loadable: &LoadableDeclaration,
    surroundings: Surroundings<'_>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let client = literal.client;
    let mut type_parameters = scope
        .type_parameters
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    parameters(loadable.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, report);
    });
    let scope = Scope {
        type_parameters: type_parameters.as_slice(),
        ..scope
    };
    let list = loadable.variable_definitions.as_ref().ok();
    parsed_variables(list).for_each(|variable| {
        let _ = resolve_type_with(
            db,
            client,
            scope.type_parameters,
            variable.item.type_.reference(),
            report,
        );
    });
    let enclosing = scope.variables.iter().map(|variable| variable.name);
    parameter_errors(
        scope.owner.reference(),
        enclosing,
        scope.type_parameters,
        selectable_parameters(scope.type_parameters, list).as_slice(),
    )
    .into_iter()
    .filter_map(|(part, message)| {
        Diagnostic::new(message, span_of_parameter(list?, part)?).wrap_some()
    })
    .for_each(&mut *report);
    check_parameter_directives(db, client, list, report);
    let Ok(selection) = loadable.selection.as_ref() else {
        return;
    };
    let own = argument_definitions(db, client, scope.type_parameters, parsed_variables(list));
    // The first variable with a name is that of the nearest declaration.
    let variables = [own.as_slice(), scope.variables].concat();
    validate_item(
        db,
        literal,
        Scope {
            variables: variables.as_slice(),
            ..scope
        },
        parent.inside_fn().reference(),
        selection.as_ref().map(Box::as_ref),
        surroundings,
        report,
    );
}

fn undeclared_variable_errors(
    owner: SelectionOwner,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    parsed.for_each_path(|path| {
        if let Node::VariableNameWrapper(name) = path.item.reference()
            && let Some(variable) = undeclared_variable(name)
        {
            report(Diagnostic::new(
                format!("Undeclared variable `{variable}` in `{owner}`."),
                LiteralSpan(path.location),
            ));
        }
    });
}

/// `None` if it reports an error, if text in the parentheses did not parse or if
/// a directive of a type did not. An entry can refer to such a type, so the
/// entries cannot be checked then.
fn check_unwraps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<()> {
    let mut every_type_is_valid = ().wrap_some();
    let mut introduced_names = Vec::new();
    parsed.for_each_path(|path| {
        let Node::Unwrap(unwrap) = path.item else {
            return;
        };
        let Unwrap { name, form } = unwrap.inner;
        if let UnwrapForm::Names(names) = form.item.reference()
            && complete(names.0.reference()).is_none()
        {
            every_type_is_valid = None;
        }
        let location = LiteralSpan(name.location);
        let name = name.item.0;
        let can_be_unwrapped = can_be_unwrapped(db, client, name).dereference();
        if let Some(Err(())) = can_be_unwrapped {
            every_type_is_valid = None;
        }
        let mut report = |error| {
            every_type_is_valid = None;
            report(error);
        };
        match can_be_unwrapped {
            Some(Ok(CanBeUnwrapped::Allowed) | Err(())) => {}
            Some(Ok(CanBeUnwrapped::NotAllowed)) => report(Diagnostic::new(
                format!("Expected `Cell` or an enum with `@unwrappable`, found `{name}`."),
                location,
            )),
            None => {
                if let Some(message) = undefined_entity_message(db, client, name) {
                    report(Diagnostic::new(message, location));
                }
            }
        }
        let UnwrapForm::Names(names) = form.item.reference() else {
            return;
        };
        items_that_parsed(names.0.reference())
            .filter(|introduced| introduced.item.0 == "_")
            .for_each(|introduced| {
                report(Diagnostic::new(
                    "The name `_` is not allowed here.",
                    LiteralSpan(introduced.location),
                ));
            });
        let Some(names) = every_item(names.0.reference()) else {
            return;
        };
        let [introduced] = names.as_slice() else {
            report(Diagnostic::new(
                format!("Expected one name, found {}.", names.len()),
                location,
            ));
            return;
        };
        if introduced.item.0 == "_" {
            return;
        }
        let end_of_scope = match unwrap.parent.reference() {
            UnwrapParent::UnwrappedSelection(unwrapped) => {
                match unwrapped.inner.selection.as_ref() {
                    Ok(selection) => selection.location.end,
                    Err(()) => unwrapped.inner.unwraps.last().location.end,
                }
            }
            UnwrapParent::SelectableDeclaration(_) => u32::MAX,
        };
        let is_declared = introduced_names
            .iter()
            .any(|(other, end)| *other == introduced.item.0 && *end > introduced.location.start);
        if is_declared {
            report(Diagnostic::new(
                format!(
                    "The name `*{}` is declared more than once.",
                    introduced.item.0
                ),
                LiteralSpan(introduced.location),
            ));
        }
        introduced_names.push((introduced.item.0, end_of_scope));
    });
    every_type_is_valid
}

fn unused_parameter_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    text: &str,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let used = parameter_uses(db, text.to_owned())
        .values()
        .map(|declared| declared.0)
        .collect::<BTreeSet<_>>();
    parsed.for_each_path(|path| {
        let Node::LoadableDeclaration(loadable) = path.item else {
            return;
        };
        if loadable.inner.selection.is_err() {
            return;
        }
        let type_parameters = parameters(loadable.inner.type_parameters.as_ref())
            .map(|parameter| parameter.item.0.with_span(parameter.location));
        unused_names(type_parameters, used.reference())
            .map(|name| {
                Diagnostic::new(
                    format!("The type parameter `{}` is not used.", name.item),
                    LiteralSpan(name.location),
                )
            })
            .for_each(&mut *report);
        let variables = parsed_variables(loadable.inner.variable_definitions.as_ref().ok())
            .map(|variable| variable.item.name.map(|name| name.0));
        unused_names(variables, used.reference())
            .map(|name| {
                Diagnostic::new(
                    format!("The parameter `{}` is not used.", name.item),
                    LiteralSpan(name.location),
                )
            })
            .for_each(&mut *report);
    });
}

fn unused_names<TName: Copy + Ord>(
    names: impl Iterator<Item = WithSpan<TName>>,
    used: &BTreeSet<Span>,
) -> impl Iterator<Item = WithSpan<TName>> {
    let mut first_locations = BTreeMap::new();
    names.filter(move |name| {
        let first = first_locations.entry(name.item).or_insert(name.location);
        !used.contains(first)
    })
}

fn provided_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    declaration: &EntityDeclaration,
) -> Option<Diagnostic<LiteralSpan>> {
    if declaration.body.is_some() {
        return None;
    }
    let directive = provided_directive_of(declaration).ok()??;
    let name = declaration.name.item.0;
    let message = if literal_context(db, literal).is_some() {
        format!(
            "The iso call gives `{name}` its type, so the directive `@provided` cannot be used here."
        )
    } else if OpaqueBuiltIn::of_entity(name).is_none() {
        format!("The host language does not provide a type for `{name}`.")
    } else {
        return None;
    };
    Diagnostic::new(message, LiteralSpan(directive.location)).wrap_some()
}

fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<Diagnostic<LiteralSpan>> {
    let definitions = definitions_of_entity(db, literal.client, name.item.0);
    let first = definitions.first()?.dereference();
    if first.literal() == literal.wrap_some() {
        return None;
    }
    let message = format!("Entity `{}` is defined more than once.", name.item.0);
    earlier_entity_error(db, message, first, LiteralSpan(name.location))
}

fn earlier_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    message: String,
    earlier: EntityDefinitionId,
    location: LiteralSpan,
) -> Option<Diagnostic<LiteralSpan>> {
    match earlier {
        EntityDefinitionId::Plugin(plugin) => Diagnostic::new(
            format!("{message} The earlier definition is in the plugin `{plugin}`."),
            location,
        ),
        EntityDefinitionId::ReadOnly(earlier) | EntityDefinitionId::Literal(earlier) => {
            let name = literal_item(db, earlier)?.entity()?.item.name;
            Diagnostic {
                related_information: earlier_declaration(EARLIER_ENTITY, earlier, name.location)
                    .wrap_vec(),
                ..Diagnostic::new(message, location)
            }
        }
    }
    .wrap_some()
}

pub fn entities_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = (EntityName, EntityDefinitionId)> {
    entity_names_ignoring_case(db, client, name)
        .iter()
        .flat_map(move |name| {
            let definitions = definitions_of_entity(db, client, name.dereference());
            definitions.iter().map(move |definition| (definition, name))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|(definition, name)| (name.dereference(), definition.dereference()))
}

pub fn fields_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: FieldOwner,
    name: SelectableName,
) -> impl Iterator<Item = (SelectableKey, SelectableDefinitionId)> {
    field_names_ignoring_case(db, client, entity, name)
        .iter()
        .copied()
        .flat_map(|name| {
            definitions_on(db, client, entity, name).filter_map(move |(id, parent)| {
                let start = match id.literal() {
                    None => None,
                    Some(literal) => {
                        let mut names = literal_item(db, literal)?.selectable_names(name);
                        names.next()?.start.wrap_some()
                    }
                };
                ((id, start, name), field_key(name, parent)).wrap_some()
            })
        })
        .filter(|(_, key)| key.entity() == entity)
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .map(|((id, _, _), key)| (key, id))
}

fn entity_case_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<Diagnostic<LiteralSpan>> {
    let own = name.item.0;
    let (other, earlier) = entities_ignoring_case(db, literal.client, own)
        .take_while(|(_, earlier)| earlier.literal() != literal.wrap_some())
        .find(|(other, _)| other.dereference() != own)?;
    let message = format!("The names of the entities `{own}` and `{other}` differ only in case.");
    earlier_entity_error(db, message, earlier, LiteralSpan(name.location))
}

fn repeated_definition_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parent: &IsoType,
    name: WithSpan<SelectableName>,
) -> Vec<Diagnostic<LiteralSpan>> {
    let location = LiteralSpan(name.location);
    let name = name.item;
    let key = field_key(name, parent);
    let error =
        |message: String, earlier: SelectableDefinitionId, name: SelectableName| match earlier {
            SelectableDefinitionId::PluginKey(PluginKeyId { plugin, .. })
            | SelectableDefinitionId::Plugin(PluginFieldId { plugin, .. }) => Diagnostic::new(
                format!("{message} The earlier definition is in the plugin `{plugin}`."),
                location,
            ),
            SelectableDefinitionId::Literal(earlier) => Diagnostic {
                related_information: earlier_selectable(db, earlier, name).into_iter().collect(),
                ..Diagnostic::new(message, location)
            },
        };
    let duplicates = earlier_definitions(db, literal, parent, name)
        .map(|earlier| {
            let message = format!("Field `{parent}.{name}` is defined more than once.");
            error(message, earlier, name)
        })
        .collect::<Vec<_>>();
    if !duplicates.is_empty() {
        return duplicates;
    }
    let id = SelectableDefinitionId::Literal(literal);
    fields_ignoring_case(db, literal.client, key.entity(), name)
        .take_while(|definition| definition.dereference() != (key, id))
        .find(|(other, _)| other.selectable != name)
        .map(|(other, earlier)| {
            let message = format!(
                "The names of the fields `{parent}.{name}` and `{}` differ only in case.",
                written_field_name(db, literal.client, other)
            );
            error(message, earlier, other.selectable)
        })
        .into_iter()
        .collect()
}

fn earlier_selectable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: SelectableName,
) -> Option<RelatedInformation> {
    let source = literal_item(db, literal)?;
    let message = if matches!(source.item, IsoLiteralItem::Entity(_)) {
        "The earlier declaration, a member of a struct."
    } else {
        "The earlier declaration, a `field` literal."
    };
    let location = source.selectable_names(name).next()?;
    earlier_declaration(message, literal, location).wrap_some()
}

const EARLIER_ENTITY: &str = "The earlier declaration.";

fn earlier_declaration(
    message: &'static str,
    literal: LiteralId,
    name: Span,
) -> RelatedInformation {
    RelatedInformation {
        message,
        literal,
        span: LiteralSpan(name),
    }
}

fn selectable_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    text: &str,
    declaration: &SelectableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = Diagnostic<LiteralSpan>> {
    let client = literal.client;
    let mut problems = Vec::new();
    let (parent, parameters) = field_header_check(db, client, declaration, &mut |error| {
        problems.push(error);
    });
    if let Some(parent) = parent.as_ref() {
        let name = declaration.name.map(|name| name.0);
        problems.extend(repeated_definition_errors(db, literal, parent, name));
    }
    let owner = SelectionOwner::Field(declaration);
    let variables = declaration.variable_definitions.as_ref();
    let layer_errors =
        LayerErrors::of_literal(db, client, parsed, &mut |error| problems.push(error));
    let Some(selection_set) = declaration.selection_set.as_ref() else {
        return problems.into_iter();
    };
    undeclared_variable_errors(owner, parsed, &mut |error| problems.push(error));
    unused_parameter_errors(db, text, parsed, &mut |error| problems.push(error));
    problems.extend(global_type_errors(
        db,
        literal,
        text,
        owner,
        declaration.name.location,
    ));
    if let Some(parent) = parent {
        let key = field_key(declaration.name.item.0, parent.reference());
        let record = FieldType::from(parent);
        let variables = argument_definitions(
            db,
            client,
            parameters.as_slice(),
            parsed_variables(variables),
        );
        let scope = Scope {
            owner,
            variables: variables.as_slice(),
            type_parameters: parameters.as_slice(),
            enclosing_sets: EnclosingSets::EachIsClosed,
        };
        let parent = ParentType::of_record(record.clone());
        check_names_in_set(db, literal, selection_set.item.reference(), &mut |error| {
            problems.push(error);
        });
        validate_selection_set(
            db,
            literal,
            scope,
            parent
                .inside_unwraps(declaration.unwraps.iter())
                .reference(),
            Surroundings {
                text,
                layer_errors,
                set: None,
                extra: None,
            },
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
        self_selection_errors(
            db,
            client,
            key,
            declaration,
            record.reference(),
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
        growing_argument_errors(db, client, key, declaration, parsed, &mut |error| {
            problems.push(error);
        });
    }
    problems.into_iter()
}

fn check_parameter_directives<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: Option<&WithSpan<VariableDeclarationList>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    parsed_variables(parameters)
        .filter_map(|parameter| parameter.item.directive_set.as_ref())
        .for_each(|list| {
            check_directives(
                db,
                client,
                DirectiveTarget::Parameter,
                list.item.reference(),
                report,
            );
        });
}

pub fn variable_name_error(name: VariableName) -> Option<&'static str> {
    name.lookup()
        .parse::<Boolean>()
        .ok()
        .map(|_| "Naming variables `true` or `false` is not allowed.")
}

fn repeated_name_errors(
    literal: LiteralId,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let mut first_locations = BTreeMap::new();
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        let Some(name) = selection.item.response_name() else {
            return;
        };
        let response_name = name.item.0;
        let first = first_locations
            .entry(response_name)
            .or_insert(name.location)
            .dereference();
        if first == name.location {
            return;
        }
        let example = example_of_item(selection.item.item.item.reference());
        report(Diagnostic {
            related_information: RelatedInformation {
                message: "The first selection.",
                literal,
                span: LiteralSpan(first),
            }
            .wrap_vec(),
            ..Diagnostic::new(
                format!(
                    "`{response_name}` is already selected here. Give one of them an alias, like `other: {example}`."
                ),
                LiteralSpan(name.location),
            )
        });
    });
}

fn example_of_item(item: &SelectionItem) -> String {
    match item {
        SelectionItem::Field(field) => field.name.item.0.to_string(),
        SelectionItem::Variant(variant) => format!("when {} {{ … }}", variant.name.item.0),
        SelectionItem::SelectionSet(_) => "{ … }".to_owned(),
        SelectionItem::Loadable(_) => "fn(…) => …".to_owned(),
        SelectionItem::Unwrapped(unwrapped) => unwrapped.selection.as_ref().map_or_else(
            |()| "…".to_owned(),
            |selection| example_of_item(selection.item.reference()),
        ),
    }
}

fn check_names_in_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    body: &SelectionBody,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    match body {
        SelectionBody::Fields(set) => check_names_in_set(db, literal, set, report),
        SelectionBody::Match(arms) => {
            arm_errors(literal, arms, report);
            items_that_parsed(arms.0.reference())
                .filter_map(|arm| arm.item.body.as_ref().ok())
                .for_each(|body| check_names_in_body(db, literal, body.item.reference(), report));
        }
    }
}

fn check_names_in_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    repeated_name_errors(literal, selection_set, report);
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        check_alias_and_directives(db, literal.client, selection.item.reference(), report);
        check_names_in_item(db, literal, selection.item.item.item.reference(), report);
    });
}

fn check_names_in_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    item: &SelectionItem,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    match item {
        SelectionItem::Field(_) => {}
        SelectionItem::SelectionSet(set) => check_names_in_set(db, literal, set, report),
        SelectionItem::Unwrapped(unwrapped) => {
            if let Ok(selection) = unwrapped.selection.as_ref() {
                check_names_in_item(db, literal, selection.item.reference(), report);
            }
        }
        SelectionItem::Variant(variant) => {
            if let Ok(set) = variant.selection_set.as_ref() {
                check_names_in_set(db, literal, set.item.reference(), report);
            }
        }
        SelectionItem::Loadable(loadable) => {
            if let Ok(selection) = loadable.selection.as_ref() {
                check_names_in_item(db, literal, selection.item.reference(), report);
            }
        }
    }
}

fn check_alias_and_directives<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &AliasedSelection,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let item = selection.item.reference();
    if selected_set(item.item.reference()).is_some() && selection.reader_alias.is_none() {
        report(Diagnostic::new(
            "This selection needs an alias, like `details: ...`.",
            LiteralSpan(item.location),
        ));
    }
    if let Some(list) = item.item.directive_set() {
        check_directives(
            db,
            client,
            DirectiveTarget::Selection,
            list.item.reference(),
            report,
        );
    }
}

fn selected_set(item: &SelectionItem) -> Option<&SelectionSet> {
    match item {
        SelectionItem::SelectionSet(set) => set.wrap_some(),
        SelectionItem::Unwrapped(unwrapped) => {
            selected_set(unwrapped.selection.as_ref().ok()?.item.reference())
        }
        SelectionItem::Loadable(loadable) => {
            selected_set(loadable.selection.as_ref().ok()?.item.reference())
        }
        SelectionItem::Field(_) | SelectionItem::Variant(_) => None,
    }
}

fn validate_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: &ParentType,
    surroundings: Surroundings<'_>,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let scope = scope.inside(selection_set.1);
    let parsed = selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok());
    parsed.for_each(|slot| {
        let selection = slot.item.item.reference();
        validate_item(
            db,
            literal,
            scope,
            parent,
            selection.item.as_ref(),
            Surroundings {
                set: selection
                    .reader_alias
                    .is_none()
                    .to_option()
                    .map(|()| selection_set),
                extra: slot.extra.as_ref(),
                ..surroundings
            },
            report,
        );
    });
}

fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: &ParentType,
    item: WithSpan<&SelectionItem>,
    surroundings: Surroundings<'_>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    match item.item {
        SelectionItem::Field(field) => {
            let field = field.with_span(item.location);
            validate_selection(db, literal, scope, parent, field, surroundings, report);
        }
        SelectionItem::SelectionSet(set) => {
            validate_selection_set(db, literal, scope, parent, surroundings, set, report);
        }
        SelectionItem::Unwrapped(unwrapped) => {
            if let Ok(selection) = unwrapped.selection.as_ref() {
                let parent = parent.inside_unwraps(unwrapped.unwraps.iter());
                let parent = parent.reference();
                let selection = selection.as_ref().map(Box::as_ref);
                validate_item(db, literal, scope, parent, selection, surroundings, report);
            }
        }
        SelectionItem::Loadable(loadable) => {
            validate_loadable(db, literal, scope, parent, loadable, surroundings, report);
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name.map(|name| name.0);
            let Some((_, payload)) =
                resolve_variant(db, literal.client, parent, name, &mut |message| {
                    report(Diagnostic::new(message, LiteralSpan(name.location)));
                })
            else {
                return;
            };
            if surroundings.layer_errors == LayerErrors::Reported {
                payload.errors.into_iter().for_each(&mut *report);
            }
            let Ok(nested) = variant.selection_set.as_ref() else {
                return;
            };
            validate_selection_set(
                db,
                literal,
                scope,
                payload.parent.reference(),
                surroundings,
                nested.item.reference(),
                report,
            );
        }
    }
}

fn validate_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: &ParentType,
    selection: WithSpan<&Selection>,
    surroundings: Surroundings<'_>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let client = literal.client;
    let span = selection.location;
    let selection = selection.item;
    let declared = match (scope.owner, parent.type_source) {
        (SelectionOwner::Field(declaration), None) => declaration.name.item.0.wrap_some(),
        _ => None,
    };
    let complete_selection = surroundings.extra.is_none().to_option().map(|()| selection);
    let replaceable = closed_selection(selection).map(|()| ReplaceableSelection {
        text: (&surroundings.text[span.as_usize_range()]).with_span(span),
        set: surroundings.set,
        declared,
        complete: complete_selection,
    });
    let Some((field, resolved)) = resolve_selection(
        db,
        client,
        scope.type_parameters,
        parent,
        selection,
        replaceable,
        report,
    ) else {
        return;
    };
    if let Some(Ok(body)) = selection.selection_set.as_ref() {
        check_names_in_body(db, literal, body.item.reference(), report);
    }
    let Some(resolved) = resolved else {
        return;
    };
    check_arguments(
        db,
        client,
        Callee::Field(FieldCallee {
            scope,
            field,
            editable: complete_selection,
        }),
        resolved.parameters.as_slice(),
        selection.name.location,
        selection.arguments.as_ref(),
        report,
    );
    let Ok(type_) = resolved.type_ else {
        return;
    };
    let name = selection.name.map(|name| name.0);
    let to_remove = match selection.selection_set {
        Some(_) => LayersToRemove::UpToBraces,
        None => LayersToRemove::Each,
    };
    let entries = selection.entries.as_slice();
    let target = parent.inside_field(db, client, type_, name, entries, to_remove);
    if surroundings.layer_errors == LayerErrors::Reported {
        target.errors.into_iter().for_each(&mut *report);
    }
    if let Some(Ok(nested)) = selection.selection_set.as_ref() {
        if field_target(db, client, field).is_some() {
            let parent = target.parent.reference().with_span(name.location);
            validate_body(db, literal, scope, parent, surroundings, nested, report);
        } else {
            report(Diagnostic {
                code_actions: complete_selection
                    .and_then(|selection| {
                        selection_set_removal(db, client, scope.enclosing_sets, field, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(SELECTION_ON_OPAQUE_TYPE, LiteralSpan(nested.location))
            });
        }
    }
}

fn validate_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: WithSpan<&ParentType>,
    surroundings: Surroundings<'_>,
    body: &WithSpan<SelectionBody>,
    mut report: &mut dyn FnMut(Diagnostic<LiteralSpan>),
) {
    let report = &mut report;
    let arms = match body.item.reference() {
        SelectionBody::Fields(set) => {
            let parent = parent.item;
            return validate_selection_set(db, literal, scope, parent, surroundings, set, report);
        }
        SelectionBody::Match(arms) => arms,
    };
    let Some(variants) = enum_variants(
        db,
        literal.client,
        parent.item,
        EnumSelection::Match,
        &mut |message| {
            report(Diagnostic::new(message, LiteralSpan(parent.location)));
        },
    ) else {
        return;
    };
    let scope = scope.inside(arms.1);
    let covered = variants_with_an_arm(arms);
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let payload_of = |name: VariantName, report: &mut dyn FnMut(Diagnostic<LiteralSpan>)| {
            let name = name.with_span(pattern.location);
            let (_, payload) =
                resolve_variant(db, literal.client, parent.item, name, &mut |message| {
                    report(Diagnostic::new(message, LiteralSpan(pattern.location)));
                })?;
            if surroundings.layer_errors == LayerErrors::Reported {
                payload.errors.into_iter().for_each(&mut *report);
            }
            payload.parent.wrap_some()
        };
        let validate_arm = |payload: ParentType, surroundings, report: &mut dyn FnMut(_)| {
            if let Ok(nested) = arm.item.body.as_ref() {
                let payload = payload.reference().with_span(pattern.location);
                validate_body(db, literal, scope, payload, surroundings, nested, report);
            }
        };
        let name = match pattern.item.reference() {
            ArmPattern::Wildcard(_) => None,
            ArmPattern::Variant(name) => name.0.wrap_some(),
        };
        if let Some(name) = name {
            if let Some(payload) = payload_of(name, report) {
                validate_arm(payload, surroundings, report);
            }
            return;
        }
        let mut errors = Vec::new();
        let of_every_type = Surroundings {
            layer_errors: LayerErrors::NotReported,
            ..surroundings
        };
        validate_arm(parent.item.inside_wildcard(), of_every_type, &mut |error| {
            errors.push(error);
        });
        for variant in variants.parsed().keys() {
            if errors.is_empty()
                && !covered.contains(variant)
                && let Some(payload) = payload_of(*variant, &mut |error| errors.push(error))
            {
                validate_arm(payload, surroundings, &mut |error| errors.push(error));
            }
        }
        errors.into_iter().for_each(&mut *report);
    });
    check_coverage(arms.with_span(body.location), variants, report);
}

fn arm_errors(
    literal: LiteralId,
    arms: &MatchArms,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let mut first_locations = BTreeMap::new();
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let ArmPattern::Variant(name) = pattern.item.reference() else {
            return;
        };
        let variant = name.0;
        let first = first_locations
            .entry(variant)
            .or_insert(pattern.location)
            .dereference();
        if first == pattern.location {
            return;
        }
        report(Diagnostic {
            related_information: RelatedInformation {
                message: "The first arm.",
                literal,
                span: LiteralSpan(first),
            }
            .wrap_vec(),
            ..Diagnostic::new(
                format!("This match already has an arm for `{variant}`."),
                LiteralSpan(pattern.location),
            )
        });
    });
    let slots = arms.0.as_slice();
    let (prefix, _) = slots.split_at(slots.len().saturating_sub(1));
    items_that_parsed(prefix)
        .filter(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)))
        .for_each(|arm| {
            report(Diagnostic::new(
                "The wildcard must be the last arm of the match.",
                LiteralSpan(arm.item.pattern.location),
            ));
        });
}

fn variants_with_an_arm(arms: &MatchArms) -> BTreeSet<VariantName> {
    items_that_parsed(arms.0.reference())
        .filter_map(|arm| match arm.item.pattern.item.reference() {
            ArmPattern::Variant(name) => name.0.wrap_some(),
            ArmPattern::Wildcard(_) => None,
        })
        .collect()
}

fn check_coverage(
    arms: WithSpan<&MatchArms>,
    variants: &MemberNames<VariantName, Option<()>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let slots = arms.item.0.as_slice();
    let (MemberNames::Complete(names), Some(())) = (variants, complete(slots)) else {
        return;
    };
    let covered = variants_with_an_arm(arms.item);
    let mut uncovered = names.keys().filter(|name| !covered.contains(*name));
    let mut patterns = items_that_parsed(slots).map(|arm| arm.item.pattern.reference());
    let wildcard = patterns.find(|pattern| matches!(pattern.item, ArmPattern::Wildcard(_)));
    match (wildcard, patterns.next()) {
        (None, _) => uncovered.for_each(|variant| {
            report(Diagnostic::new(
                format!("This match needs an arm for `{variant}`."),
                LiteralSpan(arms.location),
            ));
        }),
        (Some(wildcard), None) if uncovered.next().is_none() => {
            report(Diagnostic::new(
                "No variant is left for this wildcard.",
                LiteralSpan(wildcard.location),
            ));
        }
        (Some(_), _) => {}
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{iso_literal_validation_errors, iso_literal_validation_errors_in_file};
    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{CompilationProfile, ConfigFile, ConfigText, IsographDb, LiteralId};

    static ERROR_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn error_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        literal: LiteralId,
    ) -> usize {
        ERROR_READS.fetch_add(1, Ordering::SeqCst);
        iso_literal_validation_errors(db, literal).len()
    }

    #[test]
    fn a_reader_of_the_errors_of_a_literal_does_not_run_after_the_literal_moves() {
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/a.ts"),
            index: 0,
        };
        let mut db = db_with(&[("src/a.ts", "iso(`field Missing.a`)")]);
        assert_eq!(error_count(db.reference(), literal), 1.reference());
        db.insert_disk_file(literal.path, "\niso(`field Missing.a`)".to_owned());
        error_count(db.reference(), literal);
        assert_eq!(ERROR_READS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_entity_in_a_file_that_is_not_a_source_file_is_not_a_duplicate() {
        let path = "src/a.ts";
        let mut db = db_with(&[(path, "iso(`entity User`)")]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":[]}"#.to_owned(),
        )));
        assert_eq!(
            iso_literal_validation_errors_in_file(db.reference(), CLIENT, source_path(path)),
            &Vec::new().wrap_some()
        );
    }
}
