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
use serde::de::value::MapDeserializer;
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

use crate::field_declaration::field_declaration_diagnostic;
use crate::{ClientId, CompilationProfile, IsographDb, field_declaration};

/// The directives a `field` declaration accepts: `@disposable`, or none.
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

/// No directive. What an `entity`, an `entrypoint` and a selection accept.
#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EmptyDirectiveSet {}

/// An argument of this directive did not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("An argument of the directive `@{0}` did not parse.")]
pub struct UnparsedDirectiveArgumentError(pub IsographDirectiveName);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum DirectiveSetError {
    #[error("{0}")]
    UnparsedArgument(UnparsedDirectiveArgumentError),
    #[error("{0}")]
    Deserialization(DeserializationError),
}

/// `directives` as the directive set `T`.
pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DirectiveSetError> {
    from_directives(directives.0.iter())
}

/// The directive set of the `field` declaration of `field`. A declaration without a directive
/// list has the set that no directive deserializes to.
#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .map_err(|error| field_declaration_diagnostic(field, error.dereference()))?;
    from_directives(
        declaration
            .declaration
            .directive_set
            .iter()
            .flat_map(|list| list.item.0.iter()),
    )
    .map_err(|error| Diagnostic::new(error.to_string(), None))
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DirectiveSetError> {
    let directives = directives
        .map(|directive| {
            let name = directive.item.name.item.0;
            directive
                .item
                .arguments
                .as_ref()
                .map_or_else(
                    || Vec::new().wrap_ok(),
                    |list| every_item(list.item.0.reference()),
                )
                .map(|arguments| (name.lookup(), DirectiveDeserializer(arguments)))
                .map_err(|_| UnparsedDirectiveArgumentError(name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    T::deserialize(MapDeserializer::new(directives.into_iter()))
        .map_err(DirectiveSetError::Deserialization)
}

/// One directive, as the map of its arguments.
struct DirectiveDeserializer<'de>(Vec<&'de WithSpan<Argument>>);

impl<'de> IntoDeserializer<'de, DeserializationError> for DirectiveDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_map(MapDeserializer::new(self.0.into_iter().map(|argument| {
            (
                argument.item.name.item.0.lookup(),
                ValueDeserializer(argument.item.value.item.reference()),
            )
        })))
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

/// The value of one argument of a directive.
struct ValueDeserializer<'de>(&'de NonConstantValue);

impl<'de> IntoDeserializer<'de, DeserializationError> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        match self.0 {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Integer(value) => visitor.visit_i64(value.0),
            NonConstantValue::Boolean(value) => visitor.visit_bool(match value.0 {
                Boolean::True => true,
                Boolean::False => false,
            }),
            NonConstantValue::Null(_) => visitor.visit_none(),
            NonConstantValue::Variable(_) => {
                DeserializationError::custom("A directive argument cannot be a variable.")
                    .wrap_err()
            }
            NonConstantValue::Object(_) => {
                DeserializationError::custom("A directive argument cannot be an object.").wrap_err()
            }
            NonConstantValue::List(_) => {
                DeserializationError::custom("A directive argument cannot be a list.").wrap_err()
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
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
    use crate::test_profile::TestProfile;
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

    /// The `field` declaration that `text` parses to, without a parse error.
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

    /// The directive list of `field Query.user to User <directives>`.
    fn declaration_directives(directives: &str) -> IsographFieldDirectiveList {
        field_declaration(&format!("field Query.user to User {directives}"))
            .directive_set
            .expect("the fixture writes a directive list")
            .item
    }

    /// The directive list of the one selection of `field Query.Foo { bar <directives> }`.
    fn selection_directives(directives: &str) -> IsographFieldDirectiveList {
        field_declaration(&format!("field Query.Foo {{ bar {directives} }}"))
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
    fn a_variable_an_object_or_a_list_argument_is_an_error() {
        let accepted = [
            "@disposable(x: $v)",
            "@disposable(x: { a: 1 })",
            "@disposable(x: [1])",
        ]
        .into_iter()
        .filter(|directives| {
            directive_set::<SelectableDeclarationDirectiveSet>(&declaration_directives(directives))
                .is_ok()
        })
        .collect::<Vec<&str>>();
        assert_eq!(accepted, Vec::<&str>::new());
    }

    #[test]
    fn loadable_is_not_the_empty_set() {
        assert!(directive_set::<EmptyDirectiveSet>(&selection_directives("@loadable")).is_err());
    }

    #[test]
    fn disposable_on_a_field_declaration_is_the_disposable_set() {
        assert_eq!(
            directive_set::<SelectableDeclarationDirectiveSet>(&declaration_directives(
                "@disposable"
            )),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
    }

    #[test]
    fn disposable_with_an_empty_argument_list_is_the_disposable_set() {
        assert_eq!(
            directive_set::<SelectableDeclarationDirectiveSet>(&declaration_directives(
                "@disposable()"
            )),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
    }

    #[test]
    fn a_field_declaration_rejects_an_argument_an_unknown_or_a_repeated_directive() {
        let accepted = [
            "@disposable(x: 1)",
            "@disposable @disposable",
            "@updatable",
            "@disposable @updatable",
        ]
        .into_iter()
        .filter(|directives| {
            directive_set::<SelectableDeclarationDirectiveSet>(&declaration_directives(directives))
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
            FileMembership {
                source_file: IncludeFile::Include,
            },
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
            "iso(`entity Query`) iso(`field Query.only @disposable(b 2)`) iso(`field Query.second @disposable(a: 1, b 2)`) iso(`field Query.unknown @updatable(b 2)`) iso(`field Query.empty @disposable()`)".to_owned(),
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
