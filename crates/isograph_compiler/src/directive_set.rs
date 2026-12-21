use std::fmt;

use common_lang_types::{
    DeserializationError, Diagnostic, DiagnosticResult, EntityNameAndSelectableName,
    IsographDirectiveName,
};
use intern::Lookup;
use isograph_parser::{
    Argument, Boolean, IsographFieldDirective, IsographFieldDirectiveList, NonConstantValue,
    every_item,
};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::{Span, WithSpan};

use crate::field_declaration::{field_declaration_diagnostic, field_literal};
use crate::number::fraction_or_exponent;
use crate::validation::ValidationError;
use crate::{ClientId, CompilationProfile, IsographDb};

#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DisposableDirectiveSet {
    pub disposable: DisposableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DisposableDirectiveParameters {}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EmptyDirectiveSet {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("An argument of the directive `@{0}` did not parse.")]
pub struct UnparsedDirectiveArgumentError(pub IsographDirectiveName);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum DirectiveSetError {
    #[error("A directive name did not parse.")]
    UnparsedDirective,
    #[error("{0}")]
    UnparsedArgument(UnparsedDirectiveArgumentError),
    #[error("{0}")]
    Deserialization(DeserializationError),
    /// The span of the integer in its literal.
    #[from(skip)]
    #[error("{}", ValidationError::IntegerDoesNotFitI64)]
    IntegerDoesNotFitI64(Span),
}

impl Error for DirectiveSetError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        DirectiveSetError::Deserialization(DeserializationError::custom(message))
    }
}

pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DirectiveSetError> {
    from_directives(directives.0.iter())
}

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let directives = literal.item.directive_set.as_ref();
    if let Some(list) = directives
        && let Some(error) = literal.bracket_errors_in(list.location).next()
    {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    from_directives(directives.into_iter().flat_map(|list| list.item.0.iter()))
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de Result<WithSpan<IsographFieldDirective>, ()>>,
) -> Result<T, DirectiveSetError> {
    let directives = directives
        .map(|directive| {
            let directive = directive
                .as_ref()
                .map_err(|()| DirectiveSetError::UnparsedDirective)?;
            let name = directive.item.name.item.0;
            let arguments = directive
                .item
                .arguments
                .as_ref()
                .map_or_else(
                    || Vec::new().wrap_ok(),
                    |list| every_item(list.item.0.reference()),
                )
                .map_err(|_| UnparsedDirectiveArgumentError(name))?;
            (name.lookup(), DirectiveDeserializer(arguments)).wrap_ok::<DirectiveSetError>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    T::deserialize(MapDeserializer::new(directives.into_iter()))
}

struct DirectiveDeserializer<'de>(Vec<&'de WithSpan<Argument>>);

impl<'de> IntoDeserializer<'de, DirectiveSetError> for DirectiveDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        SeqDeserializer::new(
            self.0
                .into_iter()
                .map(|argument| ValueDeserializer(argument.item.0.reference())),
        )
        .deserialize_any(visitor)
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DirectiveSetError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

struct ValueDeserializer<'de>(&'de WithSpan<NonConstantValue>);

impl<'de> IntoDeserializer<'de, DirectiveSetError> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        match self.0.item.reference() {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Number(value) => {
                let text = value.0.lookup();
                if fraction_or_exponent(text).is_some() {
                    return DirectiveSetError::custom(
                        "A directive argument cannot be a floating-point value.",
                    )
                    .wrap_err();
                }
                visitor.visit_i64(
                    text.parse()
                        .map_err(|_| DirectiveSetError::IntegerDoesNotFitI64(self.0.location))?,
                )
            }
            NonConstantValue::Boolean(value) => visitor.visit_bool(match value.0 {
                Boolean::True => true,
                Boolean::False => false,
            }),
            NonConstantValue::Variable(_) => {
                DirectiveSetError::custom("A directive argument cannot be a variable.").wrap_err()
            }
            NonConstantValue::Entity(_) | NonConstantValue::Variant(_) => {
                DirectiveSetError::custom("A directive argument cannot be a constructed value.")
                    .wrap_err()
            }
            NonConstantValue::List(_) => {
                DirectiveSetError::custom("A directive argument cannot be a list.").wrap_err()
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DirectiveSetError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, EntityNameAndSelectableName};
    use intern::string_key::Intern;
    use isograph_parser::{
        IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, parse_iso_literal,
    };
    use prelude::Postfix;

    use super::{
        DisposableDirectiveSet, EmptyDirectiveSet, SelectableDeclarationDirectiveSet,
        directive_set, field_directive_set,
    };
    use crate::test_profile::{SOURCE_FILE, TestProfile};
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

    fn field_declaration(text: &str) -> SelectableDeclaration {
        let parsed = parse_iso_literal(text);
        assert_eq!(parsed.errors, vec![], "{text}");
        let item = parsed
            .item
            .expect("the fixture parses a declaration")
            .item
            .item
            .item;
        let IsoLiteralItem::Selectable(declaration) = item else {
            panic!("the fixture is a field declaration, got {item:?}");
        };
        declaration
    }

    fn declaration_directives(directives: &str) -> IsographFieldDirectiveList {
        field_declaration(format!("field Query.user to User {directives}").reference())
            .directive_set
            .expect("the fixture writes a directive list")
            .item
    }

    fn selection_directives(directives: &str) -> IsographFieldDirectiveList {
        field_declaration(format!("field Query.Foo {{ bar {directives} }}").reference())
            .selection_set
            .expect("the fixture writes a selection set")
            .item
            .0
            .into_iter()
            .next()
            .and_then(|slot| slot.item.ok())
            .expect("the fixture selects bar")
            .item
            .item
            .directive_set
            .expect("the fixture writes a directive list")
            .item
    }

    #[test]
    fn a_variable_or_a_list_argument_is_an_error() {
        assert!(
            ["@disposable(v)", "@disposable([1])"]
                .into_iter()
                .all(|directives| {
                    directive_set::<SelectableDeclarationDirectiveSet>(
                        declaration_directives(directives).reference(),
                    )
                    .is_err()
                })
        );
    }

    #[test]
    fn loadable_is_not_the_empty_set() {
        assert!(
            directive_set::<EmptyDirectiveSet>(selection_directives("@loadable").reference())
                .is_err()
        );
    }

    #[test]
    fn disposable_on_a_field_declaration_is_the_disposable_set() {
        assert_eq!(
            directive_set::<SelectableDeclarationDirectiveSet>(
                declaration_directives("@disposable").reference()
            ),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
    }

    #[test]
    fn disposable_with_an_empty_argument_list_is_the_disposable_set() {
        assert_eq!(
            directive_set::<SelectableDeclarationDirectiveSet>(
                declaration_directives("@disposable()").reference()
            ),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
    }

    #[test]
    fn a_field_declaration_rejects_an_argument_an_unknown_or_a_repeated_directive() {
        let accepted = [
            "@disposable(1)",
            "@disposable @disposable",
            "@updatable",
            "@disposable @updatable",
        ]
        .into_iter()
        .filter(|directives| {
            directive_set::<SelectableDeclarationDirectiveSet>(
                declaration_directives(directives).reference(),
            )
            .is_ok()
        })
        .collect::<Vec<&str>>();
        assert_eq!(accepted, Vec::<&str>::new());
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            "src/a.ts".intern().to(),
            SOURCE_FILE,
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.disposable to User @disposable`) iso(`field Query.plain to User`) iso(`field Query.updatable to User @updatable`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                ClientId(1),
                EntityNameAndSelectableName {
                    parent_entity_name: "Query".intern().to(),
                    selectable_name: selectable.intern().to(),
                },
            )
            .clone()
        };
        assert_eq!(
            set_of("disposable"),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
        assert_eq!(
            set_of("plain"),
            SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok()
        );
        let updatable = set_of("updatable");
        assert!(
            matches!(
                updatable.as_ref(),
                Err(error) if error.0.message.starts_with("Error when deserializing.")
            ),
            "{updatable:?}"
        );
        assert_eq!(
            set_of("missing"),
            Diagnostic::new("Field `Query.missing` is not defined.".to_owned(), None).wrap_err()
        );
    }

    #[test]
    fn a_directive_argument_that_did_not_parse_is_an_error_that_names_the_directive() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            "src/a.ts".intern().to(),
            FileMembership {
                source_file: IncludeFile::Include,
            },
            "iso(`entity Query`) iso(`field Query.only @disposable(: 2)`) iso(`field Query.second @disposable(1, : 2)`) iso(`field Query.unknown @updatable(: 2)`) iso(`field Query.empty @disposable()`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                ClientId(1),
                EntityNameAndSelectableName {
                    parent_entity_name: "Query".intern().to(),
                    selectable_name: selectable.intern().to(),
                },
            )
            .clone()
        };
        let unparsed = |directive: &str| {
            Diagnostic::new(
                format!("An argument of the directive `@{directive}` did not parse."),
                None,
            )
            .wrap_err()
        };
        assert_eq!(set_of("only"), unparsed("disposable"));
        assert_eq!(set_of("second"), unparsed("disposable"));
        assert_eq!(set_of("unknown"), unparsed("updatable"));
        assert_eq!(
            set_of("empty"),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
    }
}
