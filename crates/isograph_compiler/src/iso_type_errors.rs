use std::collections::BTreeSet;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{
    ArgumentListError, DeclarationError, DeclarationProblem, FieldError, FieldProblem,
    FieldTypePosition, PayloadPosition, SelectionError, TypeError, TypePosition, TypeProblem,
};
use isograph_parser::{
    EntityBody, EntityDeclaration, EntrypointDeclaration, IsoLiteralItem, ParsedIsoLiteral,
    SelectableDeclaration, Selection, SelectionSet, Slot, TypeAnnotation, TypeParameterList,
    UnparsedChunkItems, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::iso_types::{
    EntrypointError, LiteralSource, SelectionChecks, entrypoint_resolution, field_key,
    field_selection_checks, iso_declarations, iso_field, iso_fields, selection_alias,
};
use crate::plan_error::{ValueStep, value_at_step};
use crate::{
    ClientId, CompilationProfile, DefinitionLocation, HostLanguage, IsoLiteralExtraction,
    IsoLiteralStartIndex, IsographDb, LiteralSpan, WithFileSpan, parsed_iso_literals_in_file,
};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IsoTypeError {
    #[error("{0}")]
    Declaration(DeclarationProblem),
    /// An error of the record type of an entrypoint.
    #[error("{0}")]
    Type(TypeProblem),
    #[error("{0}")]
    Field(FieldProblem),
    #[error("{0}")]
    Selection(SelectionError),
    #[error("{0}")]
    Argument(ArgumentListError),
}

impl IsoTypeError {
    /// The name of the earlier field declaration that an `Overlap` refers
    /// to.
    pub fn related_definition<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<DefinitionLocation> {
        match self {
            IsoTypeError::Field(FieldProblem::Overlap(overlap)) => {
                let source = iso_fields(db, client)
                    .sources
                    .get(overlap.other)?
                    .dereference();
                match literal_item(db, client, source)? {
                    IsoLiteralItem::Selectable(declaration) => DefinitionLocation::of_name(
                        source.path,
                        source.literal_start,
                        declaration.name.location,
                    )
                    .wrap_some(),
                    IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
                }
            }
            IsoTypeError::Declaration(_)
            | IsoTypeError::Type(_)
            | IsoTypeError::Field(_)
            | IsoTypeError::Selection(_)
            | IsoTypeError::Argument(_) => None,
        }
    }
}

/// The errors of `iso_declarations`, `iso_fields`, `field_selection_checks`
/// and of each entrypoint whose literal is in `path`, each at the span of the
/// name, type, key or variant that has it.
#[memo]
pub fn iso_type_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<IsoTypeError>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    let mut errors = Vec::new();
    let mut push = |literal_start: IsoLiteralStartIndex, error: WithSpan<IsoTypeError>| {
        errors.push(error.map_location(|span| LiteralSpan(span).in_file(literal_start)));
    };
    let declarations = iso_declarations(db, client);
    declarations
        .validated
        .errors
        .iter()
        .filter_map(|error| {
            let source = declarations.sources.get(error.declaration)?.dereference();
            match literal_item_in(literals, path, source)? {
                IsoLiteralItem::Entity(declaration) => (
                    source.literal_start,
                    IsoTypeError::Declaration(error.problem.clone())
                        .with_span(declaration_error_span(declaration, error)?),
                )
                    .wrap_some(),
                IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
            }
        })
        .for_each(|(literal_start, error)| push(literal_start, error));
    let fields = iso_fields(db, client);
    fields
        .validated
        .errors
        .iter()
        .filter_map(|error| {
            let source = fields.sources.get(error.field)?.dereference();
            match literal_item_in(literals, path, source)? {
                IsoLiteralItem::Selectable(declaration) => (
                    source.literal_start,
                    IsoTypeError::Field(error.problem.clone())
                        .with_span(field_error_span(declaration, error)?),
                )
                    .wrap_some(),
                IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
            }
        })
        .for_each(|(literal_start, error)| push(literal_start, error));
    literals
        .iter()
        .filter_map(|(extraction, parsed)| {
            let literal_start = extraction.iso_literal_start_index;
            let declaration = match parsed.item.as_ref().ok()?.item.item.item.reference() {
                IsoLiteralItem::Selectable(declaration) => declaration,
                IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => return None,
            };
            let field = iso_field(
                db,
                client,
                LiteralSource {
                    path,
                    literal_start,
                },
            )?;
            let checks = field_selection_checks(db, client, field_key(field))
                .as_ref()
                .ok()?
                .as_ref()?;
            (literal_start, checks, declaration.selection_set.as_ref()?).wrap_some()
        })
        .for_each(|(literal_start, checks, selection_set)| {
            push_selection_errors(checks, selection_set.item.reference(), &mut |error| {
                push(literal_start, error)
            })
        });
    literals
        .iter()
        .filter_map(|(extraction, parsed)| {
            match parsed.item.as_ref().ok()?.item.item.item.reference() {
                IsoLiteralItem::Entrypoint(declaration) => (
                    extraction.iso_literal_start_index,
                    declaration,
                    entrypoint_resolution(db, client, declaration)?.err()?,
                )
                    .wrap_some(),
                IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
            }
        })
        .for_each(|(literal_start, declaration, error)| {
            push_entrypoint_errors(declaration, error, &mut |error| push(literal_start, error))
        });
    errors.wrap_some()
}

/// Pushes each error of `error`, the error of the resolution of
/// `declaration`, at the name in the record type, at the type argument, or
/// at the name of the field that has it.
fn push_entrypoint_errors(
    declaration: &EntrypointDeclaration,
    error: EntrypointError,
    push: &mut impl FnMut(WithSpan<IsoTypeError>),
) {
    match error {
        EntrypointError::Record(errors) => errors.into_iter().for_each(|error| {
            if let Some(span) = type_error_span(declaration.parent_type.reference(), &error) {
                push(IsoTypeError::Type(error.problem).with_span(span));
            }
        }),
        EntrypointError::Selection(errors) => errors.into_iter().for_each(|error| {
            if let Some(span) = entrypoint_selection_error_span(declaration, &error) {
                push(IsoTypeError::Selection(error).with_span(span));
            }
        }),
    }
}

fn entrypoint_selection_error_span(
    declaration: &EntrypointDeclaration,
    error: &SelectionError,
) -> Option<Span> {
    match error {
        SelectionError::UnknownField(_)
        | SelectionError::ParentMismatch(_)
        | SelectionError::TypeArgumentCount(_)
        | SelectionError::InvalidField(_) => declaration.name.location.wrap_some(),
        SelectionError::TypeArgument(type_argument) => type_error_span(
            parsed_slot(
                declaration
                    .type_arguments
                    .as_ref()?
                    .item
                    .slots
                    .get(type_argument.type_argument)?,
            )?,
            type_argument.error.reference(),
        ),
    }
}

/// The item of the literal of `source`, when it parsed.
fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<&IsoLiteralItem> {
    literal_item_in(
        parsed_iso_literals_in_file(db, client, source.path).as_ref()?,
        source.path,
        source,
    )
}

/// The item of the literal of `source` among `literals`, the literals of
/// `path`. `None` when `source` is in another file.
fn literal_item_in<THostLanguage: HostLanguage>(
    literals: &[(IsoLiteralExtraction<THostLanguage>, ParsedIsoLiteral)],
    path: RelativePathToSourceFile,
    source: LiteralSource,
) -> Option<&IsoLiteralItem> {
    if source.path != path {
        return None;
    }
    literals
        .iter()
        .find(|(extraction, _)| extraction.iso_literal_start_index == source.literal_start)?
        .1
        .item
        .as_ref()
        .ok()
        .map(|parse| parse.item.item.item.reference())
}

/// The span of the name, type parameter, key or variant that `error` is
/// on.
fn declaration_error_span(
    declaration: &EntityDeclaration,
    error: &DeclarationError,
) -> Option<Span> {
    let body = declaration.body.as_ref().map(|body| body.item.reference());
    let keys = || {
        let record = match body {
            Some(EntityBody::Record(record)) => record.slots.as_slice(),
            Some(EntityBody::Wrapper(_) | EntityBody::Enum(_)) | None => [].as_slice(),
        };
        items_that_parsed(record).map(|key| key.item.reference())
    };
    let variants = || {
        let variants = match body {
            Some(EntityBody::Enum(variants)) => variants.slots.as_slice(),
            Some(EntityBody::Wrapper(_) | EntityBody::Record(_)) | None => [].as_slice(),
        };
        items_that_parsed(variants).map(|variant| variant.item.reference())
    };
    let type_parameters = declaration.type_parameters.as_ref();
    match error.problem.reference() {
        DeclarationProblem::ReservedName | DeclarationProblem::Redeclared => {
            declaration.name.location.wrap_some()
        }
        DeclarationProblem::ShadowingTypeParameter(parameter) => {
            type_parameter_spans(type_parameters, parameter.0.as_str()).next()
        }
        DeclarationProblem::DuplicateTypeParameter(parameter) => {
            type_parameter_spans(type_parameters, parameter.0.as_str()).nth(1)
        }
        DeclarationProblem::DuplicateKey(key) => keys()
            .filter(|declared| declared.key.item.0.lookup() == key.0)
            .nth(1)
            .map(|declared| declared.key.location),
        DeclarationProblem::KindKey => keys()
            .find(|declared| declared.key.item.0.lookup() == "kind")
            .map(|declared| declared.key.location),
        DeclarationProblem::DuplicateVariant(variant) => variants()
            .filter(|declared| declared.name.item.0.lookup() == variant.0)
            .nth(1)
            .map(|declared| declared.name.location),
        DeclarationProblem::Type(type_error) => {
            let annotation = match type_error.position.reference() {
                TypePosition::Wrapped(PayloadPosition::Entity) => match body? {
                    EntityBody::Wrapper(wrapped) => wrapped_annotation(wrapped)?,
                    EntityBody::Record(_) | EntityBody::Enum(_) => return None,
                },
                TypePosition::Wrapped(PayloadPosition::Variant(variant)) => wrapped_annotation(
                    variants()
                        .find(|declared| declared.name.item.0.lookup() == variant.0)?
                        .payload
                        .as_ref()?
                        .item
                        .reference(),
                )?,
                TypePosition::Key(key) => keys()
                    .find(|declared| declared.key.item.0.lookup() == key.0)?
                    .type_
                    .reference(),
            };
            type_error_span(annotation, type_error.error.reference())
        }
    }
}

/// The span of the name, type parameter, parameter or type that `error` is
/// on.
fn field_error_span(declaration: &SelectableDeclaration, error: &FieldError) -> Option<Span> {
    let parameters = || {
        declaration
            .variable_definitions
            .iter()
            .flat_map(|list| items_that_parsed(list.item.slots.reference()))
            .map(|parameter| parameter.item.reference())
    };
    let parent_type_parameters = declaration.parent_type_parameters.as_ref();
    let own_type_parameters = declaration.type_parameters.as_ref();
    let type_parameters = |name| {
        type_parameter_spans(parent_type_parameters, name)
            .chain(type_parameter_spans(own_type_parameters, name))
    };
    match error.problem.reference() {
        FieldProblem::ShadowingTypeParameter(parameter) => {
            type_parameters(parameter.0.as_str()).next()
        }
        FieldProblem::DuplicateTypeParameter(parameter) => {
            type_parameters(parameter.0.as_str()).nth(1)
        }
        FieldProblem::ParentTypeParameterNotInParent(parameter) => {
            type_parameter_spans(parent_type_parameters, parameter.0.as_str()).next()
        }
        FieldProblem::UnusedTypeParameter(parameter) => {
            type_parameter_spans(own_type_parameters, parameter.0.as_str()).next()
        }
        FieldProblem::DuplicateParameter(variable) => parameters()
            .filter(|parameter| parameter.name.item.0.lookup() == variable.0)
            .nth(1)
            .map(|parameter| parameter.name.location),
        FieldProblem::Overlap(_) => declaration.name.location.wrap_some(),
        FieldProblem::Type(type_error) => {
            let annotation = match type_error.position.reference() {
                FieldTypePosition::Parent => declaration.parent_type.reference(),
                FieldTypePosition::Parameter(variable) => parameters()
                    .find(|parameter| parameter.name.item.0.lookup() == variable.0)?
                    .type_
                    .reference(),
                FieldTypePosition::To => declaration.target_type.as_ref()?,
            };
            type_error_span(annotation, type_error.error.reference())
        }
    }
}

/// Pushes the error of each selection of `selection_set` that `checks` has
/// one for, at any depth, at the selection's name or at its type argument.
fn push_selection_errors(
    checks: &SelectionChecks,
    selection_set: &SelectionSet,
    push: &mut impl FnMut(WithSpan<IsoTypeError>),
) {
    let mut seen = BTreeSet::new();
    items_that_parsed(selection_set.0.reference())
        .map(|selection| selection.item.reference())
        .filter(|selection| seen.insert(selection_alias(selection)))
        .for_each(
            |selection| match checks.0.get(selection_alias(selection).reference()) {
                None => {}
                Some(Err(errors)) => errors.iter().for_each(|error| {
                    if let Some(span) = selection_error_span(selection, error) {
                        push(IsoTypeError::Selection(error.clone()).with_span(span));
                    }
                }),
                Some(Ok(resolution)) => {
                    resolution.argument_errors.iter().for_each(|error| {
                        if let Some(span) = argument_error_span(selection, error) {
                            push(IsoTypeError::Argument(error.clone()).with_span(span));
                        }
                    });
                    if let (Some(nested), Some(Ok(nested_checks))) = (
                        selection.selection_set.as_ref(),
                        resolution.selection_set.as_ref(),
                    ) {
                        push_selection_errors(nested_checks, nested.item.reference(), push);
                    }
                }
            },
        );
}

fn selection_error_span(selection: &Selection, error: &SelectionError) -> Option<Span> {
    match error {
        SelectionError::UnknownField(_)
        | SelectionError::ParentMismatch(_)
        | SelectionError::TypeArgumentCount(_)
        | SelectionError::InvalidField(_) => selection.name.location.wrap_some(),
        SelectionError::TypeArgument(type_argument) => type_error_span(
            parsed_slot(
                selection
                    .type_arguments
                    .as_ref()?
                    .item
                    .slots
                    .get(type_argument.type_argument)?,
            )?,
            type_argument.error.reference(),
        ),
    }
}

/// The span of the argument list, or of the selection's name when it
/// writes no list, for a missing argument, of the first extra argument, and
/// of the value at the end of the path of a value error.
fn argument_error_span(selection: &Selection, error: &ArgumentListError) -> Option<Span> {
    match error {
        ArgumentListError::MissingArgument(_) => selection
            .arguments
            .as_ref()
            .map_or(selection.name.location, |list| list.location)
            .wrap_some(),
        ArgumentListError::ArgumentCount(count) => selection
            .arguments
            .as_ref()?
            .item
            .slots
            .get(count.expected)
            .map(|slot| slot.location),
        ArgumentListError::Argument(argument) => {
            let value = parsed_slot(
                selection
                    .arguments
                    .as_ref()?
                    .item
                    .slots
                    .get(argument.argument)?,
            )?;
            argument
                .error
                .path
                .iter()
                .try_fold(value.item.0.reference(), |value, step| {
                    value_at_step(
                        value,
                        match step {
                            iso_types::ValueStep::Item(index) => {
                                ValueStep::Item(index.dereference())
                            }
                            iso_types::ValueStep::Key(key) => {
                                ValueStep::Entry(key.0.as_str().intern().to())
                            }
                            iso_types::ValueStep::Payload => ValueStep::Payload,
                        },
                    )
                })
                .map(|value| value.location)
        }
    }
}

/// The span of the name at the end of the path of `error` in `annotation`,
/// or of the whole annotation for an `ArgumentCount`. Each index of the path
/// selects a type argument. `None` when a slot on the way did not parse.
fn type_error_span(annotation: &WithSpan<TypeAnnotation>, error: &TypeError) -> Option<Span> {
    let annotation = error
        .path
        .iter()
        .try_fold(annotation, |annotation, index| {
            parsed_slot(
                annotation
                    .item
                    .arguments
                    .as_ref()?
                    .item
                    .slots
                    .get(index.dereference())?,
            )
        })?;
    match error.problem {
        TypeProblem::ArgumentCount(_) => annotation.location,
        TypeProblem::UnknownName(_) | TypeProblem::InvalidDeclaration(_) => {
            annotation.item.name.location
        }
    }
    .wrap_some()
}

/// The annotation of `wrapped`, when it parsed.
fn wrapped_annotation(wrapped: &WrappedType) -> Option<&WithSpan<TypeAnnotation>> {
    parsed_slot(wrapped.item.reference()).map(|item| item.item.0.reference())
}

/// The span of each type parameter of `list` named `name`, in order.
fn type_parameter_spans<'a>(
    list: Option<&'a WithSpan<TypeParameterList>>,
    name: &'a str,
) -> impl Iterator<Item = Span> + 'a {
    list.into_iter()
        .flat_map(|list| list.item.slots.iter())
        .filter_map(parsed_slot)
        .filter(move |parameter| parameter.item.0.lookup() == name)
        .map(|parameter| parameter.location)
}

/// The item of a slot that parsed.
fn parsed_slot<T>(
    slot: &WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>,
) -> Option<&WithSpan<T>> {
    slot.item
        .as_ref()
        .ok()
        .map(|parsed| parsed.item.reference())
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::iso_type_errors_in_file;
    use crate::test_profile::{CLIENT, db_with};
    use crate::{DefinitionLocation, FileSpan, compiler_errors_in_file};

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    /// The message of each iso type error of `contents` as `src/a.ts`, and
    /// the text at its span.
    fn errors(contents: &str) -> Vec<(String, &str)> {
        let db = db_with(&[("src/a.ts", contents)]);
        iso_type_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
            .clone()
            .expect("the test inserted the file")
            .into_iter()
            .map(|error| {
                (
                    error.item.to_string(),
                    &contents[error.location.0.as_usize_range()],
                )
            })
            .collect()
    }

    fn error(message: &str, text: &'static str) -> (String, &'static str) {
        (message.to_owned(), text)
    }

    #[test]
    fn a_declaration_error_is_at_the_name_key_or_variant_that_has_it() {
        assert_eq!(
            errors(
                "iso(`struct String(Number)`) iso(`struct Range { from: Number, kind: Number, from: Number }`) iso(`enum Size { Compact, Compact }`) iso(`struct Page<T, T>(T)`)"
            ),
            vec![
                error(
                    "This name is a built-in type (`String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or `Never`) and cannot be declared.",
                    "String"
                ),
                error(
                    "This record declares the key `from` more than once.",
                    "from"
                ),
                error(
                    "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`.",
                    "kind"
                ),
                error(
                    "This enum declares the variant `Compact` more than once.",
                    "Compact"
                ),
                error(
                    "This declaration declares the type parameter `T` more than once.",
                    "T"
                ),
            ]
        );
    }

    #[test]
    fn a_type_error_is_at_its_name_and_an_argument_count_at_its_annotation() {
        assert_eq!(
            errors(
                "iso(`struct Page { items: Array<Nope>, next: Option }`) iso(`enum Size { Big(Nope2) }`)"
            ),
            vec![
                error("No type is named `Nope`.", "Nope"),
                error(
                    "`Option` takes 1 type argument, and this type writes 0.",
                    "Option"
                ),
                error("No type is named `Nope2`.", "Nope2"),
            ]
        );
    }

    #[test]
    fn a_field_error_is_at_its_type_and_an_overlap_at_its_name() {
        assert_eq!(
            errors(
                "iso(`entity Root`) iso(`field Nope.a`) iso(`field Root.b(x: Nope2) to Nope3`) iso(`field Root.c`) iso(`field Root.c`)"
            ),
            vec![
                error("No type is named `Nope`.", "Nope"),
                error("No type is named `Nope2`.", "Nope2"),
                error("No type is named `Nope3`.", "Nope3"),
                error(
                    "A field of this name declared earlier is on a parent that a record of type `Root` also matches.",
                    "c"
                ),
            ]
        );
    }

    #[test]
    fn a_type_error_inside_the_type_arguments_of_a_field_header_is_at_its_name() {
        assert_eq!(
            errors(
                "iso(`entity Root`) iso(`field Root.b(x: Option<Nope>) to Array<Result<Number, Nope2>>`) iso(`field Root.c(y: Array<Option>)`)"
            ),
            vec![
                error("No type is named `Nope`.", "Nope"),
                error("No type is named `Nope2`.", "Nope2"),
                error(
                    "`Option` takes 1 type argument, and this type writes 0.",
                    "Option"
                ),
            ]
        );
    }

    #[test]
    fn a_field_header_with_type_arguments_has_no_error() {
        assert_eq!(
            errors(
                "iso(`struct Cursor(String)`) iso(`entity Root`) iso(`field Root.pages(after: Option<Cursor>) to Array<Cursor>`) iso(`field Root.a(after: Option<Cursor>) { pages(after) }`)"
            ),
            vec![]
        );
    }

    #[test]
    fn an_overlap_refers_to_the_name_of_the_earlier_field() {
        let earlier = "iso(`entity Root`) iso(`field Root.c`)";
        let db = db_with(&[("src/a.ts", earlier), ("src/b.ts", "iso(`field Root.c`)")]);
        let start = earlier.rfind('c').expect("the fixture names c");
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/b.ts"))
                .as_ref()
                .expect("the test inserted the file")
                .iter()
                .map(|error| error.item.related_definition(db.reference(), CLIENT))
                .collect::<Vec<_>>(),
            DefinitionLocation {
                path: path("src/a.ts"),
                span: FileSpan(span::Span::from_usize(start, start + 1)),
            }
            .wrap_some()
            .wrap_vec()
        );
    }

    #[test]
    fn a_selection_error_is_at_the_name_of_the_selection() {
        assert_eq!(
            errors(
                "iso(`entity Root`) iso(`field Root.a`) iso(`field Root.b(x: Nope)`) iso(`field Root.page { a, nope, b, a { nested } }`)"
            ),
            vec![
                error("No type is named `Nope`.", "Nope"),
                error("No field is named `nope`.", "nope"),
                error("A field named `b` has an error in its declaration.", "b"),
            ]
        );
    }

    const ARGUMENTS: &str = "iso(`entity Root`) iso(`struct Filter { id: String }`) iso(`field Root.leaf(c: Number)`) iso(`field Root.user(filter: Filter) to Root`) iso(`field Root.page(after: Option<Number>)`)";

    #[test]
    fn a_value_error_is_at_the_value_at_the_end_of_its_path() {
        assert_eq!(
            errors(
                format!(
                    "{ARGUMENTS} iso(`field Root.Outer(a: String) {{ leaf(a), user(Filter {{ id: missing }}) {{ page(Option.Some(gone)) }} }}`)"
                )
                .as_str()
            ),
            vec![
                error("A variable of type `String` does not fit `Number`.", "a"),
                error("No variable `missing` is in scope.", "missing"),
                error("No variable `gone` is in scope.", "gone"),
            ]
        );
    }

    #[test]
    fn a_missing_argument_is_at_the_argument_list_or_else_at_the_name() {
        assert_eq!(
            errors(format!("{ARGUMENTS} iso(`field Root.A {{ x: leaf, y: leaf() }}`)").as_str()),
            vec![
                error("This selection does not pass `c`.", "leaf"),
                error("This selection does not pass `c`.", "()"),
            ]
        );
    }

    #[test]
    fn an_extra_argument_is_an_error_at_the_first_extra_argument() {
        assert_eq!(
            errors(format!("{ARGUMENTS} iso(`field Root.A {{ leaf(1, 2, 3) }}`)").as_str()),
            error(
                "The field takes 1 argument, and this selection passes 3.",
                "2"
            )
            .wrap_vec()
        );
    }

    #[test]
    fn two_entries_of_a_record_argument_with_one_key_are_an_error() {
        assert_eq!(
            errors(
                format!(
                    "{ARGUMENTS} iso(`field Root.A {{ user(Filter {{ id: \"a\", id: \"b\" }}) }}`)"
                )
                .as_str()
            ),
            error(
                "This record writes the key `id` more than once.",
                "Filter { id: \"a\", id: \"b\" }"
            )
            .wrap_vec()
        );
    }

    #[test]
    fn an_integer_that_a_number_does_not_hold_exactly_is_an_error() {
        assert_eq!(
            errors(
                format!("{ARGUMENTS} iso(`field Root.A {{ leaf(9007199254740993) }}`)").as_str()
            ),
            error(
                "This integer has no exact value as a `Number`.",
                "9007199254740993"
            )
            .wrap_vec()
        );
    }

    #[test]
    fn a_field_on_a_built_in_type_and_its_selections_have_no_error() {
        assert_eq!(
            errors(
                "iso(`field String.uppercase to String`) iso(`field String.shout to String { uppercase { uppercase } }`)"
            ),
            vec![]
        );
    }
}
