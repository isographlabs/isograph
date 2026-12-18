use iso_types::{Declarations, EntityName, Field, IsoType, Value};

/// The TypeScript type of a value of `type_`. A struct or an enum is the
/// name of its alias with its type arguments, and an opaque entity is the
/// type of its export.
#[expect(unused_variables, reason = "the body is unimplemented")]
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> String {
    unimplemented!()
}

/// The TypeScript alias of `entity`, `type Cursor = ...`. `None` when
/// `declarations` holds no entity named `entity`.
#[expect(unused_variables, reason = "the body is unimplemented")]
pub fn typescript_declaration(declarations: &Declarations, entity: &EntityName) -> Option<String> {
    unimplemented!()
}

/// The JavaScript expression of `value`, a value of `type_` that
/// `Declarations::check_value` accepts. A struct value and a value of a
/// generic enum are built with `make`: `make<Cursor>('abc')`,
/// `make<Option<number>>({ kind: 'Option.None' })`.
#[expect(unused_variables, reason = "the body is unimplemented")]
pub fn typescript_value(declarations: &Declarations, value: &Value, type_: &IsoType) -> String {
    unimplemented!()
}

/// The TypeScript tuple of `field`'s parameters, `readonly [number: number]`.
#[expect(unused_variables, reason = "the body is unimplemented")]
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> String {
    unimplemented!()
}
