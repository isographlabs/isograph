mod directives;
mod expected_enum;
mod extra_arguments;
mod opaque_selection;

pub(crate) use directives::check_directives;
pub(crate) use expected_enum::{
    EnumSelection, NonEnumType, ParentType, TypeSource, expected_enum_message,
};
pub(crate) use extra_arguments::extra_argument_removal;
pub use opaque_selection::no_target_message;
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
use iso_types::{BUILT_INS, IsoType, built_in, root_type};
use iso_value_check::MemberNames;
use isograph_parser::{
    ArmPattern, EntityNameWrapper, IsoLiteralItem, IsographResolutionNode as Node,
    LoadableDeclaration, MatchArms, ParsedIsoLiteral, SelectableDeclaration, Selection,
    SelectionBody, SelectionItem, SelectionSet, Slot, TypeAnnotation, UnparsedChunkItems,
    VariableDeclarationList, VariableNameWrapperParent, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::check_value::{Callee, FieldCallee, Scope, SelectionOwner, check_arguments};
use crate::declaration::{check_type_parameter, declaration_errors, resolve_type_with};
use crate::declaration_index::{DeclaredName, earlier_declarations_in_another_case};
use crate::field_declaration::{argument_definitions, field_header_check, loadable_variables};
use crate::growing_argument::growing_argument_errors;
use crate::resolve_selection::{
    KeyedField, enum_variants, field_key, fields_with_literals, resolve_selection, resolve_variant,
    wildcard_payload,
};
use crate::schema::{
    EntityKeyword, SourceIsoLiteralItem, keyword_of, literal_item, source_entity_definitions,
    source_selectable_definitions,
};
use crate::self_selection::self_selection_errors;
use crate::type_parameter_for_path::{parameters, type_parameter_for_path, variable_for_path};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FileSpan, HostLanguage, IsographDb,
    LiteralId, LiteralSpan, QuickFix, iso_literal, iso_literal_starts_in_file, parsed_iso_literal,
};

/// What a list of directives stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum DirectiveTarget {
    #[strum(to_string = "`{0}` declarations")]
    Entity(EntityKeyword),
    #[strum(to_string = "Record keys")]
    RecordKey,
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
    let Some(source) = iso_literal(db, literal) else {
        return Vec::new();
    };
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    let mut errors = Vec::new();
    match source.declaration(parsed) {
        Err(error) => errors.push(error),
        Ok(None) => {}
        Ok(Some(item)) => {
            item_validation_errors(db, literal, item, parsed, &mut |error| errors.push(error));
        }
    }
    errors
}

fn removal(declaration: LiteralId, span: Span, title: StringKey) -> QuickFix {
    QuickFix {
        title,
        span: LiteralSpan(span),
        replacement: "".intern(),
        declaration,
    }
}

/// `None` when a part of a slot did not parse.
fn complete<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> Option<()> {
    slots
        .into_iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
        .to_option()
}

/// `None` when several literals declare `field`, or when text after its
/// declaration did not parse.
fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(
    LiteralId,
    SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>,
)> {
    let mut declarations = source_selectable_definitions(db, client, field);
    let (literal, source) = declarations.next()?;
    let parsed = parsed_iso_literal(db, source.literal.iso_literal_text.clone());
    (declarations.next().is_none() && parsed.extra().is_none())
        .to_option()
        .map(|()| (literal, source))
}

fn item_validation_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    item: &IsoLiteralItem,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let client = literal.client;
    match item {
        IsoLiteralItem::Entity(declaration) => {
            check_entity_name(db, literal, declaration.name, report);
            declaration_errors(db, client, declaration, report);
            if let Some(list) = declaration.directive_set.as_ref() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Entity(keyword_of(declaration)),
                    list.item.reference(),
                    report,
                );
            }
        }
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_errors(db, literal, declaration, parsed, report);
            if let Some(list) = declaration.directive_set.as_ref() {
                check_directives(
                    db,
                    client,
                    DirectiveTarget::Field,
                    list.item.reference(),
                    report,
                );
            }
        }
        IsoLiteralItem::Loadable(declaration) => {
            loadable_errors(db, client, declaration, parsed, report);
        }
    }
}

fn loadable_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &LoadableDeclaration,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    validate_loadable(
        db,
        client,
        Scope {
            owner: SelectionOwner::Loadable,
            type_parameters: Slice::new(),
            variables: [].as_slice().wrap_some(),
        },
        ParentType {
            type_: root_type().reference(),
            type_source: None,
        },
        declaration,
        parsed.extra(),
        report,
    );
    unused_parameter_errors(parsed, report);
    selection_syntax_errors(db, client, parsed, report);
    let directives = declaration
        .selection
        .as_ref()
        .ok()
        .and_then(|selection| selection.item.directive_set());
    if let Some(list) = directives {
        check_directives(
            db,
            client,
            DirectiveTarget::Loadable,
            list.item.reference(),
            report,
        );
    }
}

/// `extra` holds the items that did not parse after the selection.
fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    loadable: &LoadableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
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
    list.into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let _ = resolve_type_with(
                db,
                client,
                scope.type_parameters,
                variable.item.type_.reference(),
                report,
            );
        });
    duplicate_argument_definition_errors(
        scope.owner,
        scope.variables.unwrap_or_default(),
        list,
        &mut |error, _| report(error),
    );
    literal_argument_name_errors(list, report);
    let Ok(selection) = loadable.selection.as_ref() else {
        return;
    };
    let variables = loadable_variables(db, client, scope, loadable);
    validate_item(
        db,
        client,
        Scope {
            variables: variables
                .as_ref()
                .ok()
                .map(|(_, variables)| variables.as_slice()),
            ..scope
        },
        parent,
        selection.item.reference(),
        extra,
        report,
    );
}

/// Reports each parameter and each type parameter of a `fn` that nothing
/// in the literal uses.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let mut used = BTreeSet::new();
    parsed.for_each_path(|path| match path.item.reference() {
        Node::VariableNameWrapper(name) => {
            if let VariableNameWrapperParent::Usage(_) = name.parent {
                used.extend(variable_for_path(name).map(|variable| variable.name.location));
            }
        }
        Node::EntityNameWrapper(name) => {
            used.extend(type_parameter_for_path(name).map(|parameter| parameter.location));
        }
        _ => {}
    });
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
        let variables = loadable
            .inner
            .variable_definitions
            .iter()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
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

/// Reports that an earlier entity has the same name, or a name that differs
/// only in case.
fn check_entity_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let own = name.item.0;
    let Some((other, earlier)) = earlier_entity(db, literal, own) else {
        return;
    };
    let message = if other == own {
        format!("Entity `{own}` is defined more than once.")
    } else {
        format!("The names of the entities `{own}` and `{other}` differ only in case.")
    };
    report(Diagnostic {
        related_information: earlier.into_iter().collect(),
        ..Diagnostic::new(message, LiteralSpan(name.location))
    });
}

/// The entity called `name` that is defined before `literal`, or else one whose
/// name differs from `name` only in case. A built-in entity has no declaration.
fn earlier_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: EntityName,
) -> Option<(EntityName, Option<RelatedInformation>)> {
    if built_in(name).is_some() {
        return (name, None).wrap_some();
    }
    if let Some((first, source)) = source_entity_definitions(db, literal.client, name).next()
        && first != literal
    {
        let earlier = earlier_declaration(first, source.item.name.location);
        return (name, earlier.wrap_some()).wrap_some();
    }
    let built_in = BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .find(|built_in| built_in.lookup().eq_ignore_ascii_case(name.lookup()));
    if let Some(built_in) = built_in {
        return (built_in, None).wrap_some();
    }
    let (_, earlier) =
        earlier_declarations_in_another_case(db, literal, DeclaredName::Entity(name)).next()?;
    let other = literal_item(db, earlier)?.entity()?.item.name;
    (
        other.item.0,
        earlier_declaration(earlier, other.location).wrap_some(),
    )
        .wrap_some()
}

/// The field called `name` that `literal` declares. `None` when its parent does
/// not resolve.
fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: SelectableName,
) -> Option<&KeyedField> {
    let (_, field) = fields_with_literals(db, literal.client, name)
        .find(|(candidate, _)| candidate == literal.reference())?;
    field.as_ref().ok()
}

/// Reports that the name of an earlier field on the same entity differs only in
/// case. A field that is defined more than once has the error of a duplicate
/// instead.
fn field_case_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<SelectableName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let Some(field) = declared_field(db, literal, name.item) else {
        return;
    };
    if !field.overlaps.is_empty() {
        return;
    }
    let earlier =
        earlier_declarations_in_another_case(db, literal, DeclaredName::Selectable(name.item))
            .find_map(|(other, earlier)| {
                let DeclaredName::Selectable(other) = other else {
                    return None;
                };
                let other = declared_field(db, earlier, other)?;
                if other.key.entity() != field.key.entity() {
                    return None;
                }
                let source = literal_item(db, earlier)?.selectable()?;
                (
                    other.key,
                    earlier_declaration(earlier, source.item.name.location),
                )
                    .wrap_some()
            });
    if let Some((other, earlier)) = earlier {
        report(Diagnostic {
            related_information: earlier.wrap_vec(),
            ..Diagnostic::new(
                format!(
                    "The names of the fields `{}` and `{other}` differ only in case.",
                    field.key
                ),
                LiteralSpan(name.location),
            )
        });
    }
}

/// `name` is the span of the name that `literal` declares.
fn earlier_declaration(literal: LiteralId, name: Span) -> RelatedInformation {
    RelatedInformation {
        message: "The earlier declaration.",
        literal,
        span: LiteralSpan(name),
    }
}

fn common_record_text(record: Option<&iso_types::CommonRecord>) -> impl std::fmt::Display + '_ {
    std::fmt::from_fn(move |f| match record {
        None => ().wrap_ok(),
        Some(iso_types::CommonRecord::Exact(record)) => write!(
            f,
            ", and a record of type `{record}` matches this declaration and the earlier one"
        ),
        Some(iso_types::CommonRecord::Large) => {
            f.write_str(", and the same record can match this declaration and the earlier one")
        }
    })
}

fn selectable_declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    declaration: &SelectableDeclaration,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let client = literal.client;
    let (parent, parameters) = field_header_check(db, client, declaration, report);
    let name = declaration.name.item.0;
    let key = parent.as_ref().map_or_else(
        || SelectableKey::bare(declaration.parent_name().item.0, name),
        |parent| field_key(name, parent),
    );
    if let Some(candidate) = declared_field(db, literal, name) {
        candidate.overlaps.iter().for_each(|overlap| {
            let message = format!(
                "Field `{}` is defined more than once{}.",
                candidate.key,
                common_record_text(overlap.record.as_ref())
            );
            let earlier = fields_with_literals(db, client, name)
                .nth(overlap.earlier)
                .and_then(|(earlier, _)| {
                    let source = literal_item(db, earlier)?.selectable()?;
                    earlier_declaration(earlier, source.item.name.location).wrap_some()
                });
            report(Diagnostic {
                related_information: earlier.into_iter().collect(),
                ..Diagnostic::new(message, LiteralSpan(declaration.name.location))
            });
        });
    }
    field_case_error(
        db,
        literal,
        name.with_span(declaration.name.location),
        report,
    );
    let owner = SelectionOwner::Field(key);
    let variables = declaration.variable_definitions.as_ref();
    duplicate_argument_definition_errors(owner, &[], variables, &mut |error, annotation| {
        report(error);
        let _ = resolve_type_with(db, client, parameters.as_slice(), annotation, report);
    });
    literal_argument_name_errors(variables, report);
    let Some(selection_set) = declaration.selection_set.as_ref() else {
        return;
    };
    selection_syntax_errors(db, client, parsed, report);
    unused_parameter_errors(parsed, report);
    if let Some(parent) = parent {
        let variables = argument_definitions(db, client, parameters.as_slice(), variables);
        let scope = Scope {
            owner,
            variables: variables.as_deref(),
            type_parameters: parameters.as_slice(),
        };
        validate_selection_set(
            db,
            client,
            scope,
            ParentType {
                type_: parent.reference(),
                type_source: None,
            },
            selection_set.item.reference(),
            report,
        );
        self_selection_errors(
            db,
            client,
            key,
            parent.reference(),
            selection_set.item.reference(),
            report,
        );
        growing_argument_errors(db, client, key, parsed, report);
    }
}

/// The names of `enclosing` count as declared. `report` also receives the type
/// of the variable that repeats a name.
pub(crate) fn duplicate_argument_definition_errors(
    owner: SelectionOwner,
    enclosing: &[ArgumentDefinition],
    variables: Option<&WithSpan<VariableDeclarationList>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>, &WithSpan<TypeAnnotation>),
) {
    let mut seen = enclosing
        .iter()
        .map(|definition| definition.name)
        .collect::<BTreeSet<_>>();
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let name = variable.item.name.reference();
            if let Err(DuplicateKey(duplicate)) = insert_into_set_if_unique(&mut seen, name.item.0)
            {
                let message = format!("`{owner}` declares `{duplicate}` more than once.");
                report(
                    Diagnostic::new(message, LiteralSpan(name.location)),
                    variable.item.type_.reference(),
                );
            }
        });
}

pub(crate) fn literal_argument_name_errors(
    variables: Option<&WithSpan<VariableDeclarationList>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    variables
        .into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let name = variable.item.name;
            if let Some(message) = variable_name_error(name.item.0) {
                report(Diagnostic::new(message, LiteralSpan(name.location)));
            }
        });
}

pub fn variable_name_error(name: VariableName) -> Option<&'static str> {
    matches!(name.lookup(), "true" | "false")
        .to_option()
        .map(|()| "Naming variables `true` or `false` is not allowed.")
}

pub(crate) fn unit_variant_message(variant: VariantName) -> String {
    format!("`{variant}` has no payload. Its selection set must be empty.")
}

fn selection_syntax_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    parsed.for_each_path(|path| match path.item {
        Node::SelectionSet(set) => {
            let mut seen = BTreeSet::new();
            items_that_parsed(set.inner.0.reference()).for_each(|selection| {
                if let Some(name) = selection.item.response_name()
                    && let Err(DuplicateKey(response_name)) =
                        insert_into_set_if_unique(&mut seen, name.item.0)
                {
                    report(Diagnostic::new(
                        format!(
                            "A field with name or alias `{response_name}` has already been defined"
                        ),
                        LiteralSpan(name.location),
                    ));
                }
            });
        }
        Node::AliasedSelection(selection) => {
            if let Some(name) = selection.inner.response_name()
                && let Some(message) =
                    TProfile::HostLanguage::selection_name_error(name.item.0.lookup())
            {
                report(Diagnostic::new(message, LiteralSpan(name.location)));
            }
            let item = selection.inner.item.reference();
            if selected_set(item.item.reference()).is_some()
                && selection.inner.reader_alias.is_none()
            {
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
        _ => {}
    });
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
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let parsed = selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok());
    parsed.for_each(|slot| {
        validate_item(
            db,
            client,
            scope,
            parent,
            slot.item.item.item.item.reference(),
            slot.extra.as_ref(),
            report,
        );
    });
}

/// `extra` holds the items that did not parse after the selection.
fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    match item {
        SelectionItem::Field(field) => {
            validate_selection(db, client, scope, parent, field, extra, report);
        }
        SelectionItem::SelectionSet(set) => {
            validate_selection_set(db, client, scope, parent, set, report);
        }
        SelectionItem::Loadable(loadable) => {
            validate_loadable(db, client, scope, parent, loadable, extra, report);
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name;
            let Some((_, payload)) =
                resolve_variant(db, client, parent, name.item.0, &mut |message| {
                    report(Diagnostic::new(message, LiteralSpan(name.location)));
                })
            else {
                return;
            };
            let Ok(nested) = variant.selection_set.as_ref() else {
                return;
            };
            match payload {
                Some(target) => validate_selection_set(
                    db,
                    client,
                    scope,
                    ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Payload(name.item.0).wrap_some(),
                    },
                    nested.item.reference(),
                    report,
                ),
                None if nested.item.0.is_empty() => {}
                None => report(Diagnostic::new(
                    unit_variant_message(name.item.0),
                    LiteralSpan(nested.location),
                )),
            }
        }
    }
}

/// `extra` holds the items that did not parse after the selection.
fn validate_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    selection: &Selection,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let Some(resolved) = resolve_selection(
        db,
        client,
        scope.type_parameters,
        parent.type_,
        selection,
        report,
    ) else {
        return;
    };
    let complete_selection = extra.is_none().to_option().map(|()| selection);
    check_arguments(
        db,
        client,
        Callee::Field(FieldCallee {
            scope,
            field: resolved.field,
            editable: complete_selection,
        }),
        resolved.parameters.as_deref(),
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
                        selection_set_removal(db, client, resolved.field, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(
                    no_target_message(resolved.field),
                    LiteralSpan(nested.location),
                )
            }),
            Some(target) => {
                validate_body(
                    db,
                    client,
                    scope,
                    selection.name.map(|name| ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Field(name.0).wrap_some(),
                    }),
                    nested,
                    report,
                );
            }
        }
    }
}

fn validate_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    body: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    let arms = match body.item.reference() {
        SelectionBody::Fields(set) => {
            return validate_selection_set(db, client, scope, parent.item, set, report);
        }
        SelectionBody::Match(arms) => arms,
    };
    let Some(variants) = enum_variants(
        db,
        client,
        parent.item,
        EnumSelection::Match,
        &mut |message| {
            report(Diagnostic::new(message, LiteralSpan(parent.location)));
        },
    ) else {
        return;
    };
    let mut seen = BTreeSet::new();
    items_that_parsed(arms.0.reference()).for_each(|arm| {
        let pattern = arm.item.pattern.reference();
        let ArmPattern::Variant(name) = pattern.item.reference() else {
            return;
        };
        if !seen.insert(name.0) {
            report(Diagnostic::new(
                format!("This match already has an arm for `{}`.", name.0),
                LiteralSpan(pattern.location),
            ));
        }
        let Some((_, payload)) = resolve_variant(db, client, parent.item, name.0, &mut |message| {
            report(Diagnostic::new(message, LiteralSpan(pattern.location)));
        }) else {
            return;
        };
        let Ok(nested) = arm.item.body.as_ref() else {
            return;
        };
        match payload {
            Some(target) => {
                validate_body(
                    db,
                    client,
                    scope,
                    ParentType {
                        type_: target.reference(),
                        type_source: TypeSource::Payload(name.0).wrap_some(),
                    }
                    .with_span(pattern.location),
                    nested,
                    report,
                );
            }
            None => validate_unit_arm(name.0, nested, report),
        }
    });
    if let Some((target, nested)) = check_coverage(
        arms.with_span(body.location),
        variants,
        seen.reference(),
        report,
    ) {
        let target = target.as_ref().map(|type_| ParentType {
            type_,
            type_source: None,
        });
        validate_body(db, client, scope, target, nested, report);
    }
}

fn validate_unit_arm(
    variant: VariantName,
    nested: &WithSpan<SelectionBody>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    if !matches!(nested.item.reference(), SelectionBody::Fields(set) if set.0.is_empty()) {
        report(Diagnostic::new(
            unit_variant_message(variant),
            LiteralSpan(nested.location),
        ));
    }
}

fn check_coverage<'a>(
    arms: WithSpan<&'a MatchArms>,
    variants: &MemberNames<VariantName, Option<()>>,
    seen: &BTreeSet<VariantName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(WithSpan<IsoType>, &'a WithSpan<SelectionBody>)> {
    let slots = arms.item.0.as_slice();
    let (prefix, last) = slots.split_at(slots.len().saturating_sub(1));
    let misplaced = items_that_parsed(prefix)
        .filter(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)))
        .inspect(|arm| {
            report(Diagnostic::new(
                "The wildcard must be the last arm of the match.",
                LiteralSpan(arm.item.pattern.location),
            ));
        })
        .count();
    let wildcard = items_that_parsed(last)
        .find(|arm| matches!(arm.item.pattern.item, ArmPattern::Wildcard(_)));
    let MemberNames::Complete(names) = variants else {
        return None;
    };
    if every_item(slots).is_err() {
        return None;
    }
    let Some(arm) = wildcard else {
        if misplaced != 0 {
            return None;
        }
        names
            .keys()
            .filter(|name| !seen.contains(*name))
            .for_each(|variant| {
                report(Diagnostic::new(
                    format!("This match needs an arm for `{variant}`."),
                    LiteralSpan(arms.location),
                ));
            });
        return None;
    };
    let body = arm.item.body.as_ref().ok()?;
    let target = wildcard_payload(names, seen)
        .inspect_err(|unit| {
            validate_unit_arm(unit.dereference(), body, report);
        })
        .ok()?;
    (target.with_span(arm.item.pattern.location), body).wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{iso_literal_validation_errors, iso_literal_validation_errors_in_file};
    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{CompilationProfile, ConfigFile, IsographDb, LiteralId};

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
        db.set(ConfigFile::Json(r#"{"source_files":[]}"#.to_owned()));
        assert_eq!(
            iso_literal_validation_errors_in_file(db.reference(), CLIENT, source_path(path)),
            &Vec::new().wrap_some()
        );
    }
}
