# SWC entrypoint identifiers

Upstream constructs the local import name from the entity and field with a double underscore between them, then gives every import the unresolved mark at `isograph/crates/swc_isograph_plugin/src/lib.rs:324–338`. Two different entrypoints `A.B__C` and `A__B.C` produce the same local name. In i2 and main the artifact path already distinguishes these entrypoints, and the plugin deduplicates imports by path.

SWC provides `Ident::new_private` at `swc_ecma_ast-30.0.2/src/ident.rs:589` for i2 and `swc_ecma_ast-2.0.0/src/ident.rs:535` for main. Each call gives the identifier a fresh syntax context. SWC hygiene then resolves conflicts between those bindings and the user's bindings. The preferred name remains `_A__B__C`. Each path gets one such identifier, shared by the import declaration and all references. Script output still uses the unresolved context for the global `require`.

Before, the module stores the name and reconstructs the identifier twice.

```rust
// from crates/swc_isograph_plugin/src/lib.rs
struct IsographImport {
    path: Atom,
    item: Atom,
    unresolved_ctxt: SyntaxContext,
}

fn build_ident_expr_for_hoisted_import(ident_name: &str, unresolved_ctxt: SyntaxContext) -> Expr {
    Expr::Ident(Ident {
        span: DUMMY_SP,
        sym: ident_name.to(),
        optional: false,
        ctxt: unresolved_ctxt,
    })
}
```

After, `IsographImport::as_module_item(&self) -> ModuleItem` clones `self.item` into the default specifier's `local`. The import arm of `handle_valid_isograph_entrypoint_literal` produces the expression directly and replaces `build_ident_expr_for_hoisted_import`.

```rust
// from crates/swc_isograph_plugin/src/lib.rs
struct IsographImport {
    path: Atom,
    item: Ident,
}

let path: Atom = file_to_artifact.display().to_string().to();
let item = if let Some(import) = imports.iter().find(|import| import.path == path) {
    import.item.clone()
} else {
    let ident_name = format!(
        "_{}__{}",
        iso_template_literal.field_type, iso_template_literal.field_name
    );
    let item = Ident::new_private(ident_name.to(), DUMMY_SP);
    imports.push(IsographImport {
        path,
        item: item.clone(),
    });
    item
};
Expr::Ident(item)
```

## Generic paths in i2

[The entrypoint encoding](iso-types-integration.md#8-entrypoints-of-generic-fields) appends the type names from the parent and then the field in prefix order. Both plugins choose the path `Page/entrypoints/get$User$Number/entrypoint.ts` for `entrypoint Page<User>.get<Number>`. The Babel pattern uses JavaScript whitespace. Rust's Unicode whitespace class excludes U+FEFF, which the iso lexer and JavaScript accept. The SWC reader normalizes that character before matching, so U+FEFF after the opening angle cannot suppress the suffix. This change belongs only to i2.

Before, `parse_iso_template_literal` passes `first.raw.trim()` to `IsoLiteral::parse(text: &str) -> Option<IsoLiteral>`. After, that reader prepares the raw text before calling the same function.

```rust
// from crates/swc_isograph_plugin/src/lib.rs
let text = if first.raw.contains('\u{feff}') {
    Cow::Owned(first.raw.replace('\u{feff}', " "))
} else {
    Cow::Borrowed(first.raw.as_str())
};
return IsoLiteral::parse(text.trim())
    .ok_or(IsographTransformError::InvalidIsoKeyword);
```
