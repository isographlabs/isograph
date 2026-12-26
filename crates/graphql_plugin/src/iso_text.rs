use std::fmt;

use common_lang_types::{
    DescriptionValue, EntityName, RelativePathToSourceFile, SelectableName, VariableName,
    VariantName,
};
use graphql_schema_parser::{NullableTypeAnnotation, TypeAnnotation};
use intern::Lookup;
use isograph_parser::{LineEnding, format_standalone_declaration, parse_iso_literal};
use lsp_types::{Position, Range};
use prelude::Postfix;

/// Formats a declaration as `isograph format` does.
pub(crate) fn formatted(declaration: &impl fmt::Display) -> String {
    let text = declaration.to_string();
    let parsed = parse_iso_literal(text.as_str());
    format_standalone_declaration(text.as_str(), parsed.tokens.as_slice(), LineEnding::Lf)
}

#[derive(derive_more::Display)]
#[display("struct {name} @readonly {origin} {{ {} }}", comma_separated(members))]
pub(crate) struct StructDeclaration {
    pub name: EntityName,
    pub origin: Origin,
    pub members: Vec<Member>,
}

#[derive(derive_more::Display)]
#[display("enum {name} @readonly {origin} {{ {} }}", comma_separated(variants))]
pub(crate) struct EnumDeclaration<TVariant: fmt::Display> {
    pub name: EntityName,
    pub origin: Origin,
    pub variants: Vec<TVariant>,
}

#[derive(derive_more::Display)]
#[display("{name} {origin}")]
pub(crate) struct UnitVariant {
    pub name: VariantName,
    pub origin: Origin,
}

#[derive(derive_more::Display)]
#[display("{entity}({entity}) {origin}")]
pub(crate) struct PayloadVariant {
    pub entity: EntityName,
    pub origin: Origin,
}

#[derive(derive_more::Display)]
#[display("{name}: {type_} {kind}{origin}")]
pub(crate) struct Member {
    pub name: SelectableName,
    pub type_: IsoType,
    pub kind: MemberKind,
    pub origin: Origin,
}

#[derive(derive_more::Display)]
pub(crate) enum MemberKind {
    #[display("@id ")]
    Id,
    #[display("")]
    Value,
}

#[derive(derive_more::Display)]
#[display(
    "field {parent}.{name}{} to {target} @readonly @provided {origin}",
    parameter_list(parameters)
)]
pub(crate) struct FieldDeclaration {
    pub parent: EntityName,
    pub name: SelectableName,
    pub parameters: Vec<Parameter>,
    pub target: IsoType,
    pub origin: Origin,
}

#[derive(derive_more::Display)]
#[display("{name}: {type_}{}", description_directive(*description))]
pub(crate) struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
    pub description: Option<DescriptionValue>,
}

/// The type of a member or of a parameter, or the type after the `to` of a
/// field.
#[derive(derive_more::Display)]
pub(crate) enum IsoType {
    Entity(EntityName),
    #[display("Array<{_0}>")]
    Array(Box<IsoType>),
    #[display("Option<{_0}>")]
    Option(Box<IsoType>),
}

impl IsoType {
    /// `entity` is the entity for the innermost type of `annotation`.
    pub fn new(annotation: &TypeAnnotation, entity: EntityName) -> Self {
        match annotation {
            TypeAnnotation::Named(_) => Self::Option(Self::Entity(entity).boxed()),
            TypeAnnotation::List(list) => Self::Option(
                Self::Array(Self::new(list.0.item.reference(), entity).boxed()).boxed(),
            ),
            TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
                NullableTypeAnnotation::Named(_) => Self::Entity(entity),
                NullableTypeAnnotation::List(list) => {
                    Self::Array(Self::new(list.0.item.reference(), entity).boxed())
                }
            },
        }
    }
}

/// The directives that say where a declaration comes from and what it is.
pub(crate) struct Origin {
    pub path: RelativePathToSourceFile,
    pub range: Range,
    pub description: Option<DescriptionValue>,
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "@source({}, Option.Some(SourceRange {{ start: {}, end: {} }})){}",
            iso_string(self.path.lookup()),
            source_position(self.range.start),
            source_position(self.range.end),
            description_directive(self.description),
        )
    }
}

/// The directive with a space before it. Empty without a description.
fn description_directive(description: Option<DescriptionValue>) -> impl fmt::Display {
    fmt::from_fn(move |f| match description {
        Some(description) => write!(f, " @description({})", iso_string(description.lookup())),
        None => ().wrap_ok(),
    })
}

/// The numbers of `position` count from 0, and those of iso count from 1.
fn source_position(position: Position) -> impl fmt::Display {
    let line = position.line + 1;
    let column = position.character + 1;
    fmt::from_fn(move |f| write!(f, "SourcePosition {{ line: {line}, column: {column} }}"))
}

/// An iso string has the escapes of a JSON string.
fn iso_string(text: &str) -> impl fmt::Display {
    serde_json::Value::from(text)
}

/// The list with its parentheses. A field without parameters has no list.
fn parameter_list(parameters: &[Parameter]) -> impl fmt::Display {
    fmt::from_fn(|f| match parameters {
        [] => ().wrap_ok(),
        _ => write!(f, "({})", comma_separated(parameters)),
    })
}

fn comma_separated(items: &[impl fmt::Display]) -> impl fmt::Display {
    fmt::from_fn(|f| {
        items
            .iter()
            .enumerate()
            .try_for_each(|(index, item)| match index {
                0 => write!(f, "{item}"),
                _ => write!(f, ", {item}"),
            })
    })
}
