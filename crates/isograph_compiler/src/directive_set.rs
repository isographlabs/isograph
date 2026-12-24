use std::fmt;

use common_lang_types::{
    DeserializationError, Diagnostic, DiagnosticResult, IsographDirectiveName,
};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_parser::{
    Argument, Boolean, IsographFieldDirective, IsographFieldDirectiveList, NonConstantValue,
    every_item,
};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::{MapDeserializer, SeqDeserializer};
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

use crate::field_declaration::{field_declaration_diagnostic, field_literal};
use crate::{ClientId, CompilationProfile, IsographDb};

#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(from = "SelectableDeclarationDirectives")]
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SelectableDeclarationDirectives {
    disposable: Option<DisposableDirectiveParameters>,
}

impl From<SelectableDeclarationDirectives> for SelectableDeclarationDirectiveSet {
    fn from(directives: SelectableDeclarationDirectives) -> Self {
        match directives.disposable {
            Some(disposable) => Self::Disposable(DisposableDirectiveSet { disposable }),
            None => Self::None(EmptyDirectiveSet {}),
        }
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DisposableDirectiveSet {
    pub disposable: DisposableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DisposableDirectiveParameters {}

/// The directives of `id: UserId @id`.
#[derive(Deserialize)]
#[serde(from = "RecordKeyDirectives")]
pub(crate) enum RecordKeyDirectiveSet {
    Id,
    None,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RecordKeyDirectives {
    id: Option<IdDirectiveParameters>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct IdDirectiveParameters {}

impl From<RecordKeyDirectives> for RecordKeyDirectiveSet {
    fn from(directives: RecordKeyDirectives) -> Self {
        match directives.id {
            Some(IdDirectiveParameters {}) => Self::Id,
            None => Self::None,
        }
    }
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EmptyDirectiveSet {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A directive name did not parse.")]
pub struct UnparsedDirectiveError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("An argument of the directive `@{0}` did not parse.")]
pub struct UnparsedDirectiveArgumentError(pub IsographDirectiveName);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum DirectiveSetError {
    #[error("{0}")]
    UnparsedDirective(UnparsedDirectiveError),
    #[error("{0}")]
    UnparsedArgument(UnparsedDirectiveArgumentError),
    #[from(skip)]
    #[error("The directive `@{0}` is not accepted.")]
    UnknownDirective(IsographDirectiveName),
    #[error("{0}")]
    Deserialization(DeserializationError),
}

impl Error for DirectiveSetError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        DirectiveSetError::Deserialization(DeserializationError::custom(message))
    }

    fn unknown_field(name: &str, _: &'static [&'static str]) -> Self {
        DirectiveSetError::UnknownDirective(name.intern().to())
    }
}

pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DirectiveSetError> {
    let directives = directives
        .0
        .iter()
        .map(|directive| {
            let directive = directive.as_ref().map_err(|()| UnparsedDirectiveError)?;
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

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: crate::SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(list) = literal.item.directive_set.as_ref() else {
        return SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok();
    };
    let disposable = find_directive(list.item.reference(), "disposable".intern().to())
        .map_err(|error| Diagnostic::new(error.to_string(), None))?;
    match disposable {
        Some(_) => SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default()),
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
    .wrap_ok()
}

/// `Err` when no directive has the name and a directive did not parse.
fn find_directive(
    directives: &IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> Result<Option<&IsographFieldDirective>, UnparsedDirectiveError> {
    let found = directives
        .0
        .iter()
        .flatten()
        .find(|directive| directive.item.name.item.0 == name);
    if let Some(directive) = found {
        return directive.item.reference().wrap_some().wrap_ok();
    }
    if directives.0.iter().any(Result::is_err) {
        return UnparsedDirectiveError.wrap_err();
    }
    None.wrap_ok()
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
                .map(|argument| ValueDeserializer(argument.item.0.item.reference())),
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

struct ValueDeserializer<'de>(&'de NonConstantValue);

impl<'de> IntoDeserializer<'de, DirectiveSetError> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        match self.0 {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Number(value) => {
                let number = value
                    .0
                    .lookup()
                    .parse()
                    .map_err(DirectiveSetError::custom)?;
                visitor.visit_f64(number)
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
    use common_lang_types::Diagnostic;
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
    use crate::{ClientId, IsographDb};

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
        field_declaration(format!("field Root.user to User {directives}").reference())
            .directive_set
            .expect("the fixture writes a directive list")
            .item
    }

    fn selection_directives(directives: &str) -> IsographFieldDirectiveList {
        field_declaration(format!("field Root.Foo {{ bar {directives} }}").reference())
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
            .item
            .item
            .directive_set()
            .expect("the fixture writes a directive list")
            .item
            .clone()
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
            "iso(`entity User`) iso(`field Root.disposable to User @disposable`) iso(`field Root.plain to User`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", selectable),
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
        assert_eq!(
            set_of("missing"),
            Diagnostic::new("Field `Root.missing` is not defined.".to_owned(), None).wrap_err()
        );
    }

    #[test]
    fn a_mistake_in_a_directive_does_not_hide_which_directives_a_field_has() {
        let set_of = |directives: &str| {
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(
                "src/a.ts".intern().to(),
                format!("iso(`field Root.a {directives}`)"),
            );
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", "a"),
            )
            .clone()
        };
        let disposable =
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default());
        let none = SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {});
        for (directives, expected) in [
            ("@disposable(1)", disposable),
            ("@disposable(: 2)", disposable),
            ("@disposable @disposable", disposable),
            ("@updatable @disposable", disposable),
            ("@ @disposable", disposable),
            ("@updatable(: 2)", none),
        ] {
            assert_eq!(set_of(directives), expected.wrap_ok(), "{directives}");
        }
        assert_eq!(
            set_of("@updatable @"),
            Diagnostic::new("A directive name did not parse.".to_owned(), None).wrap_err()
        );
    }
}
