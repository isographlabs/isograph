# TypeScript diagnostics for reserved type names

Upstream gives scalar entities target types in `isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50–136`. In i2, a declaration contributes an exported type alias with the name and parameters the author wrote. TypeScript rejects some names in either position. The TypeScript host reports each prohibited name at its token, following `crates/isograph_extract_typescript/src/lib.rs:181–201` for the tuple labels of field arguments. The iso parser and name lookup keep the declaration available to the editor.

For example, `struct class(String)` gets a diagnostic on `class`, `struct string(String)` gets one on `string`, and `entity Foo<any>` gets one on `any` even if the export is also missing. The compiler checks the same names on enums and records. A record member or variant introduces no type binding. The existing `entity_host_validity` walk excludes invalid aliases and their dependents from `types.ts`.

## Type names

Before, the module value binding check includes strict binding rules.

```rust
// from crates/typescript_artifacts/src/identifier.rs
let reserved = if name.is_reserved() {
    ReservedWordError::Reserved
} else if name.is_reserved_in_strict_mode(true) {
    ReservedWordError::ReservedInModule
} else if name.is_reserved_in_strict_bind() {
    ReservedWordError::StrictModeBinding
} else {
    return Identifier(name.intern()).wrap_ok();
};
```

After, the value binding check stays unchanged. The crate root also exports the function below. The iso lexer already requires an identifier in `crates/isograph_parser/src/token_kind.rs:51–53`. SWC checks ECMAScript reserved words. TypeScript 5.6.3 checks the additional words in `typescript/lib/typescript.js:87313–87329` (`checkTypeNameIsReserved`) for both aliases and parameters at lines 88095 and 83829. SWC includes `void` among the ECMAScript reserved words. The strict binding rule for `eval` and `arguments` applies to values.

```rust
// from crates/typescript_artifacts/src/identifier.rs
pub fn reserved_type_name(name: &str) -> Option<&str> {
    if name.is_reserved()
        || name.is_reserved_in_strict_mode(true)
        || matches!(
            name,
            "any" | "unknown" | "never" | "number" | "bigint" | "boolean" | "string"
                | "symbol" | "object" | "undefined"
        )
    {
        name.wrap_some()
    } else {
        None
    }
}
```

## Host errors

Before, the entity branch of `TypeScriptHostLanguage::literal_errors` checks the export or the body.

```rust
// from crates/isograph_extract_typescript/src/lib.rs
Ok(IsoLiteralItem::Entity(entity)) => match entity.body.as_ref() {
    None => errors.extend(unless_exported(
        TypeScriptHostError::MissingEntityExport {
            suggested_name: entity.name.item,
        },
        entity.name.location,
    )),
    Some(Ok(body)) => {
        if let EntityBody::Record(record) = body.item.reference() {
            errors.extend(kind_key_error(extraction.iso_literal_start_index, record));
        }
    }
    Some(Err(_)) => {}
},
```

After, that branch first extends the errors with `reserved_type_name_errors(extraction.iso_literal_start_index, entity)` and then runs the same match. `TypeScriptHostError` gains one variant. The lookup supplies the interned text for the diagnostic.

```rust
// from crates/isograph_extract_typescript/src/lib.rs
#[error("`{0}` cannot name a TypeScript type alias or type parameter.")]
ReservedTypeName(&'static str),
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs
fn reserved_type_name_errors(
    start: IsoLiteralStartIndex,
    declaration: &EntityDeclaration,
) -> impl Iterator<Item = WithFileSpan<TypeScriptHostError>> + '_ {
    let parameters = declaration
        .type_parameters
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .map(|parameter| parameter.map(|name| name.0.lookup()));
    std::iter::once(declaration.name.map(|name| name.0.lookup()))
        .chain(parameters)
        .filter_map(move |name| {
            let reserved = reserved_type_name(name.item)?;
            WithFileSpan::new(
                TypeScriptHostError::ReservedTypeName(reserved),
                LiteralSpan(name.location).in_file(start),
            )
            .wrap_some()
        })
}
```
