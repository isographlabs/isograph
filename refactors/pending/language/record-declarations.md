# Record declarations

Upstream keeps the first declaration of each name and reports every later one at its own location (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`). The record check follows that rule for keys within a record. A failed slot leaves the remaining references navigable. A duplicate key or an invalid member type invalidates the record. An empty record has no member errors. The host reserves the first key named `kind` for the TypeScript discriminant. The iso language allows that key.

## `crates/isograph_compiler/src/declaration.rs`

Before

```rust
// from crates/isograph_compiler/src/declaration.rs
    EntityBody, EntityDeclaration, TypeAnnotation, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::schema::entity_literal;
```

After

```rust
// from crates/isograph_compiler/src/declaration.rs
    EntityBody, EntityDeclaration, TypeAnnotation, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{WithSpan, WithSpanPostfix};

use crate::schema::entity_literal;
```

Before

```rust
// from crates/isograph_compiler/src/declaration.rs
        EntityBody::Wrapper(wrapped) => {
            check_wrapper(wrapped, body.location, check_type.reference(), &mut visit)
        }
        EntityBody::Record(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructRecord)
                .with_span(body.location)
                .wrap_err(),
        ),
        EntityBody::Enum(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::Enum)
                .with_span(body.location)
```

After

```rust
// from crates/isograph_compiler/src/declaration.rs
        EntityBody::Wrapper(wrapped) => {
            check_wrapper(wrapped, body.location, check_type.reference(), &mut visit)
        }
        EntityBody::Record(record) => {
            let mut keys = BTreeSet::new();
            items_that_parsed(record.0.reference()).for_each(|member| {
                let key = member.item.key;
                if let Err(DuplicateKey(name)) = insert_into_set_if_unique(&mut keys, key.item.0) {
                    visit(
                        ValidationError::DuplicateRecordKey(name)
                            .with_span(key.location)
                            .wrap_err(),
                    );
                }
                visit(check_type(member.item.type_.reference()));
            });
        }
        EntityBody::Enum(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::Enum)
                .with_span(body.location)
```

## `crates/isograph_compiler/src/validation.rs`

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    TypeArgumentCount(iso_types::TypeArgumentCountError),
    #[error("A payload in parentheses holds exactly one type, as in `(String)`.")]
    WrappedTypeCount,
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    TypeArgumentCount(iso_types::TypeArgumentCountError),
    #[error("A payload in parentheses holds exactly one type, as in `(String)`.")]
    WrappedTypeCount,
    #[error("This record declares the key `{0}` more than once.")]
    DuplicateRecordKey(ValueKeyName),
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
    #[strum(to_string = "a record struct declaration")]
    StructRecord,
    #[strum(to_string = "an enum declaration")]
    Enum,
}
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
pub enum IsoSyntax {
    #[strum(to_string = "a struct, enum or generic type named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "an enum declaration")]
    Enum,
}
```

## `crates/isograph_compiler/src/references.rs`

Before

```rust
// from crates/isograph_compiler/src/references.rs
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => wrapped_type_references(wrapped).boxed(),
        EntityBody::Record(_) | EntityBody::Enum(_) => std::iter::empty().boxed(),
    }
}
```

After

```rust
// from crates/isograph_compiler/src/references.rs
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => wrapped_type_references(wrapped).boxed(),
        EntityBody::Record(record) => items_that_parsed(record.0.reference())
            .map(|member| entity_reference(member.item.type_.item.name))
            .boxed(),
        EntityBody::Enum(_) => std::iter::empty().boxed(),
    }
}
```

Before

```rust
// from crates/isograph_compiler/src/references.rs
            named(entity("Cursor"), "Cursor").wrap_vec()
        );
    }
}
```

After

```rust
// from crates/isograph_compiler/src/references.rs
            named(entity("Cursor"), "Cursor").wrap_vec()
        );
    }

    #[test]
    fn a_record_references_its_member_types_in_source_order() {
        assert_eq!(
            references_beside(&[], "iso(`struct Page { next: Cursor, count: Number }`)"),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }
}
```

## `crates/isograph_extract_typescript/src/lib.rs`

Before

```rust
// from crates/isograph_extract_typescript/src/lib.rs
    IsoLiteralStartIndex, IsographDb, LiteralSpan, WithFileSpan,
};
use isograph_parser::{
    EntityNameWrapper, IsoLiteralItem, IsoLiteralParse, ParsedIsoLiteral, SelectableDeclaration,
    SelectableNameWrapper, items_that_parsed,
};
use prelude::Postfix;
use regex::Regex;
```

After

```rust
// from crates/isograph_extract_typescript/src/lib.rs
    IsoLiteralStartIndex, IsographDb, LiteralSpan, WithFileSpan,
};
use isograph_parser::{
    EntityBody, EntityNameWrapper, IsoLiteralItem, IsoLiteralParse, ParsedIsoLiteral,
    SelectableDeclaration, SelectableNameWrapper, items_that_parsed,
};
use prelude::Postfix;
use regex::Regex;
```

Before

```rust
// from crates/isograph_extract_typescript/src/lib.rs
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum TypeScriptHostError {
    #[error("You must call the iso function with parentheses. \"iso`...`\" is not supported")]
    MissingParentheses,
    #[error(
```

After

```rust
// from crates/isograph_extract_typescript/src/lib.rs
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum TypeScriptHostError {
    #[error(
        "A record key is not named `kind`, because the TypeScript object of a record holds its `kind`."
    )]
    KindKey,
    #[error("You must call the iso function with parentheses. \"iso`...`\" is not supported")]
    MissingParentheses,
    #[error(
```

Before

```rust
// from crates/isograph_extract_typescript/src/lib.rs
                .wrap_some(),
                Some(_) => None,
            };
        let (missing_export, missing_associated_function) = match parsed.item.as_ref().map(item_of)
        {
            Ok(IsoLiteralItem::Selectable(selectable)) => (
                unless_exported(
                    TypeScriptHostError::MissingExport {
                        suggested_name: selectable.name.item,
                    },
                    selectable.name.location,
                ),
                match extraction.context.associated_js_function {
                    AssociatedJsFunction::Absent => {
                        WithFileSpan::new(TypeScriptHostError::MissingAssociatedFunction, span)
                            .wrap_some()
                    }
                    AssociatedJsFunction::Present => None,
                },
            ),
            Ok(IsoLiteralItem::Entity(entity)) if entity.body.is_none() => (
                unless_exported(
                    TypeScriptHostError::MissingEntityExport {
                        suggested_name: entity.name.item,
                    },
                    entity.name.location,
                ),
                None,
            ),
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_)) => (None, None),
            Err(_) => (None, None),
        };
        let field_declaration = match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => selectable.wrap_some(),
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_)) | Err(_) => None,
        };
        missing_parentheses
            .into_iter()
            .chain(missing_export)
            .chain(missing_associated_function)
            .chain(field_declaration.into_iter().flat_map(|declaration| {
                reserved_argument_name_errors(extraction.iso_literal_start_index, declaration)
            }))
            .collect()
    }
}

fn reserved_argument_name_errors(
```

After

```rust
// from crates/isograph_extract_typescript/src/lib.rs
                .wrap_some(),
                Some(_) => None,
            };
        let mut errors = Vec::new();
        errors.extend(missing_parentheses);
        match parsed.item.as_ref().map(item_of) {
            Ok(IsoLiteralItem::Selectable(selectable)) => {
                errors.extend(unless_exported(
                    TypeScriptHostError::MissingExport {
                        suggested_name: selectable.name.item,
                    },
                    selectable.name.location,
                ));
                if let AssociatedJsFunction::Absent = extraction.context.associated_js_function {
                    errors.push(WithFileSpan::new(
                        TypeScriptHostError::MissingAssociatedFunction,
                        span,
                    ));
                }
                errors.extend(reserved_argument_name_errors(
                    extraction.iso_literal_start_index,
                    selectable,
                ));
            }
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
            Ok(IsoLiteralItem::Entrypoint(_)) | Err(_) => {}
        }
        errors
    }
}

fn kind_key_error(
    start: IsoLiteralStartIndex,
    record: &isograph_parser::RecordDeclaration,
) -> Option<WithFileSpan<TypeScriptHostError>> {
    items_that_parsed(record.0.reference())
        .map(|member| member.item.key)
        .find(|key| key.item.0.lookup() == "kind")
        .map(|key| {
            WithFileSpan::new(
                TypeScriptHostError::KindKey,
                LiteralSpan(key.location).in_file(start),
            )
        })
}

fn reserved_argument_name_errors(
```

Before

```rust
// from crates/isograph_extract_typescript/src/lib.rs
        intern_file(&mut db, intern_path("src/other.ts"), "export const x = 1;");
        let third = parsed_iso_literal(&db, text).clone();
        assert_eq!(first, third);
    }

    #[test]
```

After

```rust
// from crates/isograph_extract_typescript/src/lib.rs
        intern_file(&mut db, intern_path("src/other.ts"), "export const x = 1;");
        let third = parsed_iso_literal(&db, text).clone();
        assert_eq!(first, third);
    }

    #[test]
    fn only_the_first_kind_key_conflicts_with_the_typescript_discriminant() {
        let (_, _, extraction, parsed) =
            one_literal("iso(`struct User { kind: String, kind: Number }`)");
        assert_eq!(
            TypeScriptHostLanguage::literal_errors(extraction.reference(), parsed.reference()),
            WithFileSpan::new(
                TypeScriptHostError::KindKey,
                name_span(extraction.reference(), "kind")
            )
            .wrap_vec()
        );
    }

    #[test]
```

## `crates/isograph_lsp/src/file_diagnostics.rs`

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    }

    #[test]
    fn a_record_struct_declaration_is_unsupported_at_its_payload() {
        assert_eq!(
            errors_in("iso(`struct Range { from: Number }`)", &[]),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructRecord),
                "{ from: Number }".to_owned()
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
    fn a_record_struct_declaration_resolves_its_keys() {
        assert_eq!(
            errors_in("iso(`struct Range { from: Number }`)", &[]),
            vec![]
        );
    }
```

## `crates/isograph_compiler/src/iso_type_tests/declarations.rs`

Before

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
use iso_types::TypeArgumentCountError;
use prelude::Postfix;

use super::{db_with_fixture, fixture_errors};
use crate::test_profile::CLIENT;
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};

fn name(text: &str) -> EntityName {
    text.intern().to()
```

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
use iso_types::TypeArgumentCountError;
use prelude::Postfix;

use super::{db_with_fixture, fixture_errors, fixture_path};
use crate::test_profile::CLIENT;
use crate::{FileSpan, WithFileSpan, iso_literal_validation_errors_in_file};
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};
use span::Span;

fn name(text: &str) -> EntityName {
    text.intern().to()
```

Before

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
        ]
    );
}
```

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
        ]
    );
}

#[test]
fn every_later_occurrence_of_a_record_key_is_a_duplicate() {
    let text = "iso(`struct User { kind: String extra, kind: Number, kind: Boolean }`)";
    let db = db_with_fixture(text);
    let duplicate = |member: &str| {
        let start = text.find(member).expect("the fixture includes this member");
        WithFileSpan::new(
            ValidationError::DuplicateRecordKey("kind".intern().to()),
            FileSpan(Span::from_usize(start, start + "kind".len())),
        )
    };
    assert_eq!(
        iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path()).as_deref(),
        [duplicate("kind: Number"), duplicate("kind: Boolean")]
            .as_slice()
            .wrap_some()
    );
}

#[test]
fn a_malformed_key_leaves_later_types_available_for_validation() {
    let db = db_with_fixture("iso(`struct User { name, age: Missing }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_failed_record_slot_invalidates_its_dependents() {
    let db =
        db_with_fixture("iso(`struct User { name, age: Number }`) iso(`struct Account(User)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("User".to_owned(), invalid("User")).wrap_vec()
    );
}

#[test]
fn a_record_depends_on_the_declarations_of_its_member_types() {
    let db = db_with_fixture("iso(`struct Age(Missing)`) iso(`struct User { age: Age }`)");
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("User")).dereference(),
        NameProblem::InvalidDeclaration(name("User")).wrap_err()
    );
}
```
