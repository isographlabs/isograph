# Enum declarations

Upstream leaves enum conversion to the host (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:607-619`). An iso enum is a named declaration. Each later occurrence of a variant reports an error at the variant name. A unit variant has no payload and a payload in parentheses uses the wrapper checks. Navigation includes the types in every parsed payload. The plugins erase enum statements and report a typed error when a declaration occurs in an expression. An enum overload uses the same void result as a struct.

## `crates/isograph_compiler/src/declaration.rs`

Before

```rust
// from crates/isograph_compiler/src/declaration.rs
use crate::schema::entity_literal;
use crate::{
    ClientId, CompilationProfile, IsoSyntax, IsographDb, UnknownEntityError, ValidationError,
    named_type_head,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::From, thiserror::Error)]
```

After

```rust
// from crates/isograph_compiler/src/declaration.rs
use crate::schema::entity_literal;
use crate::{
    ClientId, CompilationProfile, IsographDb, UnknownEntityError, ValidationError, named_type_head,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::From, thiserror::Error)]
```

Before

```rust
// from crates/isograph_compiler/src/declaration.rs
                visit(check_type(member.item.type_.reference()));
            });
        }
        EntityBody::Enum(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::Enum)
                .with_span(body.location)
                .wrap_err(),
        ),
    }
}
```

After

```rust
// from crates/isograph_compiler/src/declaration.rs
                visit(check_type(member.item.type_.reference()));
            });
        }
        EntityBody::Enum(variants) => {
            let mut names = BTreeSet::new();
            items_that_parsed(variants.0.reference()).for_each(|variant| {
                let name = variant.item.name;
                if let Err(DuplicateKey(duplicate)) =
                    insert_into_set_if_unique(&mut names, name.item.0)
                {
                    visit(
                        ValidationError::DuplicateVariant(duplicate)
                            .with_span(name.location)
                            .wrap_err(),
                    );
                }
                if let Some(payload) = variant.item.payload.as_ref() {
                    check_wrapper(
                        payload.item.reference(),
                        payload.location,
                        check_type.reference(),
                        &mut visit,
                    );
                }
            });
        }
    }
}
```

## `crates/isograph_compiler/src/validation.rs`

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    WrappedTypeCount,
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateRecordKey(ValueKeyName),
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    WrappedTypeCount,
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateRecordKey(ValueKeyName),
    #[error("This enum declares the variant `{0}` more than once.")]
    DuplicateVariant(iso_types::VariantName),
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
pub enum IsoSyntax {
    #[strum(to_string = "a struct, enum or generic type named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "an enum declaration")]
    Enum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
pub enum IsoSyntax {
    #[strum(to_string = "a struct, enum or generic type named in a field or an entrypoint")]
    StructOrEnumReference,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
```

## `crates/isograph_compiler/src/references.rs`

Before

```rust
// from crates/isograph_compiler/src/references.rs
        EntityBody::Record(record) => items_that_parsed(record.0.reference())
            .map(|member| entity_reference(member.item.type_.item.name))
            .boxed(),
        EntityBody::Enum(_) => std::iter::empty().boxed(),
    }
}
```

After

```rust
// from crates/isograph_compiler/src/references.rs
        EntityBody::Record(record) => items_that_parsed(record.0.reference())
            .map(|member| entity_reference(member.item.type_.item.name))
            .boxed(),
        EntityBody::Enum(variants) => items_that_parsed(variants.0.reference())
            .filter_map(|variant| variant.item.payload.as_ref())
            .flat_map(|payload| wrapped_type_references(payload.item.reference()))
            .boxed(),
    }
}
```

Before

```rust
// from crates/isograph_compiler/src/references.rs
            ]
        );
    }
}
```

After

```rust
// from crates/isograph_compiler/src/references.rs
            ]
        );
    }

    #[test]
    fn an_enum_references_the_parsed_payload_types_in_source_order() {
        let source = "iso(`enum Position { At(Cursor), First, Bad(5), After(Number) }`)";
        assert_eq!(
            references_beside(&[], source),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }
}
```

## `crates/isograph_lsp/src/file_diagnostics.rs`

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    }

    #[test]
    fn an_enum_declaration_is_unsupported_at_its_variants() {
        assert_eq!(
            errors_in("iso(`enum Size { Compact, Full }`)", &[]),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::Enum),
                "{ Compact, Full }".to_owned()
            )
                .wrap_vec()
        );
    }
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    }

    #[test]
    fn each_later_variant_is_a_duplicate_even_when_the_first_has_trailing_text() {
        let contents = "iso(`enum Size { Compact Full, Compact, Compact }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let duplicate = ValidationError::DuplicateVariant("Compact".intern().to());
        assert_eq!(
            error_starts(db.reference(), "src/a.ts"),
            contents
                .match_indices("Compact")
                .skip(1)
                .map(|(start, _)| (duplicate.clone(), start))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            duplicate.to_string(),
            "This enum declares the variant `Compact` more than once."
        );
    }
```

## `crates/isograph_lsp/src/definition.rs`

Before

```rust
// from crates/isograph_lsp/src/definition.rs
            assert_eq!(definition(db.reference(), "src/a.ts", at), locations);
        }
    }
}
```

After

```rust
// from crates/isograph_lsp/src/definition.rs
            assert_eq!(definition(db.reference(), "src/a.ts", at), locations);
        }
    }

    #[test]
    fn a_declared_enum_hovers_with_its_keyword() {
        let contents = "iso(`enum Size { Compact, Full }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert_eq!(
            hover_text(db.reference(), "src/a.ts", position_of(contents, "Size")),
            "enum **Size**".to_owned().wrap_some()
        );
    }
}
```

## `crates/isograph_compiler/src/iso_type_tests/declarations.rs`

Before

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
use super::{db_with_fixture, fixture_errors, fixture_path};
use crate::test_profile::CLIENT;
use crate::{FileSpan, WithFileSpan, iso_literal_validation_errors_in_file};
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};
use span::Span;
```

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
use super::{db_with_fixture, fixture_errors, fixture_path};
use crate::test_profile::CLIENT;
use crate::{
    FileSpan, WithFileSpan, iso_literal_parse_errors_in_file, iso_literal_validation_errors_in_file,
};
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};
use span::Span;
```

Before

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
        NameProblem::InvalidDeclaration(name("User")).wrap_err()
    );
}
```

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
        NameProblem::InvalidDeclaration(name("User")).wrap_err()
    );
}

#[test]
fn a_recursive_variant_may_name_its_own_enum() {
    let db = db_with_fixture("iso(`enum Expr { Lit(Number), Neg(Expr) }`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_validity(db.reference(), CLIENT, name("Expr")).is_ok());
}

#[test]
fn a_variant_payload_needs_exactly_one_type() {
    let db = db_with_fixture("iso(`enum Shape { Pair(Number, String), Empty() }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("String".to_owned(), ValidationError::WrappedTypeCount),
            ("()".to_owned(), ValidationError::WrappedTypeCount)
        ]
    );
}

#[test]
fn a_failed_payload_leaves_other_variants_available_for_validation() {
    let db = db_with_fixture("iso(`enum Shape { Pair(5), Other(Missing) }`)");
    assert_eq!(
        iso_literal_parse_errors_in_file(db.reference(), CLIENT, fixture_path())
            .as_ref()
            .expect("the fixture supplies a source file")
            .len(),
        1
    );
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_malformed_variant_or_payload_invalidates_the_enum() {
    let validity = [
        "iso(`enum Size { 5 }`)",
        "iso(`enum Size { Compact Full }`)",
        "iso(`enum Size { Pair(5) }`)",
    ]
    .map(|source| {
        let db = db_with_fixture(source);
        entity_validity(db.reference(), CLIENT, name("Size")).dereference()
    });
    assert_eq!(
        validity,
        [NameProblem::InvalidDeclaration(name("Size")).wrap_err(); 3]
    );
}

#[test]
fn an_enum_depends_on_the_declarations_of_its_payload_types() {
    let db = db_with_fixture("iso(`struct Age(Missing)`) iso(`enum Filter { Older(Age) }`)");
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("Filter")),
        NameProblem::InvalidDeclaration(name("Filter"))
            .wrap_err()
            .reference()
    );
}

#[test]
fn a_bare_option_in_a_variant_needs_a_type_argument() {
    let db = db_with_fixture("iso(`enum Shape { Some(Option) }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        (
            "Option".to_owned(),
            ValidationError::TypeArgumentCount(TypeArgumentCountError {
                entity: name("Option"),
                declared: 1,
                passed: 0,
            })
        )
            .wrap_vec()
    );
}
```

## `crates/swc_isograph_plugin/src/lib.rs`

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        .expect("OPERATION_REGEX is a valid regex")
});

static ENTITY_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(entity|struct)\s+\S").expect("ENTITY_REGEX is a valid regex"));

/// The subset of `isograph.config.json` the transform reads.
#[derive(Deserialize, Debug)]
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        .expect("OPERATION_REGEX is a valid regex")
});

static ENTITY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(entity|struct|enum)\s+\S").expect("ENTITY_REGEX is a valid regex")
});

/// The subset of `isograph.config.json` the transform reads.
#[derive(Deserialize, Debug)]
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'.")]
    InvalidIsoKeyword,
    #[error(
        "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
    )]
    DeclarationNotStatement,

    #[error(
        "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'.")]
    InvalidIsoKeyword,
    #[error(
        "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
    )]
    StructNotStatement,
    #[error(
        "Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name {{ A, B }}`);"
    )]
    EnumNotStatement,

    #[error(
        "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
enum IsoLiteral {
    /// `entity Owner`: its call, `iso(...)<BackingType>()`, is replaced with `undefined`.
    Entity,
    Declaration,
    /// `field Type.name`: its call is replaced with the call's argument.
    Field,
    /// `entrypoint Type.name`: replaced with a reference to its artifact. A call of it stays.
    Entrypoint(EntrypointLiteral),
}

impl IsoLiteral {
    fn parse(text: &str) -> Option<IsoLiteral> {
        if let Some(captures) = ENTITY_REGEX.captures(text) {
            return if &captures[1] == "entity" {
                IsoLiteral::Entity
            } else {
                IsoLiteral::Declaration
            }
            .wrap_some();
        }
        let capture_group = OPERATION_REGEX.captures(text)?;
        match capture_group.name("entrypoint") {
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
enum IsoLiteral {
    /// `entity Owner`: its call, `iso(...)<BackingType>()`, is replaced with `undefined`.
    Entity,
    Declaration(Declaration),
    /// `field Type.name`: its call is replaced with the call's argument.
    Field,
    /// `entrypoint Type.name`: replaced with a reference to its artifact. A call of it stays.
    Entrypoint(EntrypointLiteral),
}

#[derive(Debug, Clone)]
enum Declaration {
    Struct,
    Enum,
}

impl IsoLiteral {
    fn parse(text: &str) -> Option<IsoLiteral> {
        if let Some(captures) = ENTITY_REGEX.captures(text) {
            return match &captures[1] {
                "entity" => IsoLiteral::Entity.wrap_some(),
                "struct" => IsoLiteral::Declaration(Declaration::Struct).wrap_some(),
                "enum" => IsoLiteral::Declaration(Declaration::Enum).wrap_some(),
                _ => None,
            };
        }
        let capture_group = OPERATION_REGEX.captures(text)?;
        match capture_group.name("entrypoint") {
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        };

        match parse_iso_template_literal(first)? {
            IsoLiteral::Declaration => IsographTransformError::DeclarationNotStatement.wrap_err(),
            IsoLiteral::Entity => match outer_call.map(|call| call.args.as_slice()) {
                // iso(...)()
                Some([]) => (*Expr::undefined(DUMMY_SP)).wrap_ok(),
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        };

        match parse_iso_template_literal(first)? {
            IsoLiteral::Declaration(declaration) => match declaration {
                Declaration::Struct => IsographTransformError::StructNotStatement.wrap_err(),
                Declaration::Enum => IsographTransformError::EnumNotStatement.wrap_err(),
            },
            IsoLiteral::Entity => match outer_call.map(|call| call.args.as_slice()) {
                // iso(...)()
                Some([]) => (*Expr::undefined(DUMMY_SP)).wrap_ok(),
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    }
}

fn declaration_statement(statement: &Stmt) -> Option<&ExprStmt> {
    let Stmt::Expr(statement) = statement else {
        return None;
    };
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    }
}

fn declaration_statement(statement: &Stmt) -> Option<Declaration> {
    let Stmt::Expr(statement) = statement else {
        return None;
    };
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    else {
        return None;
    };
    matches!(parse_iso_template_literal(arg), Ok(IsoLiteral::Declaration))
        .to_option()
        .map(|()| statement)
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    else {
        return None;
    };
    match parse_iso_template_literal(arg) {
        Ok(IsoLiteral::Declaration(declaration)) => declaration.wrap_some(),
        Ok(IsoLiteral::Entity | IsoLiteral::Field | IsoLiteral::Entrypoint(_)) | Err(_) => None,
    }
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
```

## `crates/swc_isograph_plugin/tests/transform.rs`

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`pointer Query.p to Pet { id }`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`pointer Query.p to Pet { id }`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    );
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    );
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`unknown fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`unknown fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
        ]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
        ]
    );
}

#[test]
fn an_enum_statement_is_removed() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "iso(`  enum Size { Compact, Full }`);\nconst a = 1;",
        "const a = 1;",
    );
}

#[test]
fn an_enum_statement_that_is_the_body_of_another_statement_becomes_an_empty_block() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "if (x) iso(`enum Void {}`);",
        "if (x) {}",
    );
}

#[test]
fn an_enum_literal_that_is_not_a_statement_is_an_error() {
    assert_eq!(
        transform_errors("const a = iso(`enum Void {}`);"),
        [
            "Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);"
        ]
    );
}
```

## `libs/isograph-swc-plugin/__test__/wasm.test.ts`

Before

```ts
// from libs/isograph-swc-plugin/__test__/wasm.test.ts
        config: {},
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'.",
    );
  });
});
```

After

```ts
// from libs/isograph-swc-plugin/__test__/wasm.test.ts
        config: {},
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'entrypoint' or 'field'.",
    );
  });
});
```

## `crates/typescript_artifacts/tests/generate_artifacts.rs`

Before

```rust
// from crates/typescript_artifacts/tests/generate_artifacts.rs
        "{iso}"
    );
}
```

After

```rust
// from crates/typescript_artifacts/tests/generate_artifacts.rs
        "{iso}"
    );
}

#[test]
fn an_enum_literal_has_an_overload_keyed_by_its_header_that_returns_void() {
    let artifacts = generated(&[(HOME_PAGE, "iso(`enum Size { Compact, Full }`);")]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("MatchesWhitespaceAndString<'enumSize',T>,):void;"),
        "{iso}"
    );
}
```

## `libs/isograph-babel-plugin/compileTag.js`

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
      const statement = path.parentPath;
      if (!statement.isExpressionStatement()) {
        throw new Error(
          'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);',
        );
      } else if (statement.inList) {
        statement.remove();
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
      const statement = path.parentPath;
      if (!statement.isExpressionStatement()) {
        throw new Error(
          literal.keyword === 'struct'
            ? 'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);'
            : 'Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);',
        );
      } else if (statement.inList) {
        statement.remove();
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
  }
}

const entityRegex = /^\s*(entity|struct)\s+\S/;

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '^\\s*(entrypoint|field)\\s+([^\\.\\s]+)\\.([^\\s\\(]+)',
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
  }
}

const entityRegex = /^\s*(entity|struct|enum)\s+\S/;

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '^\\s*(entrypoint|field)\\s+([^\\.\\s]+)\\.([^\\s\\(]+)',
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'declaration' } | { kind: 'selectable', keyword: 'entrypoint' | 'field', parentObjectEntityName: string, selectableName: string }}
 **/
function parseIsoLiteral(path) {
  const firstArg = path.node.arguments[0];
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'declaration', keyword: 'struct' | 'enum' } | { kind: 'selectable', keyword: 'entrypoint' | 'field', parentObjectEntityName: string, selectableName: string }}
 **/
function parseIsoLiteral(path) {
  const firstArg = path.node.arguments[0];
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
  const content = firstQuasi.value.raw;
  const declaration = entityRegex.exec(content);
  if (declaration) {
    return declaration[1] === 'entity'
      ? { kind: 'entity' }
      : { kind: 'declaration' };
  }
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
  const content = firstQuasi.value.raw;
  const declaration = entityRegex.exec(content);
  if (declaration) {
    const keyword = declaration[1];
    if (keyword === 'struct' || keyword === 'enum') {
      return { kind: 'declaration', keyword };
    }
    return { kind: 'entity' };
  }
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);
```

## `libs/isograph-babel-plugin/BabelPluginIsograph.test.js`

Before

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js
    );
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Query.HomeRoute`);';
```

After

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js
    );
  });

  test('should remove an enum statement', () => {
    const code = 'iso(`  enum Size { Compact, Full }`); const a = 1;';

    expect(transformIn(code, project)).toBe('const a = 1;');
  });

  test('should replace an enum statement that is the body of another statement with an empty block', () => {
    expect(transformIn('if (x) iso(`enum Void {}`);', project)).toBe(
      'if (x) {}',
    );
  });

  test('should reject an enum literal that is not a statement', () => {
    expect(() =>
      transformIn('const a = iso(`enum Void {}`);', project),
    ).toThrow(
      'Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);',
    );
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Query.HomeRoute`);';
```
