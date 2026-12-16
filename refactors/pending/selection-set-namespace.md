# What a generated file sorts, what it writes in a fixed order, and the `Vec`s that still need a decision

The requirements, in the owner's words:

- "nothing should be in source order but rather alphabetic", "in generated files everything should be as if sorted", "auto format should not change order in iso literal".
- "Yes, we should use BTreeSet pretty much everywhere, or BTreeMap."
- "byte is fine", about which order "sorted" means.
- On seeing the generated files of PR 1138: "I don't want the fields in an object to be sorted alphabetically. I want the `kind` field to always come first."
- "I don't give a shit about sorting the properties on literals. This is literally just to make the generated files change as little as possible when you reorder stuff randomly."

The base is `i2` at `3698b2ee6`. Every `// from` path and every `path:line` below is at that commit, unless the text says "after".

## The rule

Every sorting rule has one purpose: a generated file does not change when a person reorders the contents of an iso literal, or moves a literal within a file or to another file.

- What the compiler derives from the contents of iso literals is written in sorted order, and the value that holds it is a `BTreeMap` or a `BTreeSet`. That covers which selections a selection set has, which fields and entities a project declares, and which imports those imply. The order is byte order.
- What has a shape that the printer's code fixes is written in the order that the code gives it, and the value that holds it is a list. A discriminant property named `kind` is the first property of its object.

The outcome of question 13 of the first version of this doc follows from the rule. The specifiers of a named import and the members of the object type of a selection set come from literals, and each is a map. The properties of every object literal that the printer builds are a fixed shape, and they are a list in the order of the printer's code. PR 1138 made them a map, which wrote the properties of a step in byte order with `kind` in the fourth position. This doc reverses that part of PR 1138.

## What has landed

- PR 1136 (`ad09d964c`) made `ReaderSelectionSet` a `BTreeMap<SelectionName, ReaderSelection>` keyed by alias, removed the `alias` field of `ReaderSelection`, added `DuplicateAliasError`, and changed the "SelectionSet" paragraph of `mental-model.md`.
- PR 1137 (`6b033babe`) converted the seven class (b) `Vec`s that needed no decision: the results of `source_file_paths`, `editor_buffer_paths_of_client`, `entrypoint_keys`, `declared_field_keys` and `declared_entity_names` are `BTreeSet`s, `PlanSelectionSet` holds a `BTreeMap<SelectionName, ValueIndex>`, `ArtifactChanges.writes` is a `BTreeMap` and `ArtifactChanges.deletes` is a `BTreeSet`, and `References.references` is a `BTreeMap` from path to ranges.
- PR 1138 (`647000009`) made `ImportClause::Named` a `BTreeMap<String, String>` from local name to imported name, `TypeScriptType::Object` a `BTreeMap<String, TypeScriptType>` and `Expression::Object` a `BTreeMap<String, Expression>`. `ImportSpecifier` became private to `imports.rs`. The first two stay. The third is what this doc reverses.
- `refactors/pending/sorted-selection-sets.md` moved to `refactors/past` (`c53124f97`).

## What the user writes and sees

The user writes nothing new. No iso literal changes, and the formatter keeps the order in which a literal is written.

The user sees the properties of a step in the order `kind`, `field`, `args`, `data`, `selectedWithoutSelectionSet`, `nested`, and the properties of a record plan in the order `steps`, `selectionSets`. Those are the orders that the files had before PR 1138.

Before:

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

After:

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

The fourteen files that PR 1138 changed, the four `execution_plan.ts` files and the ten files under `record_plans/`, return to the bytes that they had at the parent of PR 1138 (`0ae50488c`). No other generated file changes.

## Upstream

- Upstream writes an object literal of a generated file as text, with its properties in a fixed order that the Rust code gives and with `kind` first (`../isograph/crates/artifact_content/src/reader_ast.rs:337`, `../isograph/crates/artifact_content/src/normalization_ast_text.rs:38`). After this change i2 does the same.
- Upstream writes the members of a parameter type in the order in which the literal writes its selections (`../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:39`). i2 deviates: the members are in the order of the aliases, so that reordering a literal changes no file.
- Upstream writes one import statement for each artifact that a file imports, in the order of a `BTreeSet` of the fields (`../isograph/crates/artifact_content/src/import_statements.rs:23`). i2 does the same with `ModuleImports`.

## What each printed construct is

Each line names a construct of `crates/typescript_artifacts/src`, says which half of the rule it falls under, and says whether its type enforces that.

Object literals, `Expression::Object` (`module.rs:147`). The printer builds four, and the properties of all four are fixed by the printer.

- A step (`execution_plan.rs:171`) has `kind`, `field`, `args`, `data`, and a step of a field with `to` adds `selectedWithoutSelectionSet` and `nested`. It is fixed by the printer and is an ordered list with `kind` first. Today the type is a map, which writes `args`, `data`, `field`, `kind`, `nested`, `selectedWithoutSelectionSet`. After this change the type is a list, and the list is the order of the file. The type does not enforce that `kind` is first. A test asserts it, and open question 21 gives the option that enforces it.
- A record plan (`execution_plan.rs:250`) has `steps` and `selectionSets`. It is fixed by the printer and is an ordered list. It has no `kind`.
- A selection of a plan's selection set (`execution_plan.rs:204`) has `alias` and `valueIndex`. It is fixed by the printer and is an ordered list. It has no `kind`.
- The object of variables that an entrypoint passes (`entrypoint.rs:68`) is empty. It is fixed by the printer.

No object literal has a set of properties that comes from a literal.

Arrays, `Expression::Array` (`module.rs:145`). An array is a list, and the runtime reads each by position.

- The steps of a plan (`execution_plan.rs:143`) come from literals. Their order is the planner's: a field's step comes after the steps of the fields that it reads, and the planner walks each selection set in the order of its map, which `the_steps_of_a_record_are_in_the_order_in_which_its_fields_are_first_read` asserts. Reordering a literal does not change it. `ExecutionPlan` is a `Vec`, class (a) in the audit.
- The selections of a plan's selection set (`execution_plan.rs:198`) come from literals and are sorted by a map. `PlanSelectionSet` is a `BTreeMap<SelectionName, ValueIndex>`, so the type enforces it.
- The selection sets of a record plan (`execution_plan.rs:253`) come from literals. They are sorted, because `to_step` fills `RecordPlanKey.nested_selection_sets` from a `BTreeSet`. The type is a `Vec` and does not enforce it. That is open question 6.
- The `args` of a step (`execution_plan.rs:172`) is an empty array today. It is fixed by the printer.

Object types, `TypeScriptType::Object` (`module.rs:102`). The printer builds two, one of each kind, and one Rust type holds both.

- The parameter type of a field (`param_type.rs:58`) has `data`, `parameters` and `self`. It is fixed by the printer. It has no `kind`.
- The type of `data` (`param_type.rs:84`) has one member for each alias of a `ReaderSelectionSet`. It comes from literals and is sorted by a map, and the type enforces it.

The type is a `BTreeMap<String, TypeScriptType>` for both. For the fixed one, the order of the printer's code, `data`, `parameters`, `self`, is also byte order, so the map writes the members in the order that the code intends, and no generated file differs from what a list would give. This doc leaves the single map. The type splits into a list variant for fixed members and the map for members from literals on the day a fixed object type needs an order that is not byte order. Open question 20 gives the options.

Imports.

- The specifiers of a named import, `ImportClause::Named` (`module.rs:34`), come from literals: the fields that a literal selects decide which functions, types and entities a file imports. They are sorted by a map from local name to imported name, and the type enforces it.
- Default imports come from literals as well. `Bindings.defaults` is a `BTreeSet<String>` of local names (`imports.rs:276`), and each default import is its own statement.
- The import statements of a module, `TypeScriptModule.imports` (`module.rs:8`), come from literals. `ModuleImports` holds what a module imports as a `BTreeSet<ImportedName>` (`imports.rs:21`), and `ModuleImports::statements` (`imports.rs:173`) groups that set in a `BTreeMap<(ImportedModule, ImportKind), Bindings>` and writes the statements in the order of that map: statements from packages, then statements from relative modules, each group in byte order of the specifier, `import type` before `import`, and a default import before the named imports. Every module of the printer takes its statements from `statements`, so reordering a literal does not change them. The tree holds the result as a `Vec<Import>`, which does not enforce the order. JavaScript loads the imported modules in the order of the statements, so the list is class (a) in the audit.

Top-level items, `TypeScriptModule.items` (`module.rs:9`). The order of the statements of a file is data.

- `execution_plan.ts` and a record plan file have `let` and then the `export default` that assigns it (`execution_plan.rs:108`). `param_type.ts` and `entrypoint.ts` have one item, and `output_type.ts` has one or two (`output_type.rs:53`, `:58`). Each is fixed by the printer and is an ordered list.
- The overloads of `iso.ts` come from literals, one for each field literal, each entity literal and each entrypoint. `iso_module` collects them from three `BTreeSet`s and sorts the list with `overload_order` (`iso.rs:49`, `:66`, `:171`): a longer literal text comes before a text that is its prefix, and otherwise the texts are in byte order. The texts are distinct, so the order is a function of the three sets, and reordering a literal does not change it. The type is a `Vec` and does not enforce it. TypeScript tries the overloads in order, so the order is not byte order alone, and a map keyed by the text would write the wrong order. The implementation that throws comes last and is fixed by the printer.

Union and intersection members, `TypeScriptType::Union` and `TypeScriptType::Intersection` (`module.rs:100`, `:98`). `T | null` (`execution_plan.rs:116`) and `T & MatchesWhitespaceAndString<'...', T>` (`iso.rs:109`) are each fixed by the printer and are ordered lists.

Type parameters, parameters, arguments and the segments of a dotted name are positional lists that the printer fixes.

One sentence for the positional-arguments work: the entries of an object that a user writes as an argument value come from a literal and are sorted by key, which the owner decided separately and `refactors/pending/positional-arguments.md` holds, while the wrapper around them, `{ kind: 'Object', value: [...] }` in the runtime's `ArgumentValue` (`libs/isograph-runtime/src/executionPlan.ts:112`), is a fixed shape with `kind` first.

## The properties of an object literal are a list

`Expression::Object` holds a `Vec<ObjectProperty>` again, and `ObjectProperty` returns. Both are what they were before PR 1138, except for the comment on the variant, which states the order.

Before:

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
    Object(BTreeMap<String, Expression>),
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

After:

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
    /// `{ <name>: <value>, ... }`. The properties print in the order of the
    /// list, and a property named `kind` is the first of the list.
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

`module.rs` still imports `std::collections::BTreeMap`, for `ImportClause::Named` and `TypeScriptType::Object`.

### The printer

`swc::print` writes the properties in the order of the list.

Before:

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

After:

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

### Every place that builds an object literal

There are four, in two files. After this change `entrypoint.rs` and `execution_plan.rs` are byte for byte what they were at the parent of PR 1138. In each place the order of the Rust code is the order of the file.

1. The object of variables that an entrypoint passes. `entrypoint.rs` no longer imports `std::collections::BTreeMap`.

Before:

```rust
// from crates/typescript_artifacts/src/entrypoint.rs
            args: vec![
                plan,
                Expression::Object(BTreeMap::new()),
                Expression::Identifier(RECORD.to_owned()),
            ],
```

After:

```rust
// from crates/typescript_artifacts/src/entrypoint.rs
            args: vec![
                plan,
                Expression::Object(Vec::new()),
                Expression::Identifier(RECORD.to_owned()),
            ],
```

2. A step, and the two properties that a step of a field with `to` adds. `kind` is the first element of `common`. `property` returns an `ObjectProperty`. `execution_plan.rs` imports `ObjectProperty` and no longer imports `std::collections::BTreeMap`.

Before:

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

After:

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

3. A selection of a plan's selection set. The generated text does not change, because `alias`, `valueIndex` is both the order of the code and byte order.

Before:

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

After:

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

4. A record plan.

Before:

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

After:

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

### What does not change

`ImportClause::Named`, `ImportSpecifier`, `Bindings`, `ModuleImports::statements`, `TypeScriptType::Object`, `param_type.rs` and the two printer arms for imports and object types stay as PR 1138 left them.

Nothing reads the order of the properties of a generated object. The runtime reads each property by name (`libs/isograph-runtime/src/executionPlan.ts:239` to `:346`), and the Babel and swc transforms open no generated file. The order is for the person who reads the file.

## The audit

The scope is every `Vec<...>` that is a struct field, an enum payload, a type alias, the return type of a memo or the return type of a `pub` function, in the production code of `crates/isograph_compiler`, `crates/typescript_artifacts`, `crates/isograph_cli`, `crates/isograph_lsp` and `crates/isograph_extract_typescript`. Locals, parameters, `&mut Vec` out-parameters, private functions, test modules, `test_profile.rs` and the parser crates are outside the scope. `entered: &mut Vec<SelectableKey>` in `insert_selection` and `insert_selection_set` (`execution_plan.rs:121`, `:242`) is an out-parameter, and its order is the path that the error message prints.

Each `Vec` has one of four classes.

- (a) The order is data. Something reads the order.
- (b) It is a set or a map. Its elements are unique by construction or by a key, and it is already sorted, or nothing reads its order. PR 1137 converted the seven that needed no decision, and PR 1138 converted `ImportClause::Named` and `TypeScriptType::Object` in `module.rs`.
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
- `crates/typescript_artifacts/src/module.rs:8` and `:9`, `TypeScriptModule.imports` and `TypeScriptModule.items`, are (a). They are the statements of a TypeScript file in the order in which `swc::print` writes them. "What each printed construct is" above says where each order comes from.
- `crates/typescript_artifacts/src/module.rs:79`, `:80`, `:121`, `:128`, `:129`, `:145`, `:173` and `:178` are (a). They are `FunctionSignature.type_params`, `FunctionSignature.params`, `TypeReference.args`, `TypeofQuery.rest`, `TypeofQuery.args`, `Expression::Array`, `CallExpression.args` and `ArrowFunction.params`. Each is a positional list of TypeScript syntax: parameters, type arguments, the segments of a dotted name, the elements of an array.
- `Expression::Object(Vec<ObjectProperty>)`, after the change of this doc, is (a). The list is the order in which the printer's code writes the properties of a fixed shape.
- `crates/typescript_artifacts/src/module.rs:98` and `:100`, `TypeScriptType::Intersection` and `TypeScriptType::Union`, are (a). The printer writes the members in order, and each is built with a fixed order (`T | null`).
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

1. `Expression::Object` holds a `Vec<ObjectProperty>`, and `ObjectProperty` exists. Today it holds a `BTreeMap<String, Expression>`.
2. An object literal with two properties under one name is a value of the tree again. No place builds one.
3. The properties of a step are generated in the order `kind`, `field`, `args`, `data`, `selectedWithoutSelectionSet`, `nested`. Today the order is `args`, `data`, `field`, `kind`, `nested`, `selectedWithoutSelectionSet`.
4. The properties of a record plan are generated in the order `steps`, `selectionSets`. Today the order is `selectionSets`, `steps`.

The change does not alter any file name, `param_type.ts`, `output_type.ts`, `entrypoint.ts`, `iso.ts`, any import, the order of any array, the runtime or the two transforms.

## Tests

All are in `crates/typescript_artifacts/tests/generate_artifacts.rs`.

- `kind_is_the_first_property_of_a_step` is new. For `field Query.a` with `entrypoint Query.a`, the plan without whitespace contains `[{kind:'ConstructOpaqueField',`.
- `the_properties_of_a_step_are_in_byte_order_of_their_names` and `the_properties_of_a_record_plan_are_in_byte_order_of_their_names` are deleted. Each asserted the byte order of the properties of an object literal.
- `an_entrypoint_passes_an_empty_object_of_variables`, `the_members_of_an_object_type_are_in_byte_order_of_their_names`, `a_selection_set_with_one_selection_is_an_object_type_with_one_member`, `a_named_import_whose_imported_name_is_its_local_name_has_no_as` and `specifiers_keep_byte_order_by_local_name` do not change and pass.

## Docs this doc amends

These docs are idle, and each is updated when work on it starts.

- `refactors/pending/execution-plan-generation/05-typescript-artifacts.md`, `10-artifact-memos.md` and `04-execution-plan-model.md`, `refactors/pending/execution-plan-arguments.md` and `refactors/pending/execution-plan-runtime-types.md` write `ImportSpecifier` or `ReadonlyProperty` as they were before PR 1138.
- `refactors/pending/execution-plan-arguments.md`, `refactors/pending/execution-plan-generation/04-execution-plan-model.md`, `10-artifact-memos.md` and `refactors/pending/language/load-plan-generation.md` write `ReaderSelection` with an `alias` field, which PR 1136 removed.
- `refactors/pending/artifact-generation.md`, `refactors/pending/artifact-set-and-types.md`, `refactors/pending/watch-mode-fixture-tests.md` and `10-artifact-memos.md` write `ArtifactChanges` or the key memos with `Vec`s, which PR 1137 converted.

## Changes in order

1. The properties of an object literal are a list. `module.rs`, `swc.rs`, `entrypoint.rs` and `execution_plan.rs` change as "The properties of an object literal are a list" shows, one test is added and two are deleted, and the demo is regenerated. Fourteen generated files return to their bytes at `0ae50488c`.

## Open questions

The numbers are those of the first version of this doc. Questions 1 to 5, 15 and 16 were about changes that have landed. Question 13 is decided, and "The rule" states its outcome. The rule answers questions 17 and 18: the members of a union and the order of the import statements stay as they are, because reordering a literal changes neither. Questions 20 and 21 are new.

6. What is the type of `RecordPlanKey.nested_selection_sets`? A `BTreeSet<MemoRef<ReaderSelectionSet>>` does not compile, because `MemoRef` has `Hash` and `Eq` and no `Ord` (`crates/pico/src/memo_ref.rs:11`, `:31`). If pico gave `MemoRef` an `Ord`, it would compare `derived_node_id`, which `intern_ref` computes from the hash of the value (`crates/pico/src/database.rs:473`). The set would then be in the order of the hashes and not in the order of the selection sets, and `nested_record_plan` and `text_for_hash` read the key's order to write `selectionSets` and the file name. A change to pico is also a change on `main`. The options are (a) the `pub Vec` as it is, which `to_step` fills from the `BTreeSet<&ReaderSelectionSet>` of `ToSelected`, so it is sorted by value and has no duplicates by construction, (b) `BTreeSet<ReaderSelectionSet>` by value, which is ordered by value, lets `RecordPlanKey` derive `Ord`, and lets `text_for_hash` drop its `db` parameter, at the cost that every call of `nested_record_plan(db, client, key.clone())` clones and hashes every selection set of the key where today it copies `MemoRef`s, and (c) a private `Vec` with a constructor that sorts. The owner decided on 2026-12-15 that the key is plain data with `pub` fields and no methods, which excludes (c). This doc holds (a).
7. Is the result of `record_plan_keys` a set? It has no duplicates, and its order is the order in which the keys are first reached. That order reaches no file, because `ArtifactFiles::replace` keys the writes by path. `RecordPlanKey` has no `Ord`, for the reason in question 6. The options are (a) the `Vec` as it is, and (b) a `BTreeSet<RecordPlanKey>`, which needs option (b) of question 6. This doc holds (a), and it follows question 6.
8. Is `ReaderSelection.arguments` a set? It is the names of the arguments that the selection passes, in written order. Validation does not report an argument that is passed twice, so the names are not unique. No generated file reads the list, because the planner returns an error for a selection that passes arguments. `refactors/pending/positional-arguments.md` makes the field a list of values in declared position in its section 2, and the order of that list is data. The options are (a) to leave the field for that doc, and (b) a `BTreeSet<ArgumentName>` now, which drops a repeated name that nothing reports. This doc holds (a).
9. Is the result of `generate_artifacts` a map from path to text? `ArtifactFiles` already is one. The list can hold one path twice: `record_plan_file` names a record plan file by the first 8 bytes of a SHA-256, and nothing checks that two keys have two names. The options are (a) the `Vec<&(ArtifactPath, String)>` as it is, (b) `BTreeMap<&ArtifactPath, &String>`, in which a second file under one path replaces the first without an error, and (c) the map of (b) built with a check, so that two record plan keys with one file name are a `Diagnostic`. Option (c) changes the trait method `HostLanguage::generate_artifacts` and adds an error, and the artifacts are memos that return a pair. This doc holds (a), and proposes (c) as its own change.
10. Is the result of `selectables_for_entity` a map? It has one entry for each selectable name, in name order, and it is built from a `BTreeMap<SelectableName, Vec<Selectable>>`. Its one reader, completion, iterates it and reads the name from the value (`crates/isograph_lsp/src/completion.rs:133`). The options are (a) the `Vec` as it is, and (b) `BTreeMap<SelectableName, Result<Selectable, DuplicateSelectableError>>`, as `mental-model.md` writes `NamedEntity.selectables`. Under (b) the key repeats `Selectable.name`, and no reader looks a key up, so the key is a value that nothing reads. This doc holds (a) until a reader looks a selectable up in this result by name.
11. Is a `UnionWrapper` a set? In the model `A | null` and `null | A` are one type. `selectable_kind_of_declaration` takes the first entity that the type after `to` names (`crates/isograph_compiler/src/schema.rs:412`), so for `to A | B` the written order decides the target. `WrapperVariant` has no `Ord`. The options are (a) the `Vec` as it is, and (b) a `BTreeSet<WrapperVariant<T>>` with a derived `Ord`, which makes the target of `to B | A` the entity `A`. Option (b) changes which record plan a selection under such a field gets. This doc holds (a), and the question belongs to the design of a field that points at more than one entity.
12. Is `Scope` a map? It is a list of variable names and types, and `value_errors` and `argument_value_errors` take the first entry with a name. Validation does not report a variable that is declared twice. The options are (a) the `Vec` as it is, and (b) `BTreeMap<VariableName, Option<VariableType>>`, in which the last declaration of a name replaces the first. Option (b) changes which type a variable has when it is declared twice, with no error that reports the second declaration. This doc holds (a) until a variable declared twice is a validation error.
14. Does `generics_map` in `crates/resolve_position_macros` become a `BTreeMap<syn::Ident, syn::GenericArgument>`? `syn::Ident` implements `Ord`. Nothing iterates the map, so the change has no effect on the generated code. The options are (a) to leave it, because the owner's rule was stated for the compiler and the CLI, and (b) to convert it in its own change. This doc holds (a) and lists the map.
19. What happens to two named imports with one local name? Today the second replaces the first in `Bindings.named` and nothing reports it, and the generated file then imports one of the two exports under the shared name. The local names are `<E>__<f>__resolver`, `<E>__entity`, `<E>__<f>__output_type`, `<E>__<f>__constructed_field` and `<E>__<f>__param`, and two keys give one name when `__` occurs in an entity name or a field name, as `field A.b__c` and `field A__b.c` do. The options are (a) today's behavior, (b) a `Diagnostic` from `statements` when an insert finds another imported name under the local name, and (c) a validation error for a name that contains `__`. Options (b) and (c) are each their own change, and (c) also covers the same collision between two artifact types and between two record plan aliases. This doc holds (a) for this change and proposes (c) as its own change.
20. Does one type hold the two kinds of object type? `TypeScriptType::Object` is built with three fixed members in `param_type_module` and with the aliases of a selection set in `object_type`. The options are (a) the single `BTreeMap<String, TypeScriptType>` as it is, (b) two variants, a list of `ReadonlyProperty` for fixed members and the map for members from literals, and (c) the list for both, as before PR 1138. Under (c) the type does not enforce the order of the members that come from literals. Under (b) the tree gains a variant and the printer an arm, for a difference that no generated file shows, because `data`, `parameters`, `self` is both the order of the code and byte order. Under (a) the order of the fixed members is decided by the map, so a fixed member that is added later lands in byte order and not where the code writes it. This doc holds (a), and it holds (b) from the day a fixed object type needs an order that is not byte order.
21. Does the type enforce that `kind` is the first property? `Expression::Object(Vec<ObjectProperty>)` admits a list with `kind` in any position. One place builds an object with a `kind`, `step_expression`, and `kind_is_the_first_property_of_a_step` asserts its position. The options are (a) the list as it is, with the test, and (b) a second node for an object with a discriminant, which holds the value of `kind` in a field of its own and the other properties in a list, so that the printer writes `kind` first by construction. Option (b) adds a node, a struct and a printer arm, and `step_expression` then builds that node. When the positional-arguments work prints `ArgumentValue`s, five more shapes have a `kind`, and (b) then covers six places. This doc holds (a) for this change, because the change returns the tree to what it was before PR 1138, and proposes (b) for the owner's decision.
