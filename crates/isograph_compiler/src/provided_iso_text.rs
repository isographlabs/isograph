use common_lang_types::{
    DescriptionValue, PluginName, ProvidedDeclarations, ProvidedEntity, ProvidedEntityBody,
    ProvidedField, ProvidedMember, ProvidedVariant, TypeParameterName,
};
use indexmap::IndexSet;
use intern::Lookup;
use iso_types::IsoType;
use isograph_parser::{LineEnding, format_standalone_declaration, parse_iso_literal};
use prelude::Postfix;

/// The formatted text of the iso file of `plugin`. The declarations are ordered
/// by name, and an entity is before its fields. Members and variants keep their
/// order, after the member with `@id`.
pub(crate) fn provided_iso_text(plugin: PluginName, provided: &ProvidedDeclarations) -> String {
    let entities = provided.entities.iter().map(|entity| {
        let name = (entity.name.to_string(), None);
        (name, entity_text(entity))
    });
    let fields = provided.fields.iter().map(|field| {
        let name = (field.parent.to_string(), field.name.wrap_some());
        (name, field_text(field))
    });
    let mut declarations = entities.chain(fields).collect::<Vec<_>>();
    declarations.sort_by(|(left, _), (right, _)| left.cmp(right));
    let header = format!(
        "\
// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares what the plugin `{plugin}` provides.
"
    );
    declarations
        .into_iter()
        .fold(header, |text, (_, declaration)| {
            text + "\n" + formatted(declaration.as_str()).as_str() + "\n"
        })
}

fn formatted(declaration: &str) -> String {
    let parsed = parse_iso_literal(declaration);
    format_standalone_declaration(declaration, parsed.tokens.as_slice(), LineEnding::Lf)
}

fn entity_text(entity: &ProvidedEntity) -> String {
    let (keyword, items) = match entity.body.reference() {
        ProvidedEntityBody::Struct(struct_) => {
            let id = struct_.id.iter().map(|member| member_item(member, " @id"));
            let others = struct_.other_members.iter();
            let items = id.chain(others.map(|member| member_item(member, "")));
            ("struct", items.collect::<Vec<_>>())
        }
        ProvidedEntityBody::Enum(variants) => (
            "enum",
            variants.iter().map(variant_item).collect::<Vec<_>>(),
        ),
    };
    format!(
        "{keyword} {} @readonly{} {{ {} }}",
        entity.name,
        description_directive(entity.description),
        items.join(", ")
    )
}

fn member_item(member: &ProvidedMember, id_directive: &str) -> String {
    let description = description_directive(member.description);
    format!(
        "{}: {}{id_directive}{description}",
        member.name, member.type_
    )
}

fn variant_item(variant: &ProvidedVariant) -> String {
    let payload = variant
        .payload
        .as_ref()
        .map_or_default(|payload| format!("({payload})"));
    let description = description_directive(variant.description);
    format!("{}{payload}{description}", variant.name)
}

fn field_text(field: &ProvidedField) -> String {
    let mut type_parameters = IndexSet::new();
    add_type_parameters(field.parent.reference(), &mut type_parameters);
    let of_parent = type_parameters.len();
    field
        .parameters
        .iter()
        .map(|parameter| parameter.type_.reference())
        .chain(field.target.as_ref())
        .for_each(|type_| add_type_parameters(type_, &mut type_parameters));
    let type_parameters = type_parameters
        .iter()
        .map(TypeParameterName::to_string)
        .collect::<Vec<_>>();
    let (of_parent, of_field) = type_parameters.split_at(of_parent);
    let parameters = field
        .parameters
        .iter()
        .map(|parameter| {
            let description = description_directive(parameter.description);
            format!("{}: {}{description}", parameter.name, parameter.type_)
        })
        .collect::<Vec<_>>();
    let target = field
        .target
        .as_ref()
        .map_or_default(|target| format!(" to {target}"));
    format!(
        "field{} {}.{}{}{}{target} @readonly @provided{}",
        list("<", of_parent, ">"),
        field.parent,
        field.name,
        list("<", of_field, ">"),
        list("(", parameters.as_slice(), ")"),
        description_directive(field.description)
    )
}

/// Adds the type parameters of `type_` in the order in which it names them.
fn add_type_parameters(type_: &IsoType, type_parameters: &mut IndexSet<TypeParameterName>) {
    match type_ {
        IsoType::Parameter(name) => {
            type_parameters.insert(name.dereference());
        }
        IsoType::Entity(entity) => entity
            .arguments()
            .iter()
            .for_each(|argument| add_type_parameters(argument, type_parameters)),
    }
}

/// Empty without items, because iso has no empty list of parameters.
fn list(open: &str, items: &[String], close: &str) -> String {
    if items.is_empty() {
        String::new()
    } else {
        format!("{open}{}{close}", items.join(", "))
    }
}

/// The directive with a space before it. Empty without a description.
fn description_directive(description: Option<DescriptionValue>) -> String {
    description.map_or_default(|description| {
        // An iso string has the escapes of a JSON string.
        let text = serde_json::Value::from(description.lookup());
        format!(" @description({text})")
    })
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        DescriptionValue, LibraryFunction, PluginName, ProvidedDeclarations, ProvidedEntity,
        ProvidedEntityBody, ProvidedField, ProvidedMember, ProvidedParameter, ProvidedStruct,
        ProvidedVariant,
    };
    use indexmap::IndexSet;
    use indexmap::set::Slice;
    use intern::string_key::Intern;
    use iso_types::{EntityType, IsoType, string_type};
    use prelude::Postfix;

    use super::provided_iso_text;

    fn member(name: &str) -> ProvidedMember {
        ProvidedMember {
            name: name.intern().to(),
            type_: string_type(),
            description: None,
        }
    }

    #[test]
    fn the_text_has_each_declaration_in_the_order_of_the_names() {
        let user = IsoType::Entity(EntityType::declared("User".intern().to(), Slice::new()));
        let parameter = |name: &str| IsoType::Parameter(name.intern().to());
        let pair_parameters = IndexSet::from(["A".intern().to(), "B".intern().to()]);
        let field = |parent, name: &str| ProvidedField {
            parent,
            name: name.intern().to(),
            parameters: Vec::new(),
            target: None,
            function: LibraryFunction("read"),
            description: None,
        };
        let provided = ProvidedDeclarations {
            fields: vec![
                ProvidedField {
                    parameters: vec![
                        ProvidedParameter {
                            name: "other".intern().to(),
                            type_: parameter("U"),
                            description: "Not \"this\""
                                .intern()
                                .to::<DescriptionValue>()
                                .wrap_some(),
                        },
                        ProvidedParameter {
                            name: "again".intern().to(),
                            type_: parameter("T"),
                            description: None,
                        },
                    ],
                    target: parameter("V").wrap_some(),
                    ..field(parameter("T"), "json")
                },
                ProvidedField {
                    target: string_type().wrap_some(),
                    description: "The name".intern().to::<DescriptionValue>().wrap_some(),
                    ..field(user.clone(), "name")
                },
                field(
                    IsoType::Entity(EntityType::declared(
                        "Pair".intern().to(),
                        pair_parameters.as_slice(),
                    )),
                    "swap",
                ),
            ],
            entities: vec![
                ProvidedEntity {
                    name: "User".intern().to(),
                    body: ProvidedEntityBody::Struct(ProvidedStruct {
                        id: member("id").wrap_some(),
                        other_members: vec![member("name"), member("email")],
                    }),
                    description: "A user".intern().to::<DescriptionValue>().wrap_some(),
                },
                ProvidedEntity {
                    name: "Actor".intern().to(),
                    body: ProvidedEntityBody::Enum(vec![
                        ProvidedVariant {
                            name: "User".intern().to(),
                            payload: user.wrap_some(),
                            description: None,
                        },
                        ProvidedVariant {
                            name: "Nobody".intern().to(),
                            payload: None,
                            description: "No actor".intern().to::<DescriptionValue>().wrap_some(),
                        },
                    ]),
                    description: None,
                },
            ],
            errors: Vec::new(),
        };
        let expected = r#"// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares what the plugin `shapes` provides.

enum Actor @readonly {
  User(User)
  Nobody @description("No actor")
}

field<A, B> Pair<A, B>.swap @readonly @provided

field<T> T.json<U, V>(
  other: U @description("Not \"this\"")
  again: T
) to V @readonly @provided

struct User @readonly @description("A user") {
  id: String @id
  name: String
  email: String
}

field User.name to String @readonly @provided @description("The name")
"#;
        assert_eq!(
            provided_iso_text(PluginName("shapes"), provided.reference()),
            expected
        );
    }
}
