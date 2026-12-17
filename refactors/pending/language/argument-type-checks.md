# Argument type checks

A selection passes a value to each parameter of the field it selects. This doc defines the check that the value is acceptable for the parameter's type: a variable against a type, and each kind of literal against a type.

```text
// from a project's source file
field Query.Avatar(size: Int | Null, tags: Array<String>, by: ByName | ByEmail) {
  avatar(size, ["round", 3], by)
}

field Query.avatar(size: Int, tags: Array<String>, by: ByName) to Image
```

```text
// from crates/isograph_compiler/src/validation.rs, the three errors of the literal above
Mismatched type. Received size, with type Int | Null, expected Int. Int does not accept Null.
Expected input of type String, found an integer literal.
Mismatched type. Received by, with type ByName | ByEmail, expected ByName. ByName does not accept ByEmail.
```

The types are written in the syntax of [iso-type-annotations.md](iso-type-annotations.md). The examples write parameters and arguments without `$` and in position, as [positional-arguments.md](../../past/positional-arguments.md) decides. The snippets marked "from" are the code at `942c79c21`, where a parameter is `$size` and an argument is `size: $size`.

## Decided by the owner

- GraphQL is not a design constraint.
- An iso literal has no enum literal.
- Entities are not divided into input types and output types.
- A parameter has no default value, and a selection omits no argument.
- This check is separate from positional arguments and does not block them.

## Upstream

Upstream is `/Users/rbalicki/code/isograph` at `262ee53df`, and its paths are written `isograph/<path>:<line>`. Upstream checks every argument of every selection in `isograph/crates/isograph_schema/src/validate_argument_types.rs`. A line number without a path in this section is a line of that file.

- A variable. `value_satisfies_type` looks up the variable's type and calls `variable_type_satisfies_argument_type` (`:150-172`, `:54-125`). A non-null type is accepted by a nullable type. A scalar is accepted by a union that contains it. A union is accepted by a union when each of its variants is contained and the target is nullable or the supplied type is not. A list is accepted by a list when the item types are accepted. A list inside a union is compared by equality (`union_contains`, `:139-141`). The function returns `bool`. The error is "Mismatched type. Received ${name}, with type {type}, expected {expected}" (`:161`).
- An integer literal is accepted by `Int`, then by `Float`, then by `ID` (`:173-196`). A string literal is accepted by `String`, then by `ID` (`:203-217`). A boolean literal is accepted by `Boolean` (`:197-202`). Every other entity rejects the literal with "Expected input of type {expected}, found {actual} {description}" (`:490`). The entity of a literal is found by name (`isograph/crates/isograph_schema/src/isograph_schema.rs:11-15`).
- An enum literal is `todo!` (`:224-226`).
- `null` is accepted by a nullable type. The error is "Expected non null input of type {type}, found null" (`:227-240`).
- A list literal is accepted when each item is accepted by the same type that the list itself was checked against (`list_satisfies_type`, `:454-463`).
- An object literal is checked against the selectables of the entity: each key names a selectable, each value is accepted by that selectable's type, and no required selectable is missing (`:299-452`). Against a union, the object is accepted when some variant accepts it, and the error is "Item did not match any union variants" (`:256-285`).

## Today

`value_errors` (`crates/isograph_compiler/src/validation.rs:553`) follows upstream for a variable and for `null`. It reports nothing for the other literals.

```rust
// from crates/isograph_compiler/src/validation.rs
        NonConstantValue::List(list) => match expected {
            VariableType::NonNull(NonNullVariableType::List(item_type))
            | VariableType::Nullable(NonNullVariableType::List(item_type)) => {
                items_that_parsed(list.0.reference())
                    .flat_map(move |item| {
                        value_errors(scope, item.item.value.reference(), item_type)
                    })
                    .boxed()
            }
            VariableType::NonNull(NonNullVariableType::Named(_))
            | VariableType::Nullable(NonNullVariableType::Named(_)) => std::iter::empty().boxed(),
        },
        NonConstantValue::String(_)
        | NonConstantValue::Integer(_)
        | NonConstantValue::Boolean(_)
        | NonConstantValue::Object(_) => std::iter::empty().boxed(),
```

`refactors/pending/positional-arguments/04-positional-values.md` names three things that validation does not check after that change:

- A list literal that is passed to a parameter of a named type has no error.
- An object literal has no type error.
- A parameter whose type `variable_type` cannot represent has no type check at all.

This doc closes each of them with a rule that the section "The three gaps" names.

## The relation between two types

A type is a `Wrapper<EntityName>` (`crates/isograph_compiler/src/wrapper.rs:8`), which iso-type-annotations.md produces from a parameter's type. A type has variants. A variant is `Null`, a named entity, or `Array<T>` for a type `T`. A type that is not a union has one variant.

The supplied type is accepted by the expected type when every variant of the supplied type is accepted by some variant of the expected type. A variant accepts a variant in three cases:

- `Null` accepts `Null`.
- A named entity accepts the same named entity.
- `Array<E>` accepts `Array<S>` when `S` is accepted by `E`.

```rust
// from crates/isograph_compiler/src/wrapper.rs, after this change
/// A variant of a type, borrowed from the type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapperVariantRef<'a, T> {
    Inner(&'a T),
    List(&'a Wrapper<T>),
    Null,
}

impl<T> Wrapper<T> {
    /// A type that is not a union has one variant.
    pub fn variants(&self) -> impl Iterator<Item = WrapperVariantRef<'_, T>> {
        let (single, union) = match self {
            Wrapper::Inner(inner) => (WrapperVariantRef::Inner(inner).wrap_some(), None),
            Wrapper::List(item) => (WrapperVariantRef::List(item).wrap_some(), None),
            Wrapper::Union(union) => (None, union.wrap_some()),
        };
        single.into_iter().chain(
            union
                .into_iter()
                .flat_map(|union| union.0.iter())
                .map(|variant| match variant {
                    WrapperVariant::Inner(inner) => WrapperVariantRef::Inner(inner),
                    WrapperVariant::List(item) => WrapperVariantRef::List(item),
                    WrapperVariant::Null => WrapperVariantRef::Null,
                }),
        )
    }
}

impl<T: Clone> WrapperVariantRef<'_, T> {
    pub fn to_variant(self) -> WrapperVariant<T> {
        match self {
            WrapperVariantRef::Inner(inner) => WrapperVariant::Inner(inner.clone()),
            WrapperVariantRef::List(item) => WrapperVariant::List(item.clone().boxed()),
            WrapperVariantRef::Null => WrapperVariant::Null,
        }
    }
}

/// The first variant of `supplied` that no variant of `expected` accepts.
pub fn variant_not_accepted<'a>(
    supplied: &'a Wrapper<EntityName>,
    expected: &Wrapper<EntityName>,
) -> Option<WrapperVariantRef<'a, EntityName>> {
    supplied.variants().find(|supplied| {
        !expected
            .variants()
            .any(|expected| variant_accepts(expected, supplied.dereference()))
    })
}

fn variant_accepts(
    expected: WrapperVariantRef<'_, EntityName>,
    supplied: WrapperVariantRef<'_, EntityName>,
) -> bool {
    match (expected, supplied) {
        (WrapperVariantRef::Null, WrapperVariantRef::Null) => true,
        (WrapperVariantRef::Inner(expected), WrapperVariantRef::Inner(supplied)) => {
            expected == supplied
        }
        (WrapperVariantRef::List(expected), WrapperVariantRef::List(supplied)) => {
            variant_not_accepted(supplied, expected).is_none()
        }
        (
            WrapperVariantRef::Null | WrapperVariantRef::Inner(_) | WrapperVariantRef::List(_),
            WrapperVariantRef::Null | WrapperVariantRef::Inner(_) | WrapperVariantRef::List(_),
        ) => false,
    }
}
```

- `Wrapper` has two forms for a type with one variant, `Inner(T)` and `Union([Inner(T)])`. `variants` reads both the same way, so the relation does not depend on which form a type has.
- `variant_not_accepted` replaces `variable_type_satisfies` (`crates/isograph_compiler/src/validation.rs:532`), which is deleted with `VariableType`. It returns the variant so that the error can name it.
- The relation matches upstream's in every case that upstream's types can write, with one deviation. Upstream compares a list inside a union by equality, so upstream rejects `Array<Int>` for `Array<Int | Null> | Null`. This doc accepts it, because the generated type of `Array<T>` is `ReadonlyArray`, and a `ReadonlyArray<number>` is a `ReadonlyArray<number | null>`.

A prototype compiled the code above and printed these results. The prototype is not in the repository.

```text
// from crates/isograph_compiler/src/wrapper.rs, the output of a prototype of variant_not_accepted for a supplied type and an expected type
Int                 Int | Null          accepted
Int | Null          Int                 Null
Bar                 Bar | Baz           accepted
Bar | Baz           Baz | Bar | Null    accepted
Bar | Baz | Qux     Bar | Baz           Qux
Array<Int>          Array<Int | Null>   accepted
Array<Int | Null>   Array<Int>          Array<Int | Null>
Array<Int>          Array<Int> | Null   accepted
Null                Int | Null          accepted
Array<Path>         Path                Array<Path>
```

## The rule for each kind of value

`NonConstantValue` has seven variants (`crates/isograph_parser/src/arguments.rs:70`), and each has one rule.

- A variable. The variable's declared type is the supplied type, and the relation above decides. A variable that is not declared is reported by `untyped_value_errors` of positional-arguments change 04, and this check reports nothing for it. A variable whose declared type did not convert has no type, and this check reports nothing for it.
- `null`. The expected type accepts `null` when it has a `Null` variant.
- An integer literal. The expected type accepts it when it has a variant that is the entity `Int`, or a variant that is a named entity other than `Int`, `String` and `Boolean`.
- A string literal. The same rule holds with `String` in the place of `Int`.
- A boolean literal. The same rule holds with `Boolean` in the place of `Int`.
- An object literal. The expected type accepts it when it has a variant that is a named entity other than `Int`, `String` and `Boolean`. The values inside the object literal have no expected type. `untyped_value_errors` checks them for undeclared variables and repeated keys.
- A list literal. The expected type accepts it when it has a variant `Array<T>` and `T` accepts every item. An empty list literal is accepted by every `Array<T>`. A named entity does not accept a list literal.

A value is checked against a union by the same rules, because each rule asks for some variant. `Int`, `String` and `Boolean` are the entities of the three scalar literals by their names, as upstream finds them. A project declares them itself (`demos/construction/src/data-layer/entities.ts:26`), and the compiler does not read their backing types. A named entity other than those three accepts a scalar literal or an object literal without a check, because only its TypeScript backing type says which values it has, and the compiler does not read backing types (open question L1).

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
/// The entities that integer, string and boolean literals belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScalarLiteralEntity {
    Int,
    String,
    Boolean,
}

impl ScalarLiteralEntity {
    fn of(name: EntityName) -> Option<Self> {
        match name.lookup() {
            "Int" => ScalarLiteralEntity::Int.wrap_some(),
            "String" => ScalarLiteralEntity::String.wrap_some(),
            "Boolean" => ScalarLiteralEntity::Boolean.wrap_some(),
            _ => None,
        }
    }
}

/// A literal that a named entity can accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScalarOrObjectLiteral {
    Integer,
    String,
    Boolean,
    Object,
}

impl ScalarOrObjectLiteral {
    fn kind(self) -> LiteralKind {
        match self {
            ScalarOrObjectLiteral::Integer => LiteralKind::Integer,
            ScalarOrObjectLiteral::String => LiteralKind::String,
            ScalarOrObjectLiteral::Boolean => LiteralKind::Boolean,
            ScalarOrObjectLiteral::Object => LiteralKind::Object,
        }
    }
}

fn entity_accepts(name: EntityName, literal: ScalarOrObjectLiteral) -> bool {
    match (ScalarLiteralEntity::of(name), literal) {
        (None, _)
        | (Some(ScalarLiteralEntity::Int), ScalarOrObjectLiteral::Integer)
        | (Some(ScalarLiteralEntity::String), ScalarOrObjectLiteral::String)
        | (Some(ScalarLiteralEntity::Boolean), ScalarOrObjectLiteral::Boolean) => true,
        (
            Some(
                ScalarLiteralEntity::Int | ScalarLiteralEntity::String | ScalarLiteralEntity::Boolean,
            ),
            ScalarOrObjectLiteral::Integer
            | ScalarOrObjectLiteral::String
            | ScalarOrObjectLiteral::Boolean
            | ScalarOrObjectLiteral::Object,
        ) => false,
    }
}

fn literal_not_accepted<'a>(
    value: &'a WithSpan<NonConstantValue>,
    literal: LiteralKind,
    expected: &'a Wrapper<EntityName>,
) -> ValidationErrors<'a> {
    std::iter::once(
        ValidationError::LiteralNotAccepted(
            LiteralNotAccepted {
                literal,
                expected: expected.clone(),
            }
            .boxed(),
        )
        .with_span(value.location),
    )
    .boxed()
}

fn scalar_or_object_errors<'a>(
    value: &'a WithSpan<NonConstantValue>,
    literal: ScalarOrObjectLiteral,
    expected: &'a Wrapper<EntityName>,
) -> ValidationErrors<'a> {
    let accepted = expected.variants().any(|variant| match variant {
        WrapperVariantRef::Inner(name) => entity_accepts(name.dereference(), literal),
        WrapperVariantRef::List(_) | WrapperVariantRef::Null => false,
    });
    if accepted {
        std::iter::empty().boxed()
    } else {
        literal_not_accepted(value, literal.kind(), expected)
    }
}

fn list_item_errors<'a>(
    scope: &'a Scope,
    list: &'a ListLiteral,
    item_type: &'a Wrapper<EntityName>,
) -> ValidationErrors<'a> {
    items_that_parsed(list.0.reference())
        .flat_map(move |item| value_errors(scope, item.item.value.reference(), item_type))
        .boxed()
}

fn value_errors<'a>(
    scope: &'a Scope,
    value: &'a WithSpan<NonConstantValue>,
    expected: &'a Wrapper<EntityName>,
) -> ValidationErrors<'a> {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let name = variable.0.item.0.item.0;
            let supplied = scope
                .0
                .iter()
                .find(|(declared, _)| *declared == name)
                .and_then(|(_, variable_type)| variable_type.as_ref());
            supplied
                .and_then(|supplied| {
                    let not_accepted = variant_not_accepted(supplied, expected)?;
                    ValidationError::VariableTypeMismatch(
                        VariableTypeMismatch {
                            variable: name,
                            variable_type: supplied.clone(),
                            expected: expected.clone(),
                            not_accepted: not_accepted.to_variant(),
                        }
                        .boxed(),
                    )
                    .with_span(value.location)
                    .wrap_some()
                })
                .into_iter()
                .boxed()
        }
        NonConstantValue::Null(_) => {
            if expected
                .variants()
                .any(|variant| variant == WrapperVariantRef::Null)
            {
                std::iter::empty().boxed()
            } else {
                std::iter::once(
                    ValidationError::NullForNonNull(expected.clone().boxed())
                        .with_span(value.location),
                )
                .boxed()
            }
        }
        NonConstantValue::Integer(_) => {
            scalar_or_object_errors(value, ScalarOrObjectLiteral::Integer, expected)
        }
        NonConstantValue::String(_) => {
            scalar_or_object_errors(value, ScalarOrObjectLiteral::String, expected)
        }
        NonConstantValue::Boolean(_) => {
            scalar_or_object_errors(value, ScalarOrObjectLiteral::Boolean, expected)
        }
        NonConstantValue::Object(_) => {
            scalar_or_object_errors(value, ScalarOrObjectLiteral::Object, expected)
        }
        NonConstantValue::List(list) => {
            let mut item_types = expected.variants().filter_map(|variant| match variant {
                WrapperVariantRef::List(item_type) => item_type.wrap_some(),
                WrapperVariantRef::Inner(_) | WrapperVariantRef::Null => None,
            });
            match (item_types.next(), item_types.next()) {
                (None, _) => literal_not_accepted(value, LiteralKind::List, expected),
                (Some(item_type), None) => list_item_errors(scope, list, item_type),
                (Some(first), Some(second)) => {
                    let accepted = [first, second]
                        .into_iter()
                        .chain(item_types)
                        .any(|item_type| list_item_errors(scope, list, item_type).next().is_none());
                    if accepted {
                        std::iter::empty().boxed()
                    } else {
                        literal_not_accepted(value, LiteralKind::List, expected)
                    }
                }
            }
        }
    }
}
```

- The signature of `value_errors` changes in one place: `expected` is `&Wrapper<EntityName>`. Its caller stays `argument_value_errors`, which passes the type of the parameter at the argument's position.
- A list literal against a type with one `Array` variant reports each item's own error at the item. Against a type with several `Array` variants it reports nothing when some variant accepts every item, and one error at the list otherwise, because no single variant is the one that the items were meant for.
- `variable.0.item.0.item.0` is the variable's name at `942c79c21`. Positional-arguments change 03 changes that path, and this function follows it.
- The prototype compiled this code against the new AST and ran the cases of the section "What the user sees".

## The three gaps

- A list literal passed to a parameter of a named type. The rule "a named entity does not accept a list literal" reports `LiteralNotAccepted` at the list. This deviates from upstream, which checks each item against the list's own type and therefore accepts `[1]` for a parameter of type `Int`. The reason is that `Array<T>` is the type of a list, and the item check needs `T`.
- An object literal. The rule "an object literal is accepted by a named entity other than `Int`, `String` and `Boolean`" reports `LiteralNotAccepted` for `Int`, `String`, `Boolean`, `Null` and `Array<T>`. The entries are not typed (open question L3).
- A type that `variable_type` cannot represent. `Wrapper<EntityName>` represents every type that the grammar writes, so every parameter whose type converts has the full check. A type that does not convert, such as `Array<Int, String>`, is reported at the declaration as `ValidationError::TypeAnnotation`, and an argument for that parameter has the untyped check only.

## Where the check runs

- The check is the function `value_errors`. `argument_value_errors` calls it for each argument of a selection, `validate_selection` calls that for each selection, and the memo `iso_literal_validation_errors_in_file` (`crates/isograph_compiler/src/validation.rs:129`) calls that for each literal of a file.
- The readers are the two readers of `compiler_errors_in_file` (`crates/isograph_compiler/src/compiler_errors.rs:28`): the editor's diagnostics (`crates/isograph_lsp/src/file_diagnostics.rs:17`) and `compile` (`crates/isograph_cli/src/compile.rs:134`).
- The planner does not call it and does not depend on it. A literal with a type error still has a plan, a hover and semantic tokens. The parser does not call it.
- The check reads the declaration of the selected field through `field_declaration`, as `validate_selection` does today. A change to that declaration re-invokes the validation of each file that selects the field.

## Errors

```rust
// from crates/isograph_compiler/src/validation.rs
    #[error(
        "Mismatched type. Received ${}, with type {}, expected {}.",
        .0.variable,
        print_variable_type(.0.variable_type.reference()),
        print_variable_type(.0.expected.reference())
    )]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    #[error("Expected non null input of type {}, found null", print_variable_type(.0))]
    NullForNonNull(Box<VariableType>),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
    #[error(
        "Mismatched type. Received {}, with type {}, expected {}. {} does not accept {}.",
        .0.variable,
        printed_type(.0.variable_type.reference()),
        printed_type(.0.expected.reference()),
        printed_type(.0.expected.reference()),
        printed_variant(.0.not_accepted.reference())
    )]
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    #[error("Expected non null input of type {}, found null", printed_type(.0))]
    NullForNonNull(Box<Wrapper<EntityName>>),
    #[error(
        "Expected input of type {}, found {}.",
        printed_type(.0.expected.reference()),
        .0.literal
    )]
    LiteralNotAccepted(Box<LiteralNotAccepted>),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after this change
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableTypeMismatch {
    pub variable: VariableName,
    pub variable_type: Wrapper<EntityName>,
    pub expected: Wrapper<EntityName>,
    /// The first variant of `variable_type` that `expected` does not accept.
    pub not_accepted: WrapperVariant<EntityName>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiteralNotAccepted {
    pub literal: LiteralKind,
    pub expected: Wrapper<EntityName>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum LiteralKind {
    #[strum(to_string = "an integer literal")]
    Integer,
    #[strum(to_string = "a string literal")]
    String,
    #[strum(to_string = "a boolean literal")]
    Boolean,
    #[strum(to_string = "an object literal")]
    Object,
    #[strum(to_string = "a list literal")]
    List,
}
```

- `printed_type` and `printed_variant` return a `String`. Each creates a `String` and calls `print_type` or `print_variant` of iso-type-annotations.md, as `print_variable_type` returns a `String` today.
- The span of `VariableTypeMismatch` is the variable. The span of `NullForNonNull` is the `null`. The span of `LiteralNotAccepted` is the whole literal, including the brackets of a list or an object.
- The texts of `VariableTypeMismatch` and `NullForNonNull` are upstream's, with one added sentence in the first. The text of `LiteralNotAccepted` has the form of upstream's "Expected input of type {expected}, found {actual} {description}".
- Positional-arguments change 03 removes `$` from the text of `VariableTypeMismatch`. The text above is the text after that change.

## What the user sees

The editor shows each error as a diagnostic at the error's span, and `isograph compile` reports it with the other compiler errors of the project (`project_errors`, `crates/isograph_cli/src/compile.rs:127`). The prototype reported these errors at these spans. Each row is the expected type, the value, and the error. `a` is a parameter of the declaration that contains the selection.

```text
// from crates/isograph_compiler/src/validation.rs, the errors of a prototype of value_errors
Int                         a, where a: Int | Null          Mismatched type. Received a, with type Int | Null, expected Int. Int does not accept Null.
Bar | Baz                   a, where a: Bar | Baz | Qux     Mismatched type. Received a, with type Bar | Baz | Qux, expected Bar | Baz. Bar | Baz does not accept Qux.
Bar | Baz                   a, where a: Bar                 no error
Array<Int>                  a, where a: Array<Int | Null>   Mismatched type. Received a, with type Array<Int | Null>, expected Array<Int>. Array<Int> does not accept Array<Int | Null>.
Int                         null                            Expected non null input of type Int, found null
Int | Null                  null                            no error
Int                         "three"                         Expected input of type Int, found a string literal.
Int | String                "three"                         no error
Mode                        "compact"                       no error
Boolean | Null              3                               Expected input of type Boolean | Null, found an integer literal.
Path                        [1]                             Expected input of type Path, found a list literal.
Array<Int>                  [1, "two", a, null]             at "two": Expected input of type Int, found a string literal. At null: Expected non null input of type Int, found null
Array<Int> | Array<String>  ["a", "b"]                      no error
Array<Int> | Array<String>  [true]                          Expected input of type Array<Int> | Array<String>, found a list literal.
Props                       { size: a }                     no error
Int                         { size: a }                     Expected input of type Int, found an object literal.
Array<Props> | Null         { size: a }                     Expected input of type Array<Props> | Null, found an object literal.
Path                        [a], where a: Path              Expected input of type Path, found a list literal.
Array<Int>                  []                              no error
```

The prototype printed the same errors with an earlier wording of `NullForNonNull` and `LiteralNotAccepted`. The wording above is the wording of the section "Errors".

## Narrowing inside a test

iso-type-annotations.md adds the test `if ByName(by) { } else { }`. Inside each block the type of the tested variable is narrower, and this check reads the narrower type.

```rust
// from crates/isograph_compiler/src/validation.rs, after the test of iso-type-annotations.md exists
/// The block of a test that a selection is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TestBranch {
    Holds,
    DoesNotHold,
}

/// The variants of `type_` that a test of `tested` selects in `branch`.
fn narrowed(
    type_: &Wrapper<EntityName>,
    tested: TypeName,
    branch: TestBranch,
) -> Wrapper<EntityName>
```

- A test of `Null` selects the `Null` variant. A test of `Array` selects every `Array<T>` variant. A test of an entity selects the variant of that entity.
- `Holds` keeps the selected variants, and `DoesNotHold` keeps the others. The result is a `Wrapper::Union` of the kept variants, which may be empty. An empty union is the type of a variable in a block that never runs, and every expected type accepts it, because it has no variant that could be refused.
- The validation of a block builds a `Scope` in which the tested variable has the narrowed type, and validates the block's selections with that `Scope`.
- This section ships with the test. It was not compiled.

## Relation to validation.md

`refactors/pending/validation.md` was written against a `NetworkProtocol` trait and a GraphQL schema, which the code no longer has. This doc replaces its section 10, "Argument value types", and its section 13, "List arguments". Each of the two sections is replaced by one line that points here. Its other sections are not edited.

## The subset under today's syntax

Before iso-type-annotations.md's change lands, a parameter's type is a `VariableType`. The rules for `null`, for the three scalar literals, for an object literal and for a list literal can be written against `VariableType`: `NonNull(Named(e))` has the one variant `e`, `Nullable(x)` adds the variant `Null`, and `List(t)` is the variant `Array<t>`. The rules for a union with two named variants cannot be exercised, because today's grammar writes none. This doc holds that the literal rules land after the switch, so that they are written once. Landing them before the switch costs a second version of `value_errors`.

## Each property this design alters

- `VariableType` is replaced by `Wrapper<EntityName>` in `Scope`, in `VariableTypeMismatch` and in `NullForNonNull`.
- `variable_type_satisfies` returns `bool`. Its replacement returns the variant that is not accepted.
- A list inside a union is accepted covariantly. Upstream and today's code have no such case to compare by equality, because today's grammar writes no union of two lists.
- A string, integer or boolean literal has an error when the expected type has no variant that accepts it. Today it has none.
- An object literal has an error against `Int`, `String`, `Boolean`, `Null` and `Array<T>`. Today it has none.
- A list literal has an error against a named entity. Today it has none.
- The names `Int`, `String` and `Boolean` have a meaning to the compiler. Today no entity name has.
- The text of `VariableTypeMismatch` gains a sentence.

## Open questions

Each question states upstream's behavior, the options, the costs and the held option.

- L1 asks which entities accept a scalar literal. Upstream accepts an integer literal for `Int`, `Float` and `ID`, a string literal for `String` and `ID`, and a boolean literal for `Boolean`, by name, and rejects a literal for every other entity. Upstream has enum literals for an entity whose values are a fixed set of names, and i2 has none. The options are these: (a) `Int`, `String` and `Boolean` accept their own literal, and every other named entity accepts every scalar literal without a check; (b) upstream's rule without `Float` and `ID`, so that no other entity accepts a scalar literal; (c) an entity's declaration states which literals it accepts, with a directive; (d) no check, as today. The cost of (a) is this: `Card(3)` for a parameter of type `Mode` has no error from the compiler. The cost of (b) is this: an entity whose backing type is `'compact' | 'full'` cannot receive a literal at all, so its parameter must be declared `String`, and the field's function receives `string`. The cost of (c) is this: a directive that restates part of the backing type, which can contradict it. The cost of (d) is this: `Avatar("large")` for a parameter of type `Int` has no error. This doc holds (a). The deviation from upstream follows from the removal of enum literals.
- L2 asks whether `tsc` checks a literal against the backing type. Upstream has no such check. The options are these: (a) the compiler's check is the only check; (b) the generated plan types each selection's arguments as the selected field's tuple of parameter types, so that `tsc` reports `Card(3)` for a `Mode` backed by a string union, and reports a wrong key of an object literal. The cost of (b) is this: the error appears in a generated file and not at the literal, as the error of `CheckedConstructedField` does (`libs/isograph-runtime/src/isoTypes.ts:65`), and the editor's diagnostics from the compiler do not show it. (b) adds errors only where (a) reports none, so it can be added later without a change to this doc's rules. This doc holds (a).
- L3 asks what types the entries of an object literal. Upstream checks each key against the selectables of the entity. The options are these: (a) an object literal is accepted by a named entity and its entries are not typed; (b) upstream's check against the entity's declared fields; (c) an object literal is rejected for every type. The cost of (a) is this: a misspelled key has no error from the compiler. The cost of (b) is this: it is wrong in i2. A selectable is a function on an entity, and it is not a property of the entity's backing value, so the declared fields say nothing about the keys of a value. The cost of (c) is this: positional-arguments.md's form of named arguments through one object literal stops working. This doc holds (a).
- L4 concerns a list literal against a named entity. Upstream checks each item against the type that the list was checked against. The options are these: (a) an error; (b) accepted without a check, as a scalar literal is under L1. The cost of (a) is this: an entity whose backing type is an array cannot receive a list literal, so its parameter must be declared `Array<T>`. The cost of (b) is this: `Tree([path])` inside `Tree(path: Path)` type-checks, and the rules for a list and for a scalar are then the same. Under (a) the two rules differ, and the reason is that the grammar can write the type of a list and cannot write the type of a string union. This doc holds (a).
- L5 concerns a list inside a union. Upstream compares by equality. The options are these: (a) covariant; (b) equality. The cost of (b) is this: `Array<Int>` is refused for `Array<Int | Null> | Null` and accepted for `Array<Int | Null>`. This doc holds (a).
- L6 concerns the return type of the relation. Upstream returns `bool`. The options are these: (a) `Option<WrapperVariantRef>`, the variant that is not accepted; (b) `bool`. The cost of (a) is this: one more type, `WrapperVariantRef`. This doc holds (a), because the error then names the variant.
- L7 concerns a list literal against several `Array` variants. Upstream has no such type. The options are these: (a) one error at the list when no variant accepts every item; (b) the item errors against the first `Array` variant. The cost of (a) is this: the error does not say which item failed. The cost of (b) is this: the error names a variant that the items may not have been meant for. This doc holds (a).

## Constructs that AGENTS.md asks to be raised

- This doc introduces two private functions that return `bool`: `variant_accepts` and `entity_accepts`. Each is the predicate of one `Iterator::any` call. The two cases of each are "accepts" and "does not accept". An enum in their place would be compared with one of its variants at the only call site.
- This doc introduces no `panic!`, `unwrap`, `expect` or `unreachable!`.
- This doc introduces no `Arc`, `Rc`, `Mutex`, `Cell`, `static` or atomic.
- This doc introduces no trait.
- This doc introduces no `Option` that is always `Some` and no `Result` that is always `Ok`.

## Changes, in order

### 1. The relation over `Wrapper`

- This change is part of change 2 of iso-type-annotations.md, because the new grammar writes types that `VariableType` cannot represent. It adds `WrapperVariantRef`, `Wrapper::variants`, `variant_not_accepted` and `variant_accepts`, changes the payloads and texts of `VariableTypeMismatch` and `NullForNonNull`, and deletes `variable_type_satisfies`.
- The tests cover each row of the relation's prototype output, and the degenerate cases of a type accepted by itself, `Null` against `Null`, and a union of one variant against the same type that is not a union.
- The verification is `cargo test -p isograph_compiler -p isograph_lsp` and `cargo clippy --workspace --all-targets -- -D warnings`.

### 2. The literal rules

- This change adds `LiteralNotAccepted`, `LiteralKind`, `ScalarLiteralEntity`, `ScalarOrObjectLiteral`, `entity_accepts`, `scalar_or_object_errors`, `list_item_errors` and `literal_not_accepted`, and the arms of `value_errors` for the five literals.
- It lands after change 1 and after positional-arguments change 04.
- The user sees the errors of the section "What the user sees".
- The tests cover one case for each row of that section, and the degenerate cases of an empty list literal, an empty object literal, and a list literal that contains a list literal.
- The verification is `cargo test -p isograph_compiler -p isograph_lsp -p isograph_cli` and `cargo clippy --workspace --all-targets -- -D warnings`.

### 3. Narrowing

- This change adds `TestBranch` and `narrowed`, and it is part of change 3 of iso-type-annotations.md.
- The verification is `cargo test --workspace`.
