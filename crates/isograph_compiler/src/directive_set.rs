use common_lang_types::DeserializationError;
use intern::Lookup;
use isograph_parser::{
    Boolean, IsographFieldDirective, IsographFieldDirectiveList, NonConstantValue,
};
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::MapDeserializer;
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

/// The directives a selection accepts: `@loadable`, or none.
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectionDirectiveSet {
    Loadable(LoadableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveSet {
    pub loadable: LoadableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveParameters {}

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

/// No directive. What an `entrypoint` accepts.
#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EmptyDirectiveSet {}

/// `directives` as the directive set `T`.
pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DeserializationError> {
    from_directives(directives.0.iter())
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DeserializationError> {
    T::deserialize(MapDeserializer::new(directives.map(|directive| {
        (
            directive.item.name.item.0.lookup(),
            DirectiveDeserializer(directive.item.reference()),
        )
    })))
}

/// One directive, as the map of its arguments.
struct DirectiveDeserializer<'de>(&'de IsographFieldDirective);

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
        visitor.visit_map(MapDeserializer::new(
            self.0
                .arguments
                .iter()
                .flat_map(|list| list.item.0.iter())
                .filter_map(|slot| slot.item.item.as_ref())
                .map(|argument| {
                    (
                        argument.item.name.item.0.lookup(),
                        ValueDeserializer(argument.item.value.item.reference()),
                    )
                }),
        ))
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
    use isograph_parser::{
        IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, parse_iso_literal,
    };
    use prelude::Postfix;

    use super::{
        DisposableDirectiveSet, EmptyDirectiveSet, LoadableDirectiveSet,
        SelectableDeclarationDirectiveSet, SelectionDirectiveSet, directive_set,
    };

    /// The `field` declaration that `text` parses to, without a parse error.
    fn field_declaration(text: &str) -> SelectableDeclaration {
        let parsed = parse_iso_literal(text);
        assert_eq!(parsed.errors, vec![], "{text}");
        let item = parsed
            .item
            .and_then(|parse| parse.item.item)
            .expect("the fixture parses a declaration")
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
            .and_then(|slot| slot.item.item)
            .expect("the fixture selects bar")
            .item
            .directive_set
            .expect("the fixture writes a directive list")
            .item
    }

    #[test]
    fn loadable_is_the_loadable_set() {
        assert_eq!(
            directive_set::<SelectionDirectiveSet>(&selection_directives("@loadable")),
            SelectionDirectiveSet::Loadable(LoadableDirectiveSet::default()).wrap_ok()
        );
    }

    #[test]
    fn loadable_with_an_empty_argument_list_is_the_loadable_set() {
        assert_eq!(
            directive_set::<SelectionDirectiveSet>(&selection_directives("@loadable()")),
            SelectionDirectiveSet::Loadable(LoadableDirectiveSet::default()).wrap_ok()
        );
    }

    #[test]
    fn an_argument_an_unknown_directive_or_a_repeated_directive_is_an_error() {
        let accepted: Vec<&str> = [
            "@loadable(x: 1)",
            "@updatable",
            "@loadable @loadable",
            "@loadable @updatable",
        ]
        .into_iter()
        .filter(|directives| {
            directive_set::<SelectionDirectiveSet>(&selection_directives(directives)).is_ok()
        })
        .collect();
        assert_eq!(accepted, Vec::<&str>::new());
    }

    #[test]
    fn a_variable_an_object_or_a_list_argument_is_an_error() {
        let accepted: Vec<&str> = [
            "@loadable(x: $v)",
            "@loadable(x: { a: 1 })",
            "@loadable(x: [1])",
        ]
        .into_iter()
        .filter(|directives| {
            directive_set::<SelectionDirectiveSet>(&selection_directives(directives)).is_ok()
        })
        .collect();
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
        let accepted: Vec<&str> = [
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
        .collect();
        assert_eq!(accepted, Vec::<&str>::new());
    }
}
