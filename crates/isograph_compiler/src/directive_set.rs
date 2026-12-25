use common_lang_types::{
    DeserializationError, Diagnostic, DiagnosticResult, IsographDirectiveName,
};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_parser::{
    Boolean, IsographFieldDirective, IsographFieldDirectiveList, NonConstantValue,
};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::SeqDeserializer;
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

use crate::field_declaration::{field_declaration_diagnostic, field_literal};
use crate::validation::DirectiveTarget;
use crate::{ArgumentDefinition, ClientId, CompilationProfile, IsographDb};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectiveDefinition {
    pub name: IsographDirectiveName,
    /// The only place that accepts the directive.
    pub target: DirectiveTarget,
    pub parameters: Vec<ArgumentDefinition>,
    pub description: &'static str,
}

pub(crate) fn disposable_directive() -> DirectiveDefinition {
    DirectiveDefinition {
        name: "disposable".intern().to(),
        target: DirectiveTarget::Field,
        parameters: vec![],
        description: "The function of this field returns a pair of a value and a cleanup function. Isograph calls the cleanup function when the value is no longer used.",
    }
}

pub(crate) fn id_directive() -> DirectiveDefinition {
    DirectiveDefinition {
        name: "id".intern().to(),
        target: DirectiveTarget::RecordKey,
        parameters: vec![],
        description: "This key identifies the record. A struct can have only one key with `@id`.",
    }
}

/// Every directive.
pub fn directive_definitions() -> [DirectiveDefinition; 2] {
    [disposable_directive(), id_directive()]
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DisposableDirectiveSet {
    pub disposable: DisposableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DisposableDirectiveParameters {}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EmptyDirectiveSet {}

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
    let disposable = directive_parameters(list.item.reference(), disposable_directive().name)?;
    match disposable {
        Some(disposable) => {
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet { disposable })
        }
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
    .wrap_ok()
}

/// The arguments of the directive `name`, as a struct with a member for each
/// parameter. `None` when no directive has the name. Arguments past the last
/// member are not read.
fn directive_parameters<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> DiagnosticResult<Option<T>> {
    find_directive(directives, name)?
        .map(|directive| T::deserialize(DirectiveDeserializer(directive)))
        .transpose()
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}

pub(crate) fn directive_named(
    directives: &IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> Option<&WithSpan<IsographFieldDirective>> {
    directives
        .0
        .iter()
        .flatten()
        .find(|directive| directive.item.name.item.0 == name)
}

/// `Err` when no directive has the name and a directive did not parse.
fn find_directive(
    directives: &IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> DiagnosticResult<Option<&IsographFieldDirective>> {
    if let Some(directive) = directive_named(directives, name) {
        return directive.item.reference().wrap_some().wrap_ok();
    }
    if directives.0.iter().any(Result::is_err) {
        return Diagnostic::new("A directive name did not parse.", None).wrap_err();
    }
    None.wrap_ok()
}

struct DirectiveDeserializer<'de>(&'de IsographFieldDirective);

impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        let arguments = self
            .0
            .arguments
            .iter()
            .flat_map(|list| list.item.0.iter())
            .map(|slot| {
                ValueDeserializer(
                    slot.item
                        .as_ref()
                        .ok()
                        .map(|argument| argument.item.item.0.item.reference()),
                )
            });
        visitor.visit_seq(SeqDeserializer::new(arguments))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct option map struct enum identifier ignored_any
    }
}

/// `None` is an argument that did not parse.
struct ValueDeserializer<'de>(Option<&'de NonConstantValue>);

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
        let Some(value) = self.0 else {
            return DeserializationError::custom("An argument did not parse.").wrap_err();
        };
        match value {
            NonConstantValue::String(value) => visitor.visit_borrowed_str(value.0.lookup()),
            NonConstantValue::Number(value) => {
                let number = value
                    .0
                    .lookup()
                    .parse()
                    .map_err(DeserializationError::custom)?;
                visitor.visit_f64(number)
            }
            NonConstantValue::Boolean(value) => visitor.visit_bool(match value.0 {
                Boolean::True => true,
                Boolean::False => false,
            }),
            NonConstantValue::Variable(_) => {
                DeserializationError::custom("A directive argument cannot be a variable.")
                    .wrap_err()
            }
            NonConstantValue::Entity(_) | NonConstantValue::Variant(_) => {
                DeserializationError::custom("A directive argument cannot be a constructed value.")
                    .wrap_err()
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
    use common_lang_types::Diagnostic;
    use intern::string_key::Intern;
    use isograph_parser::{IsoLiteralItem, parse_iso_literal};
    use prelude::Postfix;

    use serde::Deserialize;

    use super::{
        DisposableDirectiveSet, EmptyDirectiveSet, SelectableDeclarationDirectiveSet,
        directive_parameters, field_directive_set,
    };
    use crate::test_profile::{TestProfile, source_path};
    use crate::{ClientId, IsographDb};

    #[derive(Deserialize, Debug, PartialEq)]
    struct ExampleDirectiveParameters {
        label: String,
        count: f64,
    }

    #[test]
    fn the_arguments_of_a_directive_are_read_in_the_order_of_its_parameters() {
        let read = |arguments: &str| {
            let text = format!("field Root.a @example{arguments}");
            let Ok(IsoLiteralItem::Selectable(declaration)) = parse_iso_literal(text.as_str())
                .item
                .map(|item| item.item.item.item)
            else {
                panic!("the fixture is a field declaration");
            };
            let list = declaration
                .directive_set
                .expect("the fixture writes a directive");
            directive_parameters::<ExampleDirectiveParameters>(
                list.item.reference(),
                "example".intern().to(),
            )
            .ok()
        };
        let example = ExampleDirectiveParameters {
            label: "a".to_owned(),
            count: 1.0,
        };
        assert_eq!(read(r#"("a", 1)"#), example.wrap_some().wrap_some());
        for arguments in [
            "",
            r#"("a")"#,
            r#"(1, "a")"#,
            r#"("a", size)"#,
            r#"("a", : 1)"#,
        ] {
            assert_eq!(read(arguments), None, "{arguments}");
        }
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            source_path("src/a.ts"),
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
            Diagnostic::new("Field `Root.missing` is not defined.", None).wrap_err()
        );
    }

    #[test]
    fn a_mistake_in_a_directive_does_not_hide_which_directives_a_field_has() {
        let set_of = |directives: &str| {
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(
                source_path("src/a.ts"),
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
            Diagnostic::new("A directive name did not parse.", None).wrap_err()
        );
    }
}
