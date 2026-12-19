use iso_types::{
    BooleanLiteral, ConstructorPayload, Declarations, EntityName, Field, IsoType, Payload, Shape,
    TypeKind, Value,
};
use prelude::Postfix;

/// The TypeScript type of a value of `type_`. A struct or an enum is the
/// name of its alias with its type arguments, and an opaque entity is the
/// type of its export.
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> String {
    match type_.kind() {
        TypeKind::String => "string".to_string(),
        TypeKind::Number => "number".to_string(),
        TypeKind::Boolean => "boolean".to_string(),
        TypeKind::Array(item) => format!("ReadonlyArray<{}>", typescript_type(declarations, item)),
        TypeKind::Parameter(name) => name.0.clone(),
        TypeKind::Entity(entity) => {
            let arguments = entity
                .arguments()
                .iter()
                .map(|argument| typescript_type(declarations, argument))
                .collect::<Vec<_>>();
            match declarations
                .entity(entity.name())
                .map(|declared| declared.shape())
            {
                Some(Shape::Opaque) => export_type(entity.name(), arguments.as_slice()),
                Some(Shape::Payload(_) | Shape::Enum(_)) | None => {
                    format!("{}{}", entity.name(), angle_brackets(arguments.as_slice()))
                }
            }
        }
    }
}

/// The TypeScript alias of `entity`, `type Cursor = ...`. `None` when
/// `declarations` holds no entity named `entity`.
pub fn typescript_declaration(declarations: &Declarations, entity: &EntityName) -> Option<String> {
    let declared = declarations.entity(entity)?;
    let type_parameters = declared
        .type_parameters()
        .iter()
        .map(|parameter| parameter.0.clone())
        .collect::<Vec<_>>();
    let branded =
        |type_: String| format!("{type_} & {}", brand(entity, type_parameters.as_slice()));
    let kind = format!("readonly kind: '{entity}'");
    let body = match declared.shape() {
        Shape::Opaque => export_type(entity, type_parameters.as_slice()),
        Shape::Payload(Payload::Wrapper(payload)) if is_primitive(payload) => {
            branded(typescript_type(declarations, payload))
        }
        Shape::Payload(Payload::Wrapper(payload)) => branded(object(
            &[
                kind,
                format!("readonly value: {}", typescript_type(declarations, payload)),
            ],
            "; ",
        )),
        Shape::Payload(Payload::Record(keys)) => {
            let members = [kind]
                .into_iter()
                .chain(keys.iter().map(|(key, type_)| {
                    format!("readonly {key}: {}", typescript_type(declarations, type_))
                }))
                .collect::<Vec<_>>();
            branded(object(members.as_slice(), "; "))
        }
        Shape::Enum(variants) => {
            let union = if variants.is_empty() {
                object(&[kind, "readonly value: never".to_string()], "; ")
            } else {
                variants
                    .iter()
                    .map(|(variant, payload)| {
                        let kind = format!("readonly kind: '{entity}.{variant}'");
                        let members = match payload {
                            Some(payload) => vec![
                                kind,
                                format!(
                                    "readonly value: {}",
                                    typescript_type(declarations, payload)
                                ),
                            ],
                            None => kind.wrap_vec(),
                        };
                        object(members.as_slice(), "; ")
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            };
            match (type_parameters.is_empty(), variants.len()) {
                (true, _) => union,
                (false, 0 | 1) => branded(union),
                (false, _) => branded(format!("({union})")),
            }
        }
    };
    format!(
        "type {entity}{} = {body}",
        angle_brackets(type_parameters.as_slice())
    )
    .wrap_some()
}

/// The JavaScript expression of `value`, a value of `type_` that
/// `Declarations::check_value` accepts. A struct value and a value of a
/// generic enum are built with `make`: `make<Cursor>('abc')`,
/// `make<Option<number>>({ kind: 'Option.None' })`.
pub fn typescript_value(declarations: &Declarations, value: &Value, type_: &IsoType) -> String {
    let (declared, shape) = match type_.kind() {
        TypeKind::Entity(entity) => (
            declarations.entity(entity.name()),
            declarations.applied_shape(entity),
        ),
        _ => (None, None),
    };
    let made = |expression: String| match declared {
        Some(declared)
            if matches!(declared.shape(), Shape::Payload(_))
                || !declared.type_parameters().is_empty() =>
        {
            format!(
                "make<{}>({expression})",
                typescript_type(declarations, type_)
            )
        }
        _ => expression,
    };
    match value {
        Value::Variable(name) => name.0.clone(),
        Value::String(literal) => format!("'{}'", single_quoted(literal.0.as_str())),
        Value::Integer(literal) => literal.0.clone(),
        Value::Float(literal) => literal.0.clone(),
        Value::Boolean(BooleanLiteral::True) => "true".to_string(),
        Value::Boolean(BooleanLiteral::False) => "false".to_string(),
        Value::List(list) => {
            let item_type = match type_.kind() {
                TypeKind::Array(item_type) => item_type.reference(),
                _ => type_,
            };
            let items = list
                .items
                .iter()
                .map(|item| typescript_value(declarations, item, item_type))
                .collect::<Vec<_>>();
            format!("[{}]", items.join(", "))
        }
        Value::Entity(entity) => {
            let kind = format!("kind: '{}'", entity.entity.name);
            let expression = match (entity.payload.reference(), shape.reference(), declared) {
                (
                    ConstructorPayload::Wrapped(payload),
                    Some(Shape::Payload(Payload::Wrapper(payload_type))),
                    Some(declared),
                ) if matches!(declared.shape(), Shape::Payload(Payload::Wrapper(written)) if is_primitive(written)) => {
                    typescript_value(declarations, payload, payload_type)
                }
                (ConstructorPayload::Wrapped(payload), shape, _) => {
                    let payload_type = match shape {
                        Some(Shape::Payload(Payload::Wrapper(payload_type))) => payload_type,
                        _ => type_,
                    };
                    object(
                        &[
                            kind,
                            format!(
                                "value: {}",
                                typescript_value(declarations, payload, payload_type)
                            ),
                        ],
                        ", ",
                    )
                }
                (ConstructorPayload::Record(entries), shape, _) => {
                    let members = [kind]
                        .into_iter()
                        .chain(entries.iter().map(|entry| {
                            let key_type = match shape {
                                Some(Shape::Payload(Payload::Record(keys))) => {
                                    keys.get(entry.key.reference()).unwrap_or(type_)
                                }
                                _ => type_,
                            };
                            format!(
                                "{}: {}",
                                entry.key,
                                typescript_value(declarations, entry.value.reference(), key_type)
                            )
                        }))
                        .collect::<Vec<_>>();
                    object(members.as_slice(), ", ")
                }
            };
            made(expression)
        }
        Value::Variant(variant) => {
            let kind = format!(
                "kind: '{}.{}'",
                variant.variant.entity.name, variant.variant.variant
            );
            let members = match variant.payload.reference() {
                Some(payload) => {
                    let payload_type = match shape.reference() {
                        Some(Shape::Enum(variants)) => variants
                            .get(variant.variant.variant.reference())
                            .and_then(Option::as_ref)
                            .unwrap_or(type_),
                        _ => type_,
                    };
                    vec![
                        kind,
                        format!(
                            "value: {}",
                            typescript_value(declarations, payload, payload_type)
                        ),
                    ]
                }
                None => kind.wrap_vec(),
            };
            made(object(members.as_slice(), ", "))
        }
    }
}

/// The TypeScript tuple of `field`'s parameters, `readonly [number: number]`.
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> String {
    let parameters = field
        .parameters()
        .iter()
        .map(|parameter| {
            format!(
                "{}: {}",
                parameter.name,
                typescript_type(declarations, parameter.type_.reference())
            )
        })
        .collect::<Vec<_>>();
    format!("readonly [{}]", parameters.join(", "))
}

/// `typeof Clock__entity`, or `ReturnType<typeof Handle__entity<T>>` with
/// type arguments.
fn export_type(entity: &EntityName, arguments: &[String]) -> String {
    if arguments.is_empty() {
        format!("typeof {entity}__entity")
    } else {
        format!(
            "ReturnType<typeof {entity}__entity{}>",
            angle_brackets(arguments)
        )
    }
}

/// The type-only object that makes a struct or a generic enum nominal, its
/// name then its type arguments: `{ readonly [nominal]: ['Option', T] }`.
fn brand(entity: &EntityName, type_arguments: &[String]) -> String {
    let members = [format!("'{entity}'")]
        .into_iter()
        .chain(type_arguments.iter().cloned())
        .collect::<Vec<_>>();
    format!("{{ readonly [nominal]: [{}] }}", members.join(", "))
}

/// Whether a wrapper of the declared payload type `payload` converts to a
/// branded primitive: whether `payload` is written `String`, `Number` or
/// `Boolean`.
fn is_primitive(payload: &IsoType) -> bool {
    matches!(
        payload.kind(),
        TypeKind::String | TypeKind::Number | TypeKind::Boolean
    )
}

/// `{ a; b }` with `separator` between the members, or `{}` without members.
fn object(members: &[String], separator: &str) -> String {
    if members.is_empty() {
        "{}".to_string()
    } else {
        format!("{{ {} }}", members.join(separator))
    }
}

/// `<A, B>`, or nothing without arguments.
fn angle_brackets(arguments: &[String]) -> String {
    if arguments.is_empty() {
        String::new()
    } else {
        format!("<{}>", arguments.join(", "))
    }
}

/// The characters of a double-quoted iso string, with each quote that
/// would end a single-quoted JavaScript string escaped.
fn single_quoted(characters: &str) -> String {
    let mut escaped = String::with_capacity(characters.len());
    let mut characters = characters.chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => {
                escaped.push('\\');
                escaped.extend(characters.next());
            }
            '\'' => escaped.push_str("\\'"),
            character => escaped.push(character),
        }
    }
    escaped
}
