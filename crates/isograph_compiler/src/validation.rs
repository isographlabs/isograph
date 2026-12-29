mod directives;
mod expected_enum;
mod extra_arguments;
mod missing_field;
mod opaque_selection;

pub(crate) use directives::check_directives;
pub use directives::directives_to_add;
pub(crate) use expected_enum::{
    EnumSelection, NonEnumType, ParentType, TypeSource, expected_enum_message,
};
pub(crate) use extra_arguments::extra_argument_removal;
use missing_field::closed_selection;
pub(crate) use missing_field::{ReplaceableSelection, field_to_create, selections_in_other_fields};
pub(crate) use opaque_selection::no_target_message;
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
use iso_types::{IsoType, OpaqueBuiltIn, TypeParameterName, root_type};
use iso_value_check::MemberNames;
use isograph_parser::{
    AliasedSelection, ArmPattern, Boolean, EntityDeclaration, EntityNameWrapper, IsoLiteralItem,
    IsographResolutionNode as Node, LoadableDeclaration, MatchArms, ParsedIsoLiteral,
    SelectableDeclaration, Selection, SelectionBody, SelectionItem, SelectionSet, TypeAnnotation,
    UnparsedChunkItems, VariableDeclarationList, complete, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{
    Callee, EnclosingSets, FieldCallee, Scope, SelectionOwner, check_arguments,
};
use crate::declaration::{check_type_parameter, declaration_errors, resolve_type_with};
use crate::declaration_index::{
    entity_names_ignoring_case, field_names_ignoring_case, literals_declaring_entity,
};
use crate::directive_set::{is_global, provided_directive_of, readonly_directive_of};
use crate::entity_definition::declared_body;
use crate::field_declaration::{argument_definitions, field_header_check, field_literal, mentions};
use crate::field_key::FieldOwner;
use crate::globals::{global_type, reachable_globals};
use crate::growing_argument::growing_argument_errors;
use crate::plugin::PluginFieldId;
use crate::resolve_selection::{
    definitions_of_field, definitions_on, earlier_definitions, enum_variants, field_key,
    resolve_selection, resolve_variant, wildcard_payload,
};
use crate::schema::{
    EntityKeyword, SelectableLiteral, SourceIsoLiteralItem, keyword_of, literal_context,
    literal_item,
};
use crate::selectable_definition::{
    SelectableDefinitionId, definition_with_id, definitions_in_item,
};
use crate::self_selection::self_selection_errors;
use crate::type_parameter_for_path::{
    parameter_uses, parameters, parsed_variables, undeclared_variable,
};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FileSpan, IsographDb, LiteralEdit, LiteralId,
    LiteralSpan, QuickFix, SelectableDefinition, iso_literal, iso_literal_starts_in_file,
    parsed_iso_literal, written_field_name,
};

/// What a list of directives stands on.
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

pub use crate::field_key::SelectableKey;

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

/// `None` when `field` has several definitions, when a plugin defines it, or
/// when text of its header or after its declaration did not parse. That text can
/// hold a parameter or the type after `to`.
pub(crate) fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SelectableLiteral<'_>> {
    let mut definitions = definitions_of_field(db, client, field).into_iter();
    let SelectableDefinitionId::Literal(literal) = definitions.next()? else {
        return None;
    };
    let source = literal_item(db, literal)?.selectable(field.selectable)?;
    let header = source.item.item.selection_set().map_or(source.text, |set| {
        &source.text[..set.location.as_usize_range().start]
    });
    (definitions.next().is_none()
        && parsed_iso_literal(db, source.text.to_owned())
            .extra()
            .is_none()
        && parsed_iso_literal(db, header.to_owned()).errors.is_empty())
    .to_option()
    .map(|()| source)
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
            let members = if duplicate.is_none() {
                definitions_in_item(item)
                    .flat_map(|member| repeated_definition_errors(db, literal, member))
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
                let keyword = keyword_of(declared_body(declaration).reference());
                let target = DirectiveTarget::Entity(keyword);
                check_directives(db, client, target, list.item.reference(), &mut |error| {
                    errors.push(error);
                });
            }
            errors.extend(provided_error(db, literal, declaration));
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

/// The error of a declaration in a `.iso` file that needs the code around an
/// iso call.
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
        ParentType {
            type_: root_type().reference(),
            type_source: None,
        },
        declaration,
        Surroundings {
            text,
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

/// Reports at `location` each global that `owner`, the declaration in the
/// literal, reaches with more than one type.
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

/// The text around a selection, which decides how a quick fix may edit it.
#[derive(Clone, Copy)]
struct Surroundings<'a> {
    /// The text of the literal.
    text: &'a str,
    /// The set whose names a new selection cannot have. `None` for a selection
    /// with an alias and for the `fn` of a literal.
    set: Option<&'a SelectionSet>,
    /// The items that did not parse after the selection.
    extra: Option<&'a WithSpan<UnparsedChunkItems>>,
}

fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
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
    duplicate_argument_definition_errors(scope.owner, scope.variables, list)
        .map(|(error, _)| error)
        .chain(literal_argument_name_errors(list))
        .chain(generic_global_errors(list, scope.type_parameters))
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
        parent,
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

/// Reports each parameter and each type parameter of a `fn` that nothing
/// in the literal uses.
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

/// A use of a name that the list declares twice counts for both.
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

/// The error of `@provided` on an entity that has a type from its iso call, or
/// for which the host language has no type.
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

/// The error of a declaration that is not the first definition of its name.
fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<Diagnostic<LiteralSpan>> {
    let literals = literals_declaring_entity(db, literal.client, name.item.0);
    let first = literals.first()?.dereference();
    if first == literal {
        return None;
    }
    let earlier = literal_item(db, first)?.entity()?;
    let related = earlier_declaration(EARLIER_ENTITY, first, earlier.item.name.location);
    Diagnostic {
        related_information: related.wrap_vec(),
        ..Diagnostic::new(
            format!("Entity `{}` is defined more than once.", name.item.0),
            LiteralSpan(name.location),
        )
    }
    .wrap_some()
}

/// The definitions of entities whose names are `name` when case is ignored:
/// those with `@readonly`, and then the others in the order of the project.
/// Empty when none of them differs from `name`.
pub fn entities_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = (EntityName, LiteralId)> {
    let definitions = entity_names_ignoring_case(db, client, name)
        .iter()
        .flat_map(move |name| {
            let literals = literals_declaring_entity(db, client, name.dereference());
            literals.iter().map(move |literal| (literal, name))
        })
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .map(|(literal, name)| (name.dereference(), literal.dereference()));
    let (read_only, others) = definitions.partition::<Vec<_>, _>(|(_, literal)| {
        literal_item(db, literal.dereference())
            .and_then(SourceIsoLiteralItem::entity)
            .is_some_and(|source| readonly_directive_of(source.item).is_some())
    });
    read_only.into_iter().chain(others)
}

/// The definitions of fields on `entity` whose names are `name` when case is
/// ignored, in the order of the project. Empty when the project writes `name`
/// in no other case. A field whose parent does not resolve is left out.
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
                let start = match id {
                    SelectableDefinitionId::Plugin(_) => None,
                    SelectableDefinitionId::Literal(literal) => {
                        let definition = literal_item(db, literal)?.selectable(name)?.item;
                        definition.location.start.wrap_some()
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

/// The error of a declaration whose name differs only in case from the name of
/// an earlier definition.
fn entity_case_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<Diagnostic<LiteralSpan>> {
    let own = name.item.0;
    let (other, earlier) = entities_ignoring_case(db, literal.client, own)
        .take_while(|(_, earlier)| earlier.dereference() != literal)
        .find(|(other, _)| other.dereference() != own)?;
    let source = literal_item(db, earlier)?.entity()?;
    let related = earlier_declaration(EARLIER_ENTITY, earlier, source.item.name.location);
    Diagnostic {
        related_information: related.wrap_vec(),
        ..Diagnostic::new(
            format!("The names of the entities `{own}` and `{other}` differ only in case."),
            LiteralSpan(name.location),
        )
    }
    .wrap_some()
}

/// The errors of `definition`, which `literal` has, when an earlier definition
/// has its name, or a name on the same entity that differs only in case.
fn repeated_definition_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    definition: WithSpan<SelectableDefinition<'_>>,
) -> Vec<Diagnostic<LiteralSpan>> {
    let location = LiteralSpan(definition.location);
    let definition = definition.item;
    let name = definition.name();
    let Ok(parent) = definition.parent(db, literal.client) else {
        return Vec::new();
    };
    let key = field_key(name, parent.reference());
    let error =
        |message: String, earlier: SelectableDefinitionId, name: SelectableName| match earlier {
            SelectableDefinitionId::Plugin(PluginFieldId { plugin, .. }) => Diagnostic::new(
                format!("{message} The earlier definition is in the plugin `{plugin}`."),
                location,
            ),
            SelectableDefinitionId::Literal(earlier) => Diagnostic {
                related_information: earlier_selectable(db, earlier, name).into_iter().collect(),
                ..Diagnostic::new(message, location)
            },
        };
    let duplicates = earlier_definitions(db, literal, parent.reference(), name)
        .map(|(earlier, record)| {
            let record = common_record_text(record.as_ref());
            let message = format!("Field `{definition}` is defined more than once{record}.");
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
        .and_then(|(other, earlier)| {
            let name = other.selectable;
            let other = definition_with_id(db, literal.client, earlier, name)?;
            let message = format!(
                "The names of the fields `{definition}` and `{other}` differ only in case."
            );
            error(message, earlier, name).wrap_some()
        })
        .into_iter()
        .collect()
}

/// The definition of the selectable `name` in `literal`.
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
    let location = source.selectable(name)?.item.location;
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

fn common_record_text(record: Option<&iso_types::CommonRecord>) -> impl std::fmt::Display + '_ {
    std::fmt::from_fn(move |f| match record {
        None => ().wrap_ok(),
        Some(iso_types::CommonRecord::Exact(record)) => write!(
            f,
            ", and a record of type `{}`{} matches this declaration and the earlier one",
            record.type_,
            earlier_names_text(record.earlier_names.reference())
        ),
        Some(iso_types::CommonRecord::Large | iso_types::CommonRecord::SharedName) => {
            f.write_str(", and the same record can match this declaration and the earlier one")
        }
    })
}

fn earlier_names_text(names: &[TypeParameterName]) -> impl std::fmt::Display + '_ {
    std::fmt::from_fn(move |f| {
        let Some((first, others)) = names.split_first() else {
            return ().wrap_ok();
        };
        write!(f, " (`{first}`")?;
        others.iter().try_for_each(|name| write!(f, ", `{name}`"))?;
        let verb = if others.is_empty() { "is" } else { "are" };
        write!(f, " {verb} from the earlier declaration)")
    })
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
    let definition = SelectableDefinition::Field(declaration);
    let name = declaration.name.item.0;
    let key = parent.as_ref().map_or_else(
        || SelectableKey::bare(declaration.parent_name().item.0, name),
        |parent| field_key(name, parent),
    );
    problems.extend(repeated_definition_errors(
        db,
        literal,
        definition.with_span(declaration.name.location),
    ));
    let owner = SelectionOwner::Field(definition);
    let variables = declaration.variable_definitions.as_ref();
    duplicate_argument_definition_errors(owner, &[], variables).for_each(|(error, annotation)| {
        problems.push(error);
        let _ = resolve_type_with(
            db,
            client,
            parameters.as_slice(),
            annotation,
            &mut |error| problems.push(error),
        );
    });
    problems.extend(literal_argument_name_errors(variables));
    problems.extend(generic_global_errors(variables, parameters.as_slice()));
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
        check_names_in_set(db, literal, selection_set.item.reference(), &mut |error| {
            problems.push(error);
        });
        validate_selection_set(
            db,
            literal,
            scope,
            ParentType {
                type_: parent.reference(),
                type_source: None,
            },
            text,
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
        self_selection_errors(
            db,
            client,
            key,
            definition,
            parent.reference(),
            selection_set.item.reference(),
            &mut |error| problems.push(error),
        );
        growing_argument_errors(db, client, key, definition, parsed, &mut |error| {
            problems.push(error);
        });
    }
    problems.into_iter()
}

/// The names of `enclosing` count as declared.
fn duplicate_argument_definition_errors<'a>(
    owner: SelectionOwner<'a>,
    enclosing: &[ArgumentDefinition],
    variables: Option<&'a WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = (Diagnostic<LiteralSpan>, &'a WithSpan<TypeAnnotation>)> + use<'a> {
    let mut seen = enclosing
        .iter()
        .map(|definition| definition.name)
        .collect::<BTreeSet<_>>();
    parsed_variables(variables).filter_map(move |variable| {
        let name = variable.item.name.reference();
        let DuplicateKey(duplicate) = insert_into_set_if_unique(&mut seen, name.item.0).err()?;
        let message = format!("`{owner}` declares `{duplicate}` more than once.");
        (
            Diagnostic::new(message, LiteralSpan(name.location)),
            variable.item.type_.reference(),
        )
            .wrap_some()
    })
}

fn literal_argument_name_errors(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> impl Iterator<Item = Diagnostic<LiteralSpan>> + '_ {
    parsed_variables(variables).filter_map(|variable| {
        let name = variable.item.name;
        variable_name_error(name.item.0)
            .map(|message| Diagnostic::new(message, LiteralSpan(name.location)))
    })
}

/// Reports each parameter with `@global` whose type contains one of
/// `type_parameters`. A page has one value for each global, so the type of a
/// global cannot depend on a selection or a call.
fn generic_global_errors(
    parameters: Option<&WithSpan<VariableDeclarationList>>,
    type_parameters: &Slice<TypeParameterName>,
) -> impl Iterator<Item = Diagnostic<LiteralSpan>> {
    parsed_variables(parameters)
        .filter(|parameter| matches!(is_global(parameter.item.reference()), Ok(true)))
        .filter_map(|parameter| {
            let annotation = parameter.item.type_.reference();
            let type_parameter = type_parameters
                .iter()
                .copied()
                .find(|name| mentions(annotation.item.reference(), name.dereference()))?;
            Diagnostic::new(
                format!(
                    "`{}` has the directive `@global`, so its type cannot contain the type parameter `{type_parameter}`.",
                    parameter.item.name.item.0
                ),
                LiteralSpan(annotation.location),
            )
            .wrap_some()
        })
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
        let example = match selection.item.item.item.reference() {
            SelectionItem::Field(field) => field.name.item.0.to_string(),
            SelectionItem::Variant(variant) => format!("when {} {{ … }}", variant.name.item.0),
            SelectionItem::SelectionSet(_) => "{ … }".to_owned(),
            SelectionItem::Loadable(_) => "fn(…) => …".to_owned(),
        };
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

/// Checks the names, the aliases, the directives and the patterns of the arms
/// in `body`, but not what a field in it selects.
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

/// Checks the alias and the directives of `selection`, but not what it selects.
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

/// The set, with or without `fn` in front of it.
fn selected_set(item: &SelectionItem) -> Option<&SelectionSet> {
    match item {
        SelectionItem::SelectionSet(set) => set.wrap_some(),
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
    parent: ParentType<'_>,
    text: &str,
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
                text,
                set: selection
                    .reader_alias
                    .is_none()
                    .to_option()
                    .map(|()| selection_set),
                extra: slot.extra.as_ref(),
            },
            report,
        );
    });
}

fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: WithSpan<&SelectionItem>,
    surroundings: Surroundings<'_>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let text = surroundings.text;
    match item.item {
        SelectionItem::Field(field) => {
            let field = field.with_span(item.location);
            validate_selection(db, literal, scope, parent, field, surroundings, report);
        }
        SelectionItem::SelectionSet(set) => {
            validate_selection_set(db, literal, scope, parent, text, set, report);
        }
        SelectionItem::Loadable(loadable) => {
            validate_loadable(db, literal, scope, parent, loadable, surroundings, report);
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name;
            let Some((_, payload)) =
                resolve_variant(db, literal.client, parent, name.item.0, &mut |message| {
                    report(Diagnostic::new(message, LiteralSpan(name.location)));
                })
            else {
                return;
            };
            let Ok(nested) = variant.selection_set.as_ref() else {
                return;
            };
            validate_selection_set(
                db,
                literal,
                scope,
                ParentType {
                    type_: payload.reference(),
                    type_source: TypeSource::Payload(name.item.0).wrap_some(),
                },
                text,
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
    parent: ParentType<'_>,
    selection: WithSpan<&Selection>,
    surroundings: Surroundings<'_>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let client = literal.client;
    let span = selection.location;
    let selection = selection.item;
    let declared = match (scope.owner, parent.type_source) {
        (SelectionOwner::Field(definition), None) => definition.name().wrap_some(),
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
        parent.type_,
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
    if let Some(Ok(nested)) = selection.selection_set.as_ref()
        && let Ok(record) = resolved.record
    {
        match record {
            None => report(Diagnostic {
                code_actions: complete_selection
                    .and_then(|selection| {
                        selection_set_removal(db, client, scope.enclosing_sets, field, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(
                    no_target_message(written_field_name(db, client, field).reference()),
                    LiteralSpan(nested.location),
                )
            }),
            Some(target) => {
                validate_body(
                    db,
                    literal,
                    scope,
                    selection.name.map(|name| ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Field(name.0).wrap_some(),
                    }),
                    surroundings.text,
                    nested,
                    report,
                );
            }
        }
    }
}

fn validate_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    text: &str,
    body: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let arms = match body.item.reference() {
        SelectionBody::Fields(set) => {
            return validate_selection_set(db, literal, scope, parent.item, text, set, report);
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
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let (payload, type_source) = match pattern.item.reference() {
            ArmPattern::Wildcard(_) => (wildcard_payload(), None),
            ArmPattern::Variant(name) => {
                let Some((_, payload)) =
                    resolve_variant(db, literal.client, parent.item, name.0, &mut |message| {
                        report(Diagnostic::new(message, LiteralSpan(pattern.location)));
                    })
                else {
                    return;
                };
                (payload, TypeSource::Payload(name.0).wrap_some())
            }
        };
        let Ok(nested) = arm.item.body.as_ref() else {
            return;
        };
        validate_body(
            db,
            literal,
            scope,
            ParentType {
                type_: payload.reference(),
                type_source,
            }
            .with_span(pattern.location),
            text,
            nested,
            report,
        );
    });
    check_coverage(arms.with_span(body.location), variants, report);
}

/// Reports each arm that repeats a variant and each wildcard in front of
/// another arm.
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

/// Reports each variant without an arm. Reports the wildcard if no variant is
/// left for it, unless another arm follows it. Reports nothing if text of the
/// arms or of the variants did not parse.
fn check_coverage(
    arms: WithSpan<&MatchArms>,
    variants: &MemberNames<VariantName, Option<()>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let slots = arms.item.0.as_slice();
    let (MemberNames::Complete(names), Some(())) = (variants, complete(slots)) else {
        return;
    };
    let covered = items_that_parsed(slots)
        .filter_map(|arm| match arm.item.pattern.item.reference() {
            ArmPattern::Variant(name) => name.0.wrap_some(),
            ArmPattern::Wildcard(_) => None,
        })
        .collect::<BTreeSet<_>>();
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
