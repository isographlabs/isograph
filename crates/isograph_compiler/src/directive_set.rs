use common_lang_types::{
    DescriptionValue, DeserializationError, Diagnostic, DiagnosticResult, IsographDirectiveName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{option_type, source_position_type, string_type};
use iso_value_check::ParameterSource;
use isograph_parser::{
    Boolean, ConstructorPayload, EntityDeclaration, IsoLiteralItem, IsographFieldDirective,
    IsographFieldDirectiveList, NonConstantValue, ParsedIsoLiteral, RecordKeyDeclaration,
    VariableDeclaration, WrappedValue, items_that_parsed, positioned_items,
};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use serde::de::value::{
    BorrowedStrDeserializer, MapAccessDeserializer, MapDeserializer, SeqDeserializer,
};
use serde::de::{Deserializer, Error, IntoDeserializer, Visitor};
use span::WithSpan;

use crate::field_declaration::field_definition;
use crate::{ArgumentDefinition, ClientId, CompilationProfile, IsographDb, SelectableDefinition};

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase", const_into_str)]
pub enum Directive {
    Description,
    Disposable,
    Global,
    Id,
    Provided,
    Readonly,
    Source,
}

impl Directive {
    pub fn from_name(name: IsographDirectiveName) -> Option<Self> {
        name.lookup().parse().ok()
    }

    pub(crate) fn name(self) -> IsographDirectiveName {
        self.into_str().intern().to()
    }

    pub fn hover_text(self) -> &'static str {
        match self {
            Self::Description => {
                "A `field`, `entity`, `struct` or `enum` declaration, a record key, an enum variant and a parameter accept `@description`. It takes one string. The editor shows the string on hover."
            }
            Self::Disposable => {
                "Only field declarations accept `@disposable`. It takes no arguments. The field returns a value and a cleanup function."
            }
            Self::Global => {
                "Only parameters accept `@global`. It takes no arguments. The type cannot contain a type parameter. If a field or a `fn` reaches two such parameters with one name, they must have one type. The app passes the value of the parameter in the object that is the first argument of a top-level `fn`. A selection does not pass it, and it is not one of the other arguments of a `fn`."
            }
            Self::Id => {
                "Only record keys accept `@id`. It takes no arguments. The key is the ID of the record. The function of a field on the struct receives the ID as `self`. A struct has at most one key with `@id`."
            }
            Self::Provided => {
                "The host language provides the type of this entity, or a plugin provides the function of this field."
            }
            Self::Readonly => "A rename that would change this declaration is refused.",
            Self::Source => {
                "Says where this declaration comes from. The first argument is the path of a file, relative to the folder of the config. The second one is the position in the file, if it is known. Go to definition on the name in the declaration opens this place."
            }
        }
    }

    pub(crate) fn parameters(self) -> Vec<ArgumentDefinition> {
        match self {
            Self::Description => ArgumentDefinition {
                name: "text".intern().to(),
                type_: string_type().wrap_ok(),
                source: ParameterSource::Caller.wrap_ok(),
            }
            .wrap_vec(),
            Self::Source => vec![
                ArgumentDefinition {
                    name: "file".intern().to(),
                    type_: string_type().wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
                ArgumentDefinition {
                    name: "position".intern().to(),
                    type_: option_type(source_position_type()).wrap_ok(),
                    source: ParameterSource::Caller.wrap_ok(),
                },
            ],
            Self::Disposable | Self::Global | Self::Id | Self::Provided | Self::Readonly => {
                vec![]
            }
        }
    }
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

#[derive(Deserialize)]
struct IdDirectiveParameters {}

#[derive(Deserialize)]
struct DescriptionDirectiveParameters<'a> {
    text: &'a str,
}

/// The arguments of `@source`, which says where a declaration comes from.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SourceDirective<'a> {
    /// Relative to the config directory.
    pub file: &'a str,
    pub position: Option<SourcePosition>,
}

/// Both numbers count from 1. A column counts UTF-16 code units.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SourcePosition {
    pub line: f64,
    pub column: f64,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EmptyDirectiveSet {}

/// The directives of `id: UserId @id`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RecordKeyDirectiveSet {
    Id,
    None,
}

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: crate::SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let definition = field_definition(db, client, field)?;
    let Some(list) = definition.directive_set() else {
        return SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok();
    };
    let disposable = directive_parameters(list.item.reference(), Directive::Disposable.name())?;
    match disposable {
        Some(disposable) => {
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet { disposable })
        }
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
    .wrap_ok()
}

pub(crate) fn record_key_directive_set(
    key: &RecordKeyDeclaration,
) -> DiagnosticResult<RecordKeyDirectiveSet> {
    let Some(list) = key.directive_set.as_ref() else {
        return RecordKeyDirectiveSet::None.wrap_ok();
    };
    match directive_parameters(list.item.reference(), Directive::Id.name())? {
        Some(IdDirectiveParameters {}) => RecordKeyDirectiveSet::Id,
        None => RecordKeyDirectiveSet::None,
    }
    .wrap_ok()
}

/// `Err` when no directive is `@global` and a directive did not parse.
pub(crate) fn is_global(parameter: &VariableDeclaration) -> DiagnosticResult<bool> {
    let Some(list) = parameter.directive_set.as_ref() else {
        return false.wrap_ok();
    };
    find_directive(list.item.reference(), Directive::Global.name())
        .map(|directive| directive.is_some())
}

/// The text of `@description`. The directive has no text when its argument is
/// not a string.
pub fn written_description(
    directives: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> Option<DescriptionValue> {
    let list = directives?.item.reference();
    directive_parameters::<DescriptionDirectiveParameters>(list, Directive::Description.name())
        .ok()?
        .map(|parameters| parameters.text.intern().to())
}

/// The arguments of `@source`. `None` when an argument cannot be read.
pub fn written_source(
    directives: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> Option<SourceDirective<'_>> {
    directive_parameters(directives?.item.reference(), Directive::Source.name()).ok()?
}

/// The arguments of the directive `name`, as a struct with a member for each
/// parameter. `None` when no directive has the name. Arguments past the last
/// member are not read.
fn directive_parameters<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> DiagnosticResult<Option<T>> {
    find_directive(directives, name)?
        .map(|directive| T::deserialize(DirectiveDeserializer(directive.item.reference())))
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

pub(crate) fn readonly_directive_of(
    directives: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> Option<&WithSpan<IsographFieldDirective>> {
    directive_named(directives?.item.reference(), Directive::Readonly.name())
}

/// The directive `@provided` says that the host language has the type of an
/// entity, or that a plugin has the function of a field. `Err` when no
/// directive has the name and a directive did not parse.
pub(crate) fn provided_directive_of(
    directives: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> DiagnosticResult<Option<&WithSpan<IsographFieldDirective>>> {
    let Some(list) = directives else {
        return None.wrap_ok();
    };
    find_directive(list.item.reference(), Directive::Provided.name())
}

/// The declaration of an entity with the directive `@readonly`.
pub fn read_only_entity(parsed: &ParsedIsoLiteral) -> Option<&EntityDeclaration> {
    parsed
        .entity()
        .filter(|declaration| readonly_directive_of(declaration.directive_set.as_ref()).is_some())
}

/// The name of a declaration with the directive `@readonly`, like `User` or
/// `User.name`.
pub fn read_only_name(parsed: &ParsedIsoLiteral) -> Option<String> {
    let (directives, name) = match parsed.declaration()? {
        IsoLiteralItem::Entity(entity) => (
            entity.directive_set.as_ref(),
            entity.name.item.0.to_string(),
        ),
        IsoLiteralItem::Selectable(field) => (
            field.directive_set.as_ref(),
            SelectableDefinition::Field(field).to_string(),
        ),
        IsoLiteralItem::Loadable(_) => return None,
    };
    readonly_directive_of(directives).map(|_| name)
}

/// `Err` when no directive has the name and a directive did not parse.
fn find_directive(
    directives: &IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> DiagnosticResult<Option<&WithSpan<IsographFieldDirective>>> {
    if let Some(directive) = directive_named(directives, name) {
        return directive.wrap_some().wrap_ok();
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
            .flat_map(|list| positioned_items(list.item.0.as_slice()))
            .map(|argument| ValueDeserializer(argument.item.0.item.reference()));
        visitor.visit_seq(SeqDeserializer::new(arguments))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct option map struct enum identifier ignored_any
    }
}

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
            NonConstantValue::List(list) => {
                let items = positioned_items(list.0.as_slice())
                    .map(|item| ValueDeserializer(item.item.value.item.reference()));
                visitor.visit_seq(SeqDeserializer::new(items))
            }
            NonConstantValue::Entity(value) => {
                let payload = value.payload.as_ref().map_err(|()| did_not_parse())?;
                match payload.item.reference() {
                    ConstructorPayload::Wrapped(wrapped) => {
                        visitor.visit_seq(SeqDeserializer::new(wrapped_values(wrapped)))
                    }
                    ConstructorPayload::Record(record) => {
                        let entries = items_that_parsed(record.0.reference()).filter_map(|entry| {
                            let value = entry.item.value.as_ref().ok()?;
                            (
                                entry.item.name.item.0.lookup(),
                                ValueDeserializer(value.item.reference()),
                            )
                                .wrap_some()
                        });
                        visitor.visit_map(MapDeserializer::new(entries))
                    }
                }
            }
            NonConstantValue::Variant(value) => {
                let variant = value.variant.as_ref().map_err(|()| did_not_parse())?;
                let name = variant.item.0.lookup();
                match value.payload.as_ref() {
                    None => visitor.visit_enum(BorrowedStrDeserializer::new(name)),
                    Some(payload) => {
                        let entries =
                            wrapped_values(payload.item.reference()).map(|value| (name, value));
                        visitor
                            .visit_enum(MapAccessDeserializer::new(MapDeserializer::new(entries)))
                    }
                }
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        if let NonConstantValue::Variant(value) = self.0
            && let Ok(variant) = value.variant.as_ref()
        {
            let payload = value.payload.as_ref();
            let payload =
                payload.and_then(|payload| wrapped_values(payload.item.reference()).next());
            match (variant.item.0.lookup(), payload) {
                ("None", _) => return visitor.visit_none(),
                ("Some", Some(payload)) => return visitor.visit_some(payload),
                _ => {}
            }
        }
        self.deserialize_any(visitor)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

/// The values in the parentheses of `Year(1789)` or `Option.Some(1789)`.
fn wrapped_values(wrapped: &WrappedValue) -> impl Iterator<Item = ValueDeserializer<'_>> {
    positioned_items(wrapped.0.as_slice())
        .map(|value| ValueDeserializer(value.item.0.item.reference()))
}

fn did_not_parse() -> DeserializationError {
    DeserializationError::custom("An argument did not parse.")
}

#[cfg(test)]
mod tests {
    use common_lang_types::Diagnostic;
    use intern::Lookup;
    use intern::string_key::Intern;
    use isograph_parser::{
        EntityBody, IsoLiteralItem, IsographFieldDirectiveList, items_that_parsed,
        parse_iso_literal,
    };
    use prelude::Postfix;

    use serde::Deserialize;

    use super::{
        DisposableDirectiveSet, EmptyDirectiveSet, RecordKeyDirectiveSet,
        SelectableDeclarationDirectiveSet, directive_parameters, field_directive_set,
        record_key_directive_set, written_description,
    };
    use crate::test_profile::{CLIENT, db_with, source_path};

    #[test]
    fn a_key_with_an_id_directive_has_the_directive_set_id() {
        let parsed = parse_iso_literal("struct User { id: Number @id, name: String }");
        let Ok(IsoLiteralItem::Entity(declaration)) = parsed.item.map(|item| item.item.item.item)
        else {
            panic!("the fixture is a struct declaration");
        };
        let Some(Ok(body)) = declaration.body else {
            panic!("the fixture has a body");
        };
        let EntityBody::Record(record) = body.item else {
            panic!("the fixture has keys");
        };
        assert_eq!(
            items_that_parsed(record.0.reference())
                .map(|key| record_key_directive_set(key.item.reference()))
                .collect::<Vec<_>>(),
            [
                RecordKeyDirectiveSet::Id.wrap_ok(),
                RecordKeyDirectiveSet::None.wrap_ok()
            ]
        );
    }

    #[test]
    fn a_description_is_the_text_of_the_directive() {
        for (directives, expected) in [
            (r#"@description("a")"#, "a".wrap_some()),
            (r#"@disposable @description("a")"#, "a".wrap_some()),
            (r#"@updatable(: 2) @description("a")"#, "a".wrap_some()),
            ("@disposable", None),
            ("@description", None),
            ("@description(1)", None),
        ] {
            let text = format!("field Root.a {directives}");
            let Ok(IsoLiteralItem::Selectable(declaration)) = parse_iso_literal(text.as_str())
                .item
                .map(|item| item.item.item.item)
            else {
                panic!("the fixture is a field declaration");
            };
            assert_eq!(
                written_description(declaration.directive_set.as_ref()).map(Lookup::lookup),
                expected,
                "{directives}"
            );
        }
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct ExampleDirectiveParameters {
        label: String,
        count: f64,
    }

    #[test]
    fn the_arguments_of_a_directive_are_read_in_the_order_of_its_parameters() {
        let read = |arguments: &str| {
            let list = directives_of_field(format!("field Root.a @example{arguments}").as_str());
            directive_parameters::<ExampleDirectiveParameters>(
                list.reference(),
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

    fn directives_of_field(text: &str) -> IsographFieldDirectiveList {
        let Ok(IsoLiteralItem::Selectable(declaration)) =
            parse_iso_literal(text).item.map(|item| item.item.item.item)
        else {
            panic!("the fixture is a field declaration");
        };
        declaration
            .directive_set
            .expect("the fixture writes a directive")
            .item
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct TermDirectiveParameters {
        term: Term,
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct Term {
        start: Option<Year>,
        end: Option<Year>,
        parties: Vec<Party>,
    }

    #[derive(Deserialize, Debug, PartialEq)]
    struct Year(f64);

    #[derive(Deserialize, Debug, PartialEq)]
    enum Party {
        None,
        Named(String),
    }

    #[test]
    fn an_argument_can_be_every_constant_value() {
        let list = directives_of_field(
            r#"field Root.a @example(Term { end: Option.None, start: Option.Some(Year(1789)), parties: [Party.None, Party.Named("a")] })"#,
        );
        let term = Term {
            start: Year(1789.0).wrap_some(),
            end: None,
            parties: vec![Party::None, Party::Named("a".to_owned())],
        };
        assert_eq!(
            directive_parameters(list.reference(), "example".intern().to()),
            TermDirectiveParameters { term }.wrap_some().wrap_ok()
        );
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let mut db = db_with(&[]);
        db.insert_disk_file(
            source_path("src/a.ts"),
            "iso(`entity User`) iso(`field Root.disposable to User @disposable`) iso(`field Root.plain to User`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                CLIENT,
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
            let mut db = db_with(&[]);
            db.insert_disk_file(
                source_path("src/a.ts"),
                format!("iso(`field Root.a {directives}`)"),
            );
            field_directive_set(
                db.reference(),
                CLIENT,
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
            ("@description(1) @disposable", disposable),
            ("@description(: 2)", none),
        ] {
            assert_eq!(set_of(directives), expected.wrap_ok(), "{directives}");
        }
        assert_eq!(
            set_of("@updatable @"),
            Diagnostic::new("A directive name did not parse.", None).wrap_err()
        );
    }
}
