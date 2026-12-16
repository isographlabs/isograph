# The named members that a generated file writes are maps, and the `Vec`s that still need a decision

The requirements, in the owner's words:

- "nothing should be in source order but rather alphabetic", "in generated files everything should be as if sorted", "auto format should not change order in iso literal".
- "Yes, we should use BTreeSet pretty much everywhere, or BTreeMap."
- "byte is fine", about which order "sorted" means.
- "Yes, object literal properties and named imports are sorted.", in answer to open question 13 of the first version of this doc.
- "All the things to make stuff sorted, etc., can land."

This doc builds one change. The properties of an object literal, the members of an object type and the specifiers of a named import are each a `BTreeMap` keyed by the name, in the syntax tree that the TypeScript printer writes. The owner's answer names object-literal properties and named imports. Question 13 asked about object-type members in the same sentence, and this doc treats the members of an object type as decided by the same answer.

The doc also keeps the audit of the `Vec`s in five crates, because the open questions that remain refer to it.

The base is `i2` at `4810d1ab4`. Every `// from` path and every `path:line` below is at that commit, unless the text says "after".

## What has landed

- PR 1136 (`ad09d964c`) made `ReaderSelectionSet` a `BTreeMap<SelectionName, ReaderSelection>` keyed by alias, removed the `alias` field of `ReaderSelection`, added `DuplicateAliasError`, and changed the "SelectionSet" paragraph of `mental-model.md`. Questions 1 to 5 of the first version of this doc were about that change.
- PR 1137 (`6b033babe`) converted the seven class (b) `Vec`s that needed no decision: the results of `source_file_paths`, `editor_buffer_paths_of_client`, `entrypoint_keys`, `declared_field_keys` and `declared_entity_names` are `BTreeSet`s, `PlanSelectionSet` holds a `BTreeMap<SelectionName, ValueIndex>`, `ArtifactChanges.writes` is a `BTreeMap` and `ArtifactChanges.deletes` is a `BTreeSet`, and `References.references` is a `BTreeMap` from path to ranges.
- `refactors/pending/sorted-selection-sets.md` moved to `refactors/past` (`c53124f97`). Question 15 was about that move.

## What the user writes and sees

The user writes nothing new. No iso literal changes, and the formatter keeps the order in which a literal is written.

The user sees a different order of properties in two kinds of generated file. In every `execution_plan.ts` and in every file under `record_plans/`, the properties of a step are in the order `args`, `data`, `field`, `kind`, `nested`, `selectedWithoutSelectionSet`, where today they are in the order `kind`, `field`, `args`, `data`, `selectedWithoutSelectionSet`, `nested`. In a file under `record_plans/`, `selectionSets` comes before `steps`, where today `steps` comes first.

Before:

```ts
// from demos/construction/src/__isograph/Name/record_plans/38e06ebe44aad386.ts
import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../HomePage';
import String__record_plan__8422564c4e44ff90 from '../../String/record_plans/8422564c4e44ff90';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: String__record_plan__8422564c4e44ff90,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
```

After:

```ts
// from demos/construction/src/__isograph/Name/record_plans/38e06ebe44aad386.ts
import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../../HomePage';
import String__record_plan__8422564c4e44ff90 from '../../String/record_plans/8422564c4e44ff90';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  selectionSets: [
    [
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
  steps: [
    {
      args: [],
      data: null,
      field: Name__asString__resolver,
      kind: 'ConstructField',
      nested: String__record_plan__8422564c4e44ff90,
      selectedWithoutSelectionSet: false,
    },
  ],
});
```

No file name changes, because the name of a record plan file is a hash of the selection sets of its key and not of the printed text (`crates/typescript_artifacts/src/names.rs:83`). `param_type.ts`, `output_type.ts`, `entrypoint.ts`, `iso.ts` and `tsconfig.json` do not change, because the members that they write are already in byte order.

One named import changes, and only for a project that exports a field or an entity under the name that the generated file uses for it. `import type { resolver as resolver } from '../../../../HomePage';` becomes `import type { resolver } from '../../../../HomePage';`. The demo has no such export.

## Upstream

- Upstream writes an object literal of a generated file as text, with its properties in a fixed order that the Rust code gives and with `kind` first (`../isograph/crates/artifact_content/src/reader_ast.rs:337`, `../isograph/crates/artifact_content/src/normalization_ast_text.rs:38`).
- Upstream writes the members of a parameter type in the order in which the literal writes its selections (`../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:39`).
- Upstream writes one import statement for each artifact that a file imports, each with one specifier, in the order of a `BTreeSet` of the fields (`../isograph/crates/artifact_content/src/import_statements.rs:23`, `:34`, `:53`, `:70`). The statements that name `@isograph/react` are written as text with their specifiers in a fixed order (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:112`).

i2 deviates in the order of the properties of an object literal. The reason is the owner's decision that everything in a generated file is sorted. i2 already deviates in the other two places: the members of a parameter type are in the order of the aliases since PR 1131, and the specifiers of a named import are in byte order of their local names since the printer was written.

## The named members

### What is a named member

`crates/typescript_artifacts/src/module.rs` is the syntax tree that `swc::print` writes. Three of its nodes hold a list of members that have names.

- `ImportClause::Named(Vec<ImportSpecifier>)` (`module.rs:31`). The name of a specifier is its local name. `ModuleImports::statements` builds the list from a `BTreeMap` keyed by the local name and discards the keys (`crates/typescript_artifacts/src/imports.rs:216`, `:258`), so the list is sorted today, and the type does not say so.
- `TypeScriptType::Object(Vec<ReadonlyProperty>)` (`module.rs:107`). It is built in two places, with three fixed names and from the map of a `ReaderSelectionSet` (`crates/typescript_artifacts/src/param_type.rs:57`, `:83`), so the list is sorted today, and the type does not say so.
- `Expression::Object(Vec<ObjectProperty>)` (`module.rs:157`). It is built in four places (`crates/typescript_artifacts/src/entrypoint.rs:66`, `crates/typescript_artifacts/src/execution_plan.rs:184`, `:205`, `:251`), in the order of the Rust code. Two of the four are not sorted.

No other node of `module.rs` or `imports.rs` holds members that have names. `Bindings.named` and `Bindings.defaults` in `imports.rs` are a `BTreeMap` and a `BTreeSet` already, and `ModuleImports` is a `BTreeSet<ImportedName>`. TypeScript reads the parameters and type parameters of a function, the arguments of a call and of a type reference, the segments of a dotted name and the elements of an array by position. They are class (a) in the audit below.

The options for the three nodes are these.

- (a) A `BTreeMap` whose key is the name and whose value is the rest of the member. `ReadonlyProperty` and `ObjectProperty` are deleted, because their two fields are the key and the value. Two members with one name are not a value of the type, and neither is an unsorted list.
- (b) The `Vec`s as they are, sorted in `swc::print`. A tree then exists whose order differs from the file's, and two trees that print the same text are not equal.
- (c) A `BTreeSet` of the member structs with a derived `Ord`. `Expression` and `TypeScriptType` then need `Ord` on every node of the tree, the set admits two members with one name, and the order of the specifiers of an import becomes the order of the imported names where it is the order of the local names today.

This doc holds (a). It is the form that PR 1136 gave `ReaderSelectionSet` and that PR 1137 gave `PlanSelectionSet`.

The key is a `String`. Its `Ord` compares bytes, which is the order that `SelectionName` has (`relay-crates/intern/src/string.rs:136`), so the members of an object type that come from a `ReaderSelectionSet` keep their order.

### Object types and object literals

Before:

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`
```

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ReadonlyProperty {
    pub name: String,
    pub type_: TypeScriptType,
}
```

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<Expression>),
    Object(Vec<ObjectProperty>),
    /// `<expression> as <type>`
    As(Box<AsExpression>),
    /// `<callee>(<args>)`
    Call(Box<CallExpression>),
    /// `(<params>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
}
```

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObjectProperty {
    pub name: String,
    pub value: Expression,
}
```

After, with `ReadonlyProperty` and `ObjectProperty` deleted:

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`. A key is the name of a member.
```

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<Expression>),
    /// `{ <name>: <value>, ... }`. A key is the name of a property.
```

`module.rs` imports `std::collections::BTreeMap`. The derives do not change, because a `BTreeMap<String, V>` is `Clone`, `Debug` and `PartialEq` when `V` is.

### Named imports

The key of the map is the local name, and the value is the imported name. `ImportSpecifier` has `local: Option<String>` today, in which `None` says that the local name is the imported name. With the local name as the key, the value that remains is the imported name, and a specifier whose two names are equal prints without `as`. Open question 16 gives the options.

Before:

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ImportClause {
    /// `<local>`
    Default(String),
    /// `{ <specifier>, ... }`
    Named(Vec<ImportSpecifier>),
}

/// A specifier prints as `<imported> as <local>`, or as `<imported>` when
/// `local` is `None`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ImportSpecifier {
    pub imported: String,
    pub local: Option<String>,
}
```

```rust
// from crates/typescript_artifacts/src/module.rs
impl ImportSpecifier {
    pub(crate) fn plain(imported: &str) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: None,
        }
    }

    pub(crate) fn renamed(imported: &str, local: String) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: local.wrap_some(),
        }
    }

    pub(crate) fn local_name(&self) -> &str {
        self.local.as_deref().unwrap_or(self.imported.as_str())
    }
}
```

After:

```rust
// from crates/typescript_artifacts/src/module.rs
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ImportClause {
    /// `<local>`
    Default(String),
    /// `{ <specifier>, ... }`. A key is the local name of a specifier, and
    /// its value is the imported name. A specifier prints as
    /// `<imported> as <local>`, or as `<local>` when the two names are equal.
    Named(BTreeMap<String, String>),
}
```

`ImportSpecifier` moves to `imports.rs`, where `imported_binding` builds one for each named binding, and it becomes private to that file. `local` is a `String`, `plain` sets it to the imported name, and `local_name` is deleted, because nothing calls it. `Bindings.named` holds the imported name as its value.

Before:

```rust
// from crates/typescript_artifacts/src/imports.rs
#[derive(Default)]
struct Bindings {
    defaults: BTreeSet<String>,
    named: BTreeMap<String, ImportSpecifier>,
}
```

After:

```rust
// from crates/typescript_artifacts/src/imports.rs
/// `<imported> as <local>`
struct ImportSpecifier {
    imported: String,
    local: String,
}

impl ImportSpecifier {
    fn plain(imported: &str) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: imported.to_owned(),
        }
    }

    fn renamed(imported: &str, local: String) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local,
        }
    }
}

/// A key of `named` is the local name of a specifier, and its value is the
/// imported name.
#[derive(Default)]
struct Bindings {
    defaults: BTreeSet<String>,
    named: BTreeMap<String, String>,
}
```

The nine calls of `ImportSpecifier::plain` and `ImportSpecifier::renamed` in `imported_binding` (`imports.rs:281` to `:327`) do not change.

`ModuleImports::statements` inserts the pair and hands the map to the clause.

Before:

```rust
// from crates/typescript_artifacts/src/imports.rs
                        Binding::Named(specifier) => {
                            bindings
                                .named
                                .insert(specifier.local_name().to_owned(), specifier);
                        }
```

```rust
// from crates/typescript_artifacts/src/imports.rs
                let named = if bindings.named.is_empty() {
                    None
                } else {
                    ImportClause::Named(bindings.named.into_values().collect()).wrap_some()
                };
```

After:

```rust
// from crates/typescript_artifacts/src/imports.rs
                        Binding::Named(specifier) => {
                            bindings.named.insert(specifier.local, specifier.imported);
                        }
```

```rust
// from crates/typescript_artifacts/src/imports.rs
                let named = if bindings.named.is_empty() {
                    None
                } else {
                    ImportClause::Named(bindings.named).wrap_some()
                };
```

### The printer

`swc::print` iterates each map, so it writes the members in byte order of their names.

Before:

```rust
// from crates/typescript_artifacts/src/swc.rs
        ImportClause::Named(specifiers) => specifiers
            .iter()
            .map(|specifier| {
                let (local, imported) = match specifier.local.as_ref() {
                    Some(local) => (
                        local.as_str(),
                        ModuleExportName::Ident(ident(specifier.imported.as_str())).wrap_some(),
                    ),
                    None => (specifier.imported.as_str(), None),
                };
                swc_ecma_ast::ImportSpecifier::Named(ImportNamedSpecifier {
                    span: DUMMY_SP,
                    local: ident(local),
                    imported,
                    is_type_only: false,
                })
            })
            .collect(),
```

After:

```rust
// from crates/typescript_artifacts/src/swc.rs
        ImportClause::Named(specifiers) => specifiers
            .iter()
            .map(|(local, imported)| {
                swc_ecma_ast::ImportSpecifier::Named(ImportNamedSpecifier {
                    span: DUMMY_SP,
                    local: ident(local.as_str()),
                    imported: if imported == local {
                        None
                    } else {
                        ModuleExportName::Ident(ident(imported.as_str())).wrap_some()
                    },
                    is_type_only: false,
                })
            })
            .collect(),
```

Before:

```rust
// from crates/typescript_artifacts/src/swc.rs
        TypeScriptType::Object(properties) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: properties
                .iter()
                .map(|property| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Expr::Ident(ident(property.name.as_str())).boxed(),
                        computed: false,
                        optional: false,
                        type_ann: type_annotation(property.type_.reference()).wrap_some(),
                    })
                })
                .collect(),
        }),
```

After:

```rust
// from crates/typescript_artifacts/src/swc.rs
        TypeScriptType::Object(properties) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: properties
                .iter()
                .map(|(name, type_)| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Expr::Ident(ident(name.as_str())).boxed(),
                        computed: false,
                        optional: false,
                        type_ann: type_annotation(type_).wrap_some(),
                    })
                })
                .collect(),
        }),
```

Before:

```rust
// from crates/typescript_artifacts/src/swc.rs
        Expression::Object(properties) => Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props: properties
                .iter()
                .map(|property| {
                    PropOrSpread::Prop(
                        Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(IdentName::new(
                                property.name.as_str().into(),
                                DUMMY_SP,
                            )),
                            value: expr(property.value.reference()),
                        })
                        .boxed(),
                    )
                })
                .collect(),
        }),
```

After:

```rust
// from crates/typescript_artifacts/src/swc.rs
        Expression::Object(properties) => Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props: properties
                .iter()
                .map(|(name, value)| {
                    PropOrSpread::Prop(
                        Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(IdentName::new(name.as_str().into(), DUMMY_SP)),
                            value: expr(value),
                        })
                        .boxed(),
                    )
                })
                .collect(),
        }),
```

### Every place that builds an object

There are six. Each writes its properties in byte order in the Rust code as well, so that the code reads in the order of the file.

1. The object of variables that an entrypoint passes is empty. `entrypoint.rs` imports `std::collections::BTreeMap`.

Before:

```rust
// from crates/typescript_artifacts/src/entrypoint.rs
            args: vec![
                plan,
                Expression::Object(Vec::new()),
                Expression::Identifier(RECORD.to_owned()),
            ],
```

After:

```rust
// from crates/typescript_artifacts/src/entrypoint.rs
            args: vec![
                plan,
                Expression::Object(BTreeMap::new()),
                Expression::Identifier(RECORD.to_owned()),
            ],
```

2. A step. `property` returns the pair that the map collects, and `step_expression` collects the chain as it does today. `execution_plan.rs` imports `std::collections::BTreeMap` and no longer imports `ObjectProperty`. The generated order changes from `kind`, `field`, `args`, `data` to `args`, `data`, `field`, `kind`.

Before:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
    let common = [
        property("kind", Expression::String(kind.to_owned())),
        property("field", field),
        property("args", Expression::Array(Vec::new())),
        property(
            "data",
            step.data.as_ref().map_or(Expression::Null, |data| {
                selection_set_expression(data, imports)
            }),
        ),
    ];
    let to = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(to) => to_properties(db, to, imports).wrap_some(),
    };
    Expression::Object(common.into_iter().chain(to.into_iter().flatten()).collect())
}

fn property(name: &str, value: Expression) -> ObjectProperty {
    ObjectProperty {
        name: name.to_owned(),
        value,
    }
}
```

After:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
    let common = [
        property("args", Expression::Array(Vec::new())),
        property(
            "data",
            step.data.as_ref().map_or(Expression::Null, |data| {
                selection_set_expression(data, imports)
            }),
        ),
        property("field", field),
        property("kind", Expression::String(kind.to_owned())),
    ];
    let to = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(to) => to_properties(db, to, imports).wrap_some(),
    };
    Expression::Object(common.into_iter().chain(to.into_iter().flatten()).collect())
}

fn property(name: &str, value: Expression) -> (String, Expression) {
    (name.to_owned(), value)
}
```

3. The two properties that a step of a field with `to` adds. The generated order changes from `selectedWithoutSelectionSet`, `nested` to `nested`, `selectedWithoutSelectionSet`.

Before:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
fn to_properties<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    to: &ToStep,
    imports: &mut ModuleImports,
) -> impl Iterator<Item = ObjectProperty> + use<TProfile> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = to.nested.as_ref().map_or(Expression::Null, |key| {
        imports.record_plan(record_plan_file(db, key))
    });
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
        property("nested", nested),
    ]
    .into_iter()
}
```

After:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
fn to_properties<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    to: &ToStep,
    imports: &mut ModuleImports,
) -> impl Iterator<Item = (String, Expression)> + use<TProfile> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = to.nested.as_ref().map_or(Expression::Null, |key| {
        imports.record_plan(record_plan_file(db, key))
    });
    [
        property("nested", nested),
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
    ]
    .into_iter()
}
```

4. A selection of a plan's selection set. `alias` and `valueIndex` are in byte order today, and the generated text does not change.

Before:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
                Expression::Object(vec![
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(alias.lookup().to_owned()),
                                type_: selection_name,
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(value_index.0)),
                ])
```

After:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
                Expression::Object(BTreeMap::from([
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(alias.lookup().to_owned()),
                                type_: selection_name,
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(value_index.0)),
                ]))
```

5. A record plan. The generated order changes from `steps`, `selectionSets` to `selectionSets`, `steps`.

Before:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
                Expression::Object(vec![
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(alias.lookup().to_owned()),
                                type_: selection_name,
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(value_index.0)),
                ])
```

After:

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
                Expression::Object(BTreeMap::from([
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(alias.lookup().to_owned()),
                                type_: selection_name,
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(value_index.0)),
                ]))
```

6. The object types of `param_type.ts`. `data`, `parameters` and `self` are in byte order today, and the members of `data` are in the order of the aliases of a `ReaderSelectionSet` today, so the generated text does not change. `param_type.rs` imports `std::collections::BTreeMap` and no longer imports `ReadonlyProperty`.

Before:

```rust
// from crates/typescript_artifacts/src/param_type.rs
        aliased: TypeScriptType::Object(vec![
            property("data", data_type),
            property("parameters", empty_object()),
            property("self", self_type),
        ]),
```

```rust
// from crates/typescript_artifacts/src/param_type.rs
    TypeScriptType::Object(
        selection_set
            .0
            .iter()
            .map(|(alias, selection)| {
                property(
                    alias.lookup(),
                    selected_type(db, client, parent, selection, imports)?,
                )
                .wrap_ok()
```

```rust
// from crates/typescript_artifacts/src/param_type.rs
fn property(name: &str, type_: TypeScriptType) -> ReadonlyProperty {
    ReadonlyProperty {
        name: name.to_owned(),
        type_,
    }
```

After:

```rust
// from crates/typescript_artifacts/src/param_type.rs
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type),
            property("parameters", empty_object()),
            property("self", self_type),
        ])),
```

```rust
// from crates/typescript_artifacts/src/param_type.rs
    TypeScriptType::Object(
        selection_set
            .0
            .iter()
            .map(|(alias, selection)| {
                property(
                    alias.lookup(),
                    selected_type(db, client, parent, selection, imports)?,
                )
                .wrap_ok()
```

```rust
// from crates/typescript_artifacts/src/param_type.rs
fn property(name: &str, type_: TypeScriptType) -> (String, TypeScriptType) {
    (name.to_owned(), type_)
}
```

### What reads the order of the properties

Nothing does. Every reader of a generated object reads its properties by name.

- A step is read in `runPlan` (`libs/isograph-runtime/src/executionPlan.ts:237`). It reads `step.data` (`:239`), `step.args` (`:240`), `step.kind` in a `switch` (`:243`), `step.field` (`:245`, `:265`, `:284`, `:289`), `step.selectedWithoutSelectionSet` (`:248`, `:268`) and `step.nested` (`:251`, `:271`).
- A record plan is read in `pushSelectionSetResults`, which destructures `steps` and `selectionSets` by name (`executionPlan.ts:316`).
- A selection is read in `selectionData`, which destructures `alias` and `valueIndex` by name (`executionPlan.ts:338`).
- An argument is read in `substitute`, which destructures `name` and `value` by name (`executionPlan.ts:346`). No generated file has an argument yet, because every step has `args: []`.
- The object of variables that an entrypoint passes is read in `argumentValue` with `Object.hasOwn(variables, value.name)` and `variables[value.name]`.
- An object type of `param_type.ts` is read by the type checker. Assignability and the narrowing of a union by `kind` do not depend on the order of the members of a type.

The non-test sources of `libs/isograph-runtime/src`, `libs/isograph-disposable-types/src` and `libs/isograph-babel-plugin` have no `Object.keys`, `Object.entries`, `Object.values`, `Object.getOwnPropertyNames`, `Object.assign`, `Reflect.ownKeys`, `for ... in`, `JSON.stringify` and no object spread. The one `...` is the rest parameter of a function in `libs/isograph-disposable-types/src/index.ts:11`. The demo's sources outside `__isograph` have three `...`, each of which spreads an array (`demos/construction/src/log.ts:43`, `HomePage.tsx:187`, `promiseHelpers.ts:77`).

The positional destructurings of the runtime are of the pairs that functions return at run time, as in `const [values, dispose] = runPlan(plan, variables, record)`. No generated value is a pair. The arrays that a generated file writes are the steps, the selections of a selection set and the selection sets of a record plan. The runtime iterates each in order, and this change does not touch them.

The Babel transform replaces an entrypoint literal with a default import of `<E>/fields/<f>/entrypoint.ts` and a field literal with its argument (`libs/isograph-babel-plugin/compileTag.js:138`, `:178`). The swc transform does the same (`ArtifactReference` at `crates/swc_isograph_plugin/src/lib.rs:156`). Neither opens a generated file, so neither reads an object of one.

A JavaScript engine evaluates the values of an object literal in written order. The values that the printer writes are literals, identifiers of imports, arrays of these and `'<alias>' as SelectionName`. None is a call, so the order of evaluation has no effect.

No reader needs `kind` to be the first property. The cost of the change is to a person who reads a generated step: `kind` is the fourth property, after `args`, `data` and `field`.

The hand-written types of the runtime (`ConstructFieldStep` at `executionPlan.ts:26`, `NestedPlan` at `:78`) and the hand-written plans of `libs/isograph-runtime/test/executionPlan.test.ts` are not generated, and they keep their order.

### Keys that need quotes, computed keys, spreads, repeated keys, comments

- The tree has no node for a computed key, a spread, a method, a getter or a quoted key, today or after this change. The printer writes every key as an identifier (`crates/typescript_artifacts/src/swc.rs:207`, `:422`).
- No key that is written today needs quotes. The keys of an object literal are ten fixed names. The keys of an object type are three fixed names and the aliases of selections, and an alias is an iso identifier, `[a-zA-Z_][a-zA-Z0-9_]*` (`crates/isograph_parser/src/token_kind.rs:65`), which TypeScript accepts as a property name without quotes. An identifier does not start with a digit, so no key is one of the integer keys that JavaScript orders before the others.
- The key of the map is a `String`, so the type still admits a key that is not an identifier. Nothing builds one.
- No object that is written today has two properties with one name. The fixed names of each object are distinct, and the aliases are the keys of the map of a `ReaderSelectionSet`. After this change such an object is not a value of the type. `BTreeMap::from` and `collect` keep the last value for a repeated key and report nothing, so a repeated fixed name in the Rust code would lose a property. The six places above have at most six names each, and each place writes its names in one expression.
- Two named imports with one local name in one statement replace each other today, because `Bindings.named` is a map keyed by the local name and `statements` does not read what `insert` returns (`imports.rs:201`). This change keeps that. The local names are built from the entity and the field with `__` between them (`crates/typescript_artifacts/src/names.rs:38`), and an iso identifier can contain `__`, so `field A.b__c` and `field A__b.c` in one source file both give `A__b__c__resolver`. Open question 19 is about that.
- The printer writes no comment and no blank line inside an object. The emitter has `comments: None` (`swc.rs:47`), the tree has no node for a comment, and `a_plan_has_no_comments` asserts the fact (`crates/typescript_artifacts/tests/generate_artifacts.rs:378`).

### Import statements and top-level items

Neither is in the scope of this change, and neither is a map by nature.

- `TypeScriptModule.imports` is a `Vec<Import>` (`module.rs:7`). `ModuleImports::statements` builds it from a `BTreeMap<(ImportedModule, ImportKind), Bindings>` (`imports.rs:175`), so it has no duplicate and its order does not come from source order: statements from packages come first, statements from relative modules after, each group is in byte order of the specifier, `import type` comes before `import`, and a default import comes before the named imports. JavaScript evaluates the imported modules in the order of the statements, and a source file of the user can have an effect when it is loaded, so the order is data. Open question 18 asks whether the order becomes the byte order of the specifiers.
- `TypeScriptModule.items` is a `Vec<TypeScriptItem>` (`module.rs:8`). Its order is data. `let executionPlan` comes before the `export default` that assigns it, and TypeScript tries the overloads of `iso` in the order in which `iso.ts` declares them, which `a_longer_literal_text_is_tried_before_its_prefix` asserts.

### What formats and lints a generated file

- The compiler formats each file with dprint before it writes it (`crates/typescript_artifacts/src/format.rs:29`). The configuration keeps the order of the import statements and of the specifiers as the printer wrote them (`module_sort_import_declarations(SortOrder::Maintain)` and `import_declaration_sort_named_imports(SortOrder::Maintain)` at `format.rs:23`, `:24`). dprint does not reorder the properties of an object.
- Prettier does not read a generated file. `.prettierignore:1` is `**/__isograph/**`, so the plugin that sorts imports, `@ianvs/prettier-plugin-sort-imports`, does not run on one.
- oxlint does not read a generated file. `.oxlintrc.json:3` ignores `__isograph`, and the configuration enables no rule about the order of keys or of imports.
- `tsc --noEmit` in the demo reads the generated files, because `demos/construction/tsconfig.json` includes `src`. The order of properties has no effect on a type.

Byte order is therefore what the files have, and no tool of the repo expects another order.

### The demo

Fourteen generated files of `demos/construction/src/__isograph` change, and each changes only in the order of properties. No file is added, deleted or renamed.

- `Name/record_plans/38e06ebe44aad386.ts`
- `President/record_plans/1effb0eaeb4fe834.ts`
- `President/record_plans/35a3b7b7fb718ed7.ts`
- `President/record_plans/41cbead8c5463c49.ts`
- `President/record_plans/71ca518004934a0b.ts`
- `President/record_plans/88276e722e40a0d2.ts`
- `President/record_plans/88e8481264071f07.ts`
- `President/record_plans/8c61174c1741ea24.ts`
- `President/record_plans/e69da468fbfb87ed.ts`
- `Query/fields/ChainPage/execution_plan.ts`
- `Query/fields/HomePage/execution_plan.ts`
- `Query/fields/MountRushmorePage/execution_plan.ts`
- `Query/fields/ProfilePage/execution_plan.ts`
- `String/record_plans/8422564c4e44ff90.ts`

"What the user writes and sees" above shows the first of them before and after. The files are regenerated by the compiler: `demos/construction/src/__isograph` is deleted, `isograph start --config demos/construction/isograph.config.json` runs with a private `HOME` until its log says `compiled errors=0`, and `isograph stop` ends it.

## The audit

The scope is every `Vec<...>` that is a struct field, an enum payload, a type alias, the return type of a memo or the return type of a `pub` function, in the production code of `crates/isograph_compiler`, `crates/typescript_artifacts`, `crates/isograph_cli`, `crates/isograph_lsp` and `crates/isograph_extract_typescript`. Locals, parameters, `&mut Vec` out-parameters, private functions, test modules, `test_profile.rs` and the parser crates are outside the scope. `entered: &mut Vec<SelectableKey>` in `insert_selection` and `insert_selection_set` (`execution_plan.rs:121`, `:242`) is an out-parameter, and its order is the path that the error message prints.

Each `Vec` has one of four classes.

- (a) The order is data. Something reads the order.
- (b) It is a set or a map. Its elements are unique by construction or by a key, and it is already sorted, or nothing reads its order. PR 1137 converted the seven that needed no decision, and "The named members" above converts the three in `module.rs` that the owner decided.
- (c) It stays a `Vec` for another reason, which the line states.
- (d) It needs a decision. "Open questions" gives the options and the option that this doc holds.

### Class (a), the order is data

- `crates/isograph_compiler/src/execution_plan.rs:39`, `ExecutionPlan(pub Vec<ExecutionPlanStep>)`, is (a). The runtime runs the steps in order, and a `ValueIndex` is a position in the values that the steps append in that order.
- `crates/isograph_compiler/src/execution_plan.rs:77`, `NestedPlan.selection_sets`, is (a). Entry `i` belongs to selection set `i` of the key, and the step of the field appends the value of selection set `i` at the matching position.
- `crates/isograph_compiler/src/database.rs:98`, `CompilerConfig.source_files`, is (a). The patterns are those of the config file in written order, and the last pattern that matches a path decides (`crates/isograph_cli/src/watch.rs:249`).
- `crates/isograph_cli/src/watch.rs:249`, `Globs.patterns`, is (a) for the same reason.
- `crates/isograph_cli/src/watch.rs:66`, `StartedWatcher.boot`, and the `Vec<SourceFileEvent>` that the watcher's channel carries (`watch.rs:71`, `:85`, `crates/isograph_cli/src/daemon.rs:53`, `:203`) are (a). `apply` handles the events of a batch in order, and a create followed by a remove of one path differs from the reverse.
- `crates/isograph_cli/src/discover.rs:184`, `Executor.prefix`, is (a). It is the arguments of a command line.
- `crates/isograph_compiler/src/host_language.rs:69`, the return type of `HostLanguage::extract_iso_literals_from_text`, with its implementation at `crates/isograph_extract_typescript/src/lib.rs:50` and the memos `extract_iso_literals` and `parsed_iso_literals_in_file` at `crates/isograph_compiler/src/iso_literals.rs:30` and `:41`, is (a). The literals are in the order of the file. `LiteralId.index` is a position in the list (`iso_literals.rs:113`).
- `crates/isograph_compiler/src/references.rs:29`, the return type of `references_in_file`, is (a). The references are in the order of the text, and `references_in_file_to` keeps that order for the ranges that the editor lists.
- `crates/isograph_lsp/src/references.rs:26`, the `Vec<lsp_types::Range>` that is the value of the map `References.references`, is (a). It is the order of the locations of one file in the LSP response. `lsp_types::Range` has no `Ord`, so it cannot be an element of a `BTreeSet`.
- `crates/typescript_artifacts/src/module.rs:7` and `:8`, `TypeScriptModule.imports` and `TypeScriptModule.items`, are (a). They are the statements of a TypeScript file in the order in which `swc::print` writes them. `imports` is sorted by construction, because `ModuleImports::statements` builds it from a `BTreeMap` (`crates/typescript_artifacts/src/imports.rs:180`, which is (a) as well). Open question 18 asks whether that order becomes the byte order of the specifiers. The order of `items` is semantic: `let executionPlan` comes before the `export default` that assigns it, and the overloads of `iso` come before the implementation.
- `crates/typescript_artifacts/src/module.rs:84`, `:85`, `:126`, `:139`, `:140`, `:156`, `:189` and `:194` are (a). They are `FunctionSignature.type_params`, `FunctionSignature.params`, `TypeReference.args`, `TypeofQuery.rest`, `TypeofQuery.args`, `Expression::Array`, `CallExpression.args` and `ArrowFunction.params`. Each is a positional list of TypeScript syntax: parameters, type arguments, the segments of a dotted name, the elements of an array.
- `crates/typescript_artifacts/src/module.rs:103` and `:105`, `TypeScriptType::Intersection` and `TypeScriptType::Union`, are (a). The printer writes the members in order, and each is built with a fixed order (`T | null`). Open question 17 asks whether the members of a union are sorted.
- `crates/isograph_lsp/src/completion.rs:21`, `crates/isograph_lsp/src/file_diagnostics.rs:16`, `crates/isograph_lsp/src/file_semantic_tokens.rs:16` and `crates/isograph_lsp/src/semantic_tokens.rs:20` and `:43` are (a). Each is a list that the LSP protocol defines as an array. Semantic tokens are encoded relative to the token before.
- `crates/isograph_lsp/src/line_index.rs:11` and `:12`, `LineIndex.breaks` and `LineIndex.wide_chars`, are (a). The position of a line break is the line number, and both are searched by offset with a binary search.
- Every return type `Vec<IsographEffect>` is (a): `crates/isograph_cli/src/effect.rs:62`, `adapter.rs:206`, `:220`, `:234`, `compile.rs:47`, `:56`, `:75`, `diagnostics.rs:33`, `:46`, `lsp_notification_dispatch.rs:27`, `:28`, and `state.rs:88`, `:100`, `:122`, `:149`, `:194`, `:208`, `:224`, `:239`, `:259`, `:287`, `:331`. The event loop sends the effects in order.
- `crates/isograph_cli/src/effect.rs:59`, `PublishDiagnosticsEffect.notifications`, is (a). The notifications are sent in order.

### Class (c), a `Vec` for another reason

- The lists of errors are (c): `crates/isograph_compiler/src/compiler_errors.rs:32`, `crates/isograph_compiler/src/iso_literals.rs:65` and `:88`, `crates/isograph_compiler/src/validation.rs:133`, and `HostLanguage::literal_errors` at `crates/isograph_compiler/src/host_language.rs:77` with its implementation at `crates/isograph_extract_typescript/src/lib.rs:97`. An error has no key. Two errors can have one span, and the error types have no `Ord`. The readers map the list to LSP diagnostics in the same order, or sort the reports for printing.
- `crates/isograph_cli/src/compile.rs:129`, the return type of `project_errors`, is (c). The function sorts the reports by path and start position for the log. Two reports can have one path and one start, and `CompilerErrorReport` has no `Ord`, because `lsp_types::Range` has none.
- `crates/isograph_cli/src/diagnostics.rs:19` and `:104`, the `Vec<lsp_types::Diagnostic>` that is the value of the map of published diagnostics, is (c). It is the payload of one LSP notification, and it is compared with the payload that was sent before.
- `crates/isograph_compiler/src/directive_set.rs:100`, `DirectiveDeserializer(Vec<&WithSpan<Argument>>)`, is (c). The list is the arguments of one directive as written, and serde's `MapDeserializer` reads them. A map would drop a repeated argument before serde reports it as a duplicate field.
- `crates/isograph_compiler/src/schema.rs:316` and `:342`, the return types of `source_entity_definitions` and `source_selectable_definitions`, are (c). Each is every definition of one name. The one reader, `unique_definition`, takes the first two elements to tell no definition, one definition and more than one. No reader looks an element up, and `Entity` and `Selectable` have no `Ord`.

### Class (d), needs a decision

No change of this doc touches these. "Open questions" gives the options for each.

- `crates/isograph_compiler/src/execution_plan.rs:71`, `RecordPlanKey.nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>`, is (d). Open question 6.
- `crates/isograph_compiler/src/execution_plan.rs:375`, the return type of `record_plan_keys`, is (d). It is a set, and `RecordPlanKey` has no `Ord`. Open question 7.
- `crates/isograph_compiler/src/field_declaration.rs:85`, `ReaderSelection.arguments: Vec<ArgumentName>`, is (d). Open question 8.
- `crates/isograph_compiler/src/host_language.rs:82`, the return type of `HostLanguage::generate_artifacts`, with `crates/typescript_artifacts/src/lib.rs:49` and `crates/isograph_extract_typescript/src/lib.rs:83`, is (d). It is a map from path to text whose keys are not unique by construction. Open question 9.
- `crates/isograph_compiler/src/schema.rs:272`, the return type of `selectables_for_entity`, is (d). It has one entry for each selectable name, in name order. Open question 10.
- `crates/isograph_compiler/src/wrapper.rs:15`, `UnionWrapper<T>(pub Vec<WrapperVariant<T>>)`, is (d). A union has no order in the model, and one reader takes its first entity. Open question 11.
- `crates/isograph_compiler/src/validation.rs:484`, `Scope(Vec<(VariableName, Option<VariableType>)>)`, is (d). It is a map from variable name to type that is searched in written order. Open question 12.

### Hash and insertion-ordered collections that remain

After PR 1132 and PR 1129, the production code of the five crates has two.

- `step_order`, an `IndexMap<SelectableKey, StepField<'db>>` (`crates/isograph_compiler/src/execution_plan.rs:96`, `:120`, `:241`, `:273`, `:339`, `:488`). The order of insertion is the order of the steps.
- `keys`, an `IndexSet<RecordPlanKey>` in `record_plan_keys` (`execution_plan.rs:376`). The loop reads the keys by index while it adds keys, and `RecordPlanKey` has no `Ord`.

PR 1129 deleted the two `IndexSet`s named `reached` and `selected`, with the functions that held them.

The test modules of `crates/isograph_compiler/src/database.rs` and `crates/isograph_cli/src/state.rs` build `HashSet`s and `HashMap`s to compare without order.

Outside the five crates:

- `crates/resolve_position_macros/src/map_generics.rs:10`, `:61`, `:71` and `crates/resolve_position_macros/src/resolve_position_macro.rs:113`, `:761`, `:781`, `:856` hold `generics_map: HashMap<syn::Ident, syn::GenericArgument>`. The proc macro only calls `.get` on it (`map_generics.rs:26`, `:47`), so the code that the macro generates does not depend on the order of the hash table. Open question 14.
- `crates/pico/src/database.rs:54`, `top_level_call_lru_cache: LruCache<DerivedNodeId, ()>`.
- `crates/pico/src/database.rs:55`, `retained_calls: DashMap<DerivedNodeId, usize>`.
- `crates/pico/src/database.rs:75`, `param_id_to_index: DashMap<ParamId, Index<ParamId>>`.
- `crates/pico/src/database.rs:76`, `derived_node_id_to_revision: DashMap<DerivedNodeId, DerivedNodeRevision>`.
- `crates/pico/src/database.rs:80`, `source_nodes: HashMap<Key, SourceNode>`.
- `crates/pico/src/garbage_collection.rs:31` and `:32`, the locals `processed_nodes` and `processed_params`, each a `HashSet`, and `:37` and `:38`, two new `DashMap`s.
- `crates/pico/tests/tracking_field/correctness.rs:7`, `efficiency.rs:13` and `never_written.rs:11`, `TestMap(HashMap<String, SourceId<Input>>)`.

This doc does not change `crates/pico` or `crates/pico_macros`. They are the same on `i2` and on `main`, byte for byte. `crates/pico_macros` has no hash collection. The other crates under `crates/` have none.

## Properties this changes

1. `TypeScriptType::Object` holds a `BTreeMap<String, TypeScriptType>`, and `ReadonlyProperty` does not exist.
2. `Expression::Object` holds a `BTreeMap<String, Expression>`, and `ObjectProperty` does not exist.
3. `ImportClause::Named` holds a `BTreeMap<String, String>` from the local name to the imported name.
4. `ImportSpecifier` is private to `imports.rs`, its `local` is a `String`, and it has no `local_name`.
5. An object type, an object literal or a named import with two members under one name is not a value of the tree. Today the tree holds it and the printer writes both.
6. A named import whose imported name is its local name prints as `{ <name> }`. Today a specifier that `ImportSpecifier::renamed` builds with two equal names prints as `{ <name> as <name> }`.
7. The properties of a step are generated in the order `args`, `data`, `field`, `kind`, `nested`, `selectedWithoutSelectionSet`. Today the order is `kind`, `field`, `args`, `data`, `selectedWithoutSelectionSet`, `nested`.
8. The properties of a record plan are generated in the order `selectionSets`, `steps`. Today the order is `steps`, `selectionSets`.

The change does not alter any file name, the text that is hashed for a file name, `param_type.ts`, `output_type.ts`, `entrypoint.ts`, `iso.ts`, the order of the import statements, the order of the specifiers of an import, the order of any array, the runtime or the two transforms.

## Tests

All are in `crates/typescript_artifacts/tests/generate_artifacts.rs`, and each generates the artifacts of a project of one source file.

- `the_properties_of_a_step_are_in_byte_order_of_their_names`. For `field Query.user to User` with `entrypoint Query.user`, the plan without whitespace contains `{args:[],data:null,field:Query__user__resolver,kind:'ConstructField',nested:null,selectedWithoutSelectionSet:true`.
- `the_properties_of_a_record_plan_are_in_byte_order_of_their_names`. For `field Query.Page { user {} }`, `selectionSets:` comes before `steps:` in the one record plan file.
- `the_members_of_an_object_type_are_in_byte_order_of_their_names`. For `field Query.Page { a, B }`, `param_type.ts` without whitespace contains `readonlydata:{readonlyB:Query__B__output_type;readonlya:Query__a__output_type;};`. `B` comes before `a` in byte order, after it in the literal, and after it in an order that ignores case.
- `a_selection_set_with_one_selection_is_an_object_type_with_one_member`. For `field Query.Page { a }`, `param_type.ts` without whitespace contains `readonlydata:{readonlya:Query__a__output_type;};`. It is the degenerate case of one member.
- `an_entrypoint_passes_an_empty_object_of_variables`. For `entrypoint Query.a`, `entrypoint.ts` without whitespace contains `executeEntrypoint(executionPlan(),{},record)`. It is the degenerate case of an empty object.
- `a_named_import_whose_imported_name_is_its_local_name_has_no_as`. For `export const resolver = iso(...)`, `output_type.ts` contains `import type { resolver } from`.

`specifiers_keep_byte_order_by_local_name` does not change and passes. The first, the second and the last of the new tests fail on the code before this change, and the other three pass on it.

## Docs this doc amends

These docs are idle, and each is updated when work on it starts.

- `refactors/pending/execution-plan-generation/05-typescript-artifacts.md`, `10-artifact-memos.md` and `04-execution-plan-model.md`, `refactors/pending/execution-plan-arguments.md` and `refactors/pending/execution-plan-runtime-types.md` write `ImportSpecifier`, `ReadonlyProperty` or `ObjectProperty`, or build an object with a `vec!` of properties.
- `refactors/pending/execution-plan-runtime-types.md`, `refactors/pending/execution-plan-arguments.md` and `refactors/pending/execution-plan-generation/04-execution-plan-model.md` show a generated step with `kind` first.
- `refactors/pending/execution-plan-arguments.md`, `refactors/pending/execution-plan-generation/04-execution-plan-model.md`, `10-artifact-memos.md` and `refactors/pending/language/load-plan-generation.md` write `ReaderSelection` with an `alias` field, which PR 1136 removed.
- `refactors/pending/artifact-generation.md`, `refactors/pending/artifact-set-and-types.md`, `refactors/pending/watch-mode-fixture-tests.md` and `10-artifact-memos.md` write `ArtifactChanges` or the key memos with `Vec`s, which PR 1137 converted.

## Changes in order

1. The named members are maps. `module.rs`, `imports.rs`, `swc.rs` and the six places that build an object change as "The named members" shows, the six tests are added, and the demo is regenerated. Fourteen generated files change.

## Open questions

The numbers are those of the first version of this doc. Questions 1 to 5 and 15 were about the changes that have landed, and question 13 is decided and is the change above. Questions 16 to 19 are new.

6. What is the type of `RecordPlanKey.nested_selection_sets`? A `BTreeSet<MemoRef<ReaderSelectionSet>>` does not compile, because `MemoRef` has `Hash` and `Eq` and no `Ord` (`crates/pico/src/memo_ref.rs:11`, `:31`). If pico gave `MemoRef` an `Ord`, it would compare `derived_node_id`, which `intern_ref` computes from the hash of the value (`crates/pico/src/database.rs:473`). The set would then be in the order of the hashes and not in the order of the selection sets, and `nested_record_plan` and `text_for_hash` read the key's order to write `selectionSets` and the file name. A change to pico is also a change on `main`. The options are (a) the `pub Vec` as it is, which `to_step` fills from the `BTreeSet<&ReaderSelectionSet>` of `ToSelected`, so it is sorted by value and has no duplicates by construction, (b) `BTreeSet<ReaderSelectionSet>` by value, which is ordered by value, lets `RecordPlanKey` derive `Ord`, and lets `text_for_hash` drop its `db` parameter, at the cost that every call of `nested_record_plan(db, client, key.clone())` clones and hashes every selection set of the key where today it copies `MemoRef`s, and (c) a private `Vec` with a constructor that sorts. The owner decided on 2026-12-15 that the key is plain data with `pub` fields and no methods, which excludes (c). This doc holds (a).
7. Is the result of `record_plan_keys` a set? It has no duplicates, and its order is the order in which the keys are first reached. That order reaches no file, because `ArtifactFiles::replace` keys the writes by path. `RecordPlanKey` has no `Ord`, for the reason in question 6. The options are (a) the `Vec` as it is, and (b) a `BTreeSet<RecordPlanKey>`, which needs option (b) of question 6. This doc holds (a), and it follows question 6.
8. Is `ReaderSelection.arguments` a set? It is the names of the arguments that the selection passes, in written order. Validation does not report an argument that is passed twice, so the names are not unique. No generated file reads the list, because the planner returns an error for a selection that passes arguments. `refactors/pending/positional-arguments.md` makes the field a list of values in declared position in its section 2, and the order of that list is data. The options are (a) to leave the field for that doc, and (b) a `BTreeSet<ArgumentName>` now, which drops a repeated name that nothing reports. This doc holds (a).
9. Is the result of `generate_artifacts` a map from path to text? `ArtifactFiles` already is one. The list can hold one path twice: `record_plan_file` names a record plan file by the first 8 bytes of a SHA-256, and nothing checks that two keys have two names. The options are (a) the `Vec<&(ArtifactPath, String)>` as it is, (b) `BTreeMap<&ArtifactPath, &String>`, in which a second file under one path replaces the first without an error, and (c) the map of (b) built with a check, so that two record plan keys with one file name are a `Diagnostic`. Option (c) changes the trait method `HostLanguage::generate_artifacts` and adds an error, and the artifacts are memos that return a pair. This doc holds (a), and proposes (c) as its own change.
10. Is the result of `selectables_for_entity` a map? It has one entry for each selectable name, in name order, and it is built from a `BTreeMap<SelectableName, Vec<Selectable>>`. Its one reader, completion, iterates it and reads the name from the value (`crates/isograph_lsp/src/completion.rs:133`). The options are (a) the `Vec` as it is, and (b) `BTreeMap<SelectableName, Result<Selectable, DuplicateSelectableError>>`, as `mental-model.md` writes `NamedEntity.selectables`. Under (b) the key repeats `Selectable.name`, and no reader looks a key up, so the key is a value that nothing reads. This doc holds (a) until a reader looks a selectable up in this result by name.
11. Is a `UnionWrapper` a set? In the model `A | null` and `null | A` are one type. `selectable_kind_of_declaration` takes the first entity that the type after `to` names (`crates/isograph_compiler/src/schema.rs:412`), so for `to A | B` the written order decides the target. `WrapperVariant` has no `Ord`. The options are (a) the `Vec` as it is, and (b) a `BTreeSet<WrapperVariant<T>>` with a derived `Ord`, which makes the target of `to B | A` the entity `A`. Option (b) changes which record plan a selection under such a field gets. This doc holds (a), and the question belongs to the design of a field that points at more than one entity.
12. Is `Scope` a map? It is a list of variable names and types, and `value_errors` and `argument_value_errors` take the first entry with a name. Validation does not report a variable that is declared twice. The options are (a) the `Vec` as it is, and (b) `BTreeMap<VariableName, Option<VariableType>>`, in which the last declaration of a name replaces the first. Option (b) changes which type a variable has when it is declared twice, with no error that reports the second declaration. This doc holds (a) until a variable declared twice is a validation error.
14. Does `generics_map` in `crates/resolve_position_macros` become a `BTreeMap<syn::Ident, syn::GenericArgument>`? `syn::Ident` implements `Ord`. Nothing iterates the map, so the change has no effect on the generated code. The options are (a) to leave it, because the owner's rule was stated for the compiler and the CLI, and (b) to convert it in its own change. This doc holds (a) and lists the map.
16. What is the value of the map of a named import? The options are (a) the imported name, a `String`, so that the clause is a `BTreeMap<String, String>` from local name to imported name, (b) `Option<String>`, in which `None` says that the imported name is the local name, and (c) today's `ImportSpecifier`, with its `imported` and its `local: Option<String>`. Under (c) the key repeats the local name of the value, and a value whose local name differs from its key is a second impossible state, which is the reason PR 1136 removed `alias` from `ReaderSelection`. Under (b) `Some(name)` under the key `name` and `None` are two values for one import. Under (a) each import has one value, and the printer writes `as` when the two names differ. The cost of (a) is property 6: `{ resolver as resolver }` prints as `{ resolver }`, which imports the same binding. Under (a) the map has two `String`s with two roles, and the comment on the variant says which is which. This doc holds (a).
17. Are the members of a union type sorted? `TypeScriptType::Union` is built in one place, as `T | null` (`crates/typescript_artifacts/src/execution_plan.rs:114`), and `TypeScriptType::Intersection` in one place, as `T & MatchesWhitespaceAndString<'...', T>` (`crates/typescript_artifacts/src/iso.rs:109`). Neither order comes from source order, and the members have no names. The options are (a) the `Vec`s as they are, and (b) a `BTreeSet<TypeScriptType>` for the union, which needs a derived `Ord` on every node of the type tree and writes `null | ExecutionPlan`, because `Keyword` is declared before `Reference`. An intersection stays a list under both, because the order of an intersection of function types decides the order of its overloads. This doc holds (a). The owner's answer names properties and named imports, and a union member is neither.
18. Is the order of the import statements the byte order of their specifiers? Today statements from packages come before statements from relative modules, by the derived `Ord` of `ImportedModule` (`crates/typescript_artifacts/src/imports.rs:237`), and each group is in byte order. In byte order of the whole specifier, `'../../../President/record_plans/1effb0eaeb4fe834'` and `'./output_type'` come before `'@isograph/runtime'`, because `.` is before `@`, and a package whose name starts with a letter comes after both. The options are (a) today's order, and (b) byte order of the specifier, which moves the two package statements below the relative ones in every generated file that has both. The order of the statements is the order in which JavaScript loads the modules, and under both options it is a function of the specifiers and not of source order. This doc holds (a), because "packages first" is the convention that the repo's own Prettier plugin applies to hand-written files.
19. What happens to two named imports with one local name? Today the second replaces the first in `Bindings.named` and nothing reports it, and the generated file then imports one of the two exports under the shared name. The local names are `<E>__<f>__resolver`, `<E>__entity`, `<E>__<f>__output_type`, `<E>__<f>__constructed_field` and `<E>__<f>__param`, and two keys give one name when `__` occurs in an entity name or a field name, as `field A.b__c` and `field A__b.c` do. The options are (a) today's behavior, (b) a `Diagnostic` from `statements` when an insert finds another imported name under the local name, and (c) a validation error for a name that contains `__`. Options (b) and (c) are each their own change, and (c) also covers the same collision between two artifact types and between two record plan aliases. This doc holds (a) for this change and proposes (c) as its own change.
