# Iso types

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid.

The type system lives in the crate `crates/iso_types`, which depends only on `prelude`. [#1203](https://github.com/isographlabs/isograph/pull/1203) declares its public API and states the intended behavior as failing unit tests written as source text. Once the crate is implemented, it is brought into Isograph incrementally.

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Tokens

The tokenizer adds `<` and `>`, which are matched brackets like `(`, `{` and `[`, and `|` and `=`.

Integer and float literals already exist in the iso tokenizer: `IntegerLiteral` and `FloatLiteral` in `crates/isograph_parser/src/token_kind.rs`, with GraphQL's number grammar. A number is signed, has no leading zero, and a float has a fraction, an exponent or both (`1.5`, `-0.25`, `1e10`, `1.5e-3`).

A separator is a comma, a line break, or a comma together with line breaks, as everywhere else in an iso literal. A trailing separator is allowed and a leading one is not.

## Types

```ebnf
type = name , [ "<" , type , { separator , type } , ">" ] ;
```

The built-in types:
- `String` and `Boolean`
- `I8`, `I16`, `I32`, `I64`, `I128`, `U8`, `U16`, `U32`, `U64` and `U128`. There is no `Int`, `isize` or `usize`, because a type's name fixes its width on every platform.
- `F32` and `F64`
- `Array<T>`
- the enums `Option<T>` and `Result<T, E>`, which are predefined and otherwise ordinary (see Declarations)

There are no inline unions, inline object types, literal types, tuples, `null` or bottom type.

A type is written:
- after `:` in a parameter: `field Root.president(number: U8)`
- inside an entity declaration
- as the parent in `field User.avatar`, and after `to`. Both name a declared entity. A full type after `to`, such as `to Array<President>`, is a separate design.

## Declarations

```ebnf
entity-declaration = "entity" , name , [ type-parameters ] , [ body ] ;
type-parameters    = "<" , name , { separator , name } , ">" ;
body               = "(" , type , ")"                        (* wrapper *)
                   | "{" , [ record-keys ] , "}"             (* record *)
                   | "=" , variant , { "|" , variant } ;     (* enum *)
variant            = name
                   | name , "(" , type , ")"
                   | name , "{" , [ record-keys ] , "}" ;
record-keys        = name , ":" , type , { separator , name , ":" , type } ;
```

```text
entity Clock                          // opaque, self type from the host
entity Handle<A, B>                   // opaque generic
entity Cursor(String)
entity User { name: String, friends: Array<String>, nick: Option<String> }
entity Empty {}
entity Size = Compact | Full
entity Shape = Circle(I32) | Rect { w: I32, h: I32 } | Point
entity Either<A, B> = Left(A) | Right(B)
entity Option<T> = Some(T) | None     // built in
entity Result<T, E> = Ok(T) | Err(E)  // built in
```

- An opaque entity takes its self type from the host: `` iso(`entity Clock`)<Date>() ``. An opaque entity may be generic.
- Every shaped entity (wrapper, record, enum) may be generic.
- A type with exactly one value is an enum with one variant. `entity Foo` alone is an opaque entity, so there is no standalone unit.
- A variant is not a type. `Size.Compact` is a value of `Size`, and `Compact` in type position is an unknown name.
- A declaration may refer to any declaration in the source, including itself and later ones. Recursion needs no rule: `tsc` 5.6.3 accepts the conversion of every recursive form, including non-regular ones such as `entity Foo<T> = Wrap(Foo<Foo<T>>)`.

## Values

```ebnf
value        = variable | string | integer | float | "true" | "false"
             | "[" , [ value , { separator , value } ] , "]"
             | name , "(" , value , ")"                           (* wrapper *)
             | name , "{" , [ record-entries ] , "}"              (* record *)
             | name , "." , name                                  (* unit variant *)
             | name , "." , name , "(" , value , ")"              (* wrapper variant *)
             | name , "." , name , "{" , [ record-entries ] , "}" ;  (* record variant *)
record-entries = name , ":" , value , { separator , name , ":" , value } ;
```

```text
president(1)
search(User { name: "a", friends: [], nick: Option.None })
resize(Size.Compact)
next(Option.Some(Cursor("abc")))
draw(Shape.Rect { w: 1, h: -2 })
scale(1.5e-3)
```

- No literal of a declared type is anonymous. A wrapper's name is never omitted: where `Cursor` is expected, `"abc"` is an error and `Cursor("abc")` fits.
- Every variant is qualified by its enum, the built-in ones included: `Option.Some(x)`, `Option.None`, `Result.Ok(x)`.
- A bare name is a variable, except `true` and `false`.
- A list is homogeneous. Its items are any values, variables included: `[x, Option.Some(y)]`.
- Values appear in selection arguments and entrypoint arguments. Directive arguments are not typed by this system.

## The check

Every check is against a fully applied expected type, so nothing is inferred.

A literal fits a type when:
- a string fits `String`, and `true` or `false` fits `Boolean`
- an integer fits an integer type when the integer is within that type's range. `300` does not fit `U8`, and `-1` does not fit any unsigned type.
- a float fits `F64` when it parses to a finite number, and `F32` when it is at most `f32::MAX` in magnitude. Rounding to the nearest representable value is not an error.
- an integer does not fit `F32` or `F64` (write `1.0`), and a float does not fit an integer type
- a list fits `Array<T>` when every item fits `T`. `[]` fits every `Array<T>`, and `[1, "a"]` does not fit `Array<I32>`, with the error at item 1.
- `Cursor(v)` or `User { ... }` fits that entity when its body matches the declaration after the type arguments are substituted: the payload fits, or the record has exactly the declared keys and each value fits
- `E.V`, `E.V(v)` or `E.V { ... }` fits `E<args>` when `V` is a variant of `E` and the body matches the variant the same way
- no literal fits an opaque entity

A variable fits a type only when its declared type equals the expected type. There is no implicit promotion: an `I32` does not fit `I64`, an `F32` does not fit `F64`, and an `I32` does not fit `Option<I32>` (write `Option.Some(x)`).

## Errors

These are all the errors, and each exists because a type or a value has no single meaning without it.

Declarations:
- an unknown name
- the wrong number of type arguments, including type arguments on a type parameter
- a redeclared built-in name, or a name declared twice
- a type parameter with the name of an entity or a built-in type, or a type parameter declared twice
- a record key declared twice, or a variant declared twice

Values:
- a literal that does not fit the expected type
- an unknown variant, a missing key, an extra key, a key written twice, or a body of the wrong kind (a payload where the variant is a record)
- a variable that is not in scope, or whose type is not the expected type

## Conversion to TypeScript

Each type has exactly one conversion. `String`, `Boolean`, the numbers and `Array` convert to native JavaScript values. Every other type is nominal, and its values carry a `kind`, so two distinct nominal types never convert to the same TypeScript type.

```ts
// generated by crates/iso_types/src/typescript.rs
type String  -> string
type Boolean -> boolean
type I8, I16, I32, U8, U16, U32, F32, F64 -> number
type I64, I128, U64, U128 -> bigint
type Array<T> -> ReadonlyArray<T>

type Cursor = { readonly kind: 'Cursor'; readonly value: string };
type User = { readonly kind: 'User'; readonly value: { readonly name: string; readonly friends: ReadonlyArray<string>; readonly nick: Option<string> } };
type Empty = { readonly kind: 'Empty'; readonly value: {} };
type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' };
type Shape = { readonly kind: 'Shape.Circle'; readonly value: number } | { readonly kind: 'Shape.Rect'; readonly value: { readonly w: number; readonly h: number } } | { readonly kind: 'Shape.Point' };
type Either<A, B> = { readonly kind: 'Either.Left'; readonly value: A } | { readonly kind: 'Either.Right'; readonly value: B };
type Option<T> = { readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' };
type Result<T, E> = { readonly kind: 'Result.Ok'; readonly value: T } | { readonly kind: 'Result.Err'; readonly value: E };
type Clock = typeof Clock__entity;
type Handle<A, B> = ReturnType<typeof Handle__entity<A, B>>;
```

A unit variant has no `value` key. A record's `value` is the record object. There are no brands. A use of a type applies the alias: `Option<Option<I32>>` converts to `Option<Option<number>>`.

The host pays for this uniformity: host code handles `{ kind: 'Option.Some', value: x }` where `x | null` would be shorter, every wrapper allocates an object, and a 64-bit or 128-bit argument is a `bigint`, which `JSON.stringify` rejects.

## Open questions

### Enum syntax and declaration keywords

Rust's enum body is the alternative to `=` and `|`. Braced enum bodies would collide with record bodies, so the open question is what tells the two apart. There are four options.

Option 1 uses one keyword. The token after the first member's name decides the body:

```text
entity Clock
entity Cursor(String)
entity User { name: String }
entity Size { Compact, Full }
entity Shape { Circle(I32), Rect { w: I32, h: I32 }, Point }
```

`:` makes the body a record, and `,`, `(`, `{` or `}` makes it an enum. A body that mixes record keys and variants is a parse error. `{}` is the empty record. A reader tells a record from an enum by the first member, as the parser does.

Option 2 uses `entity` and `enum`:

```text
entity Clock
entity Cursor(String)
entity User { name: String }
enum Size { Compact, Full }
enum Option<T> { Some(T), None }
```

`entity` covers opaque entities, wrappers and records, and `enum` covers enums. The only reason for the split is the shared braces.

Option 3 uses `type` and `enum`:

```text
type Clock
type Cursor(String)
type User { name: String }
enum Size { Compact, Full }
```

This renames the `entity` keyword in `crates/isograph_parser/src/parse_iso_literal.rs` and in mental-model.md. `type User { name: String }` is also GraphQL SDL's object type, in which `name` is a selectable field. A project that uses the GraphQL plugin has both forms, and in the iso form `name` is a record key. Whether a record key is also a selectable is not decided.

Option 4 uses `entity`, `struct` and `enum`:

```text
entity Clock
entity Handle<A, B>
struct Cursor(String)
struct User { name: String }
struct Empty {}
enum Size { Compact, Full }
enum Shape { Circle(I32), Rect { w: I32, h: I32 }, Point }
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

- `struct` and `enum` mean what they mean in Rust, which is also where the payload syntax, the number type names, `Option` and `Result` come from.
- Opaque entities keep `entity Clock`, which is already the meaning of every `entity X` declaration in the parser today, so no existing source changes. Opaque cannot be `struct Clock`, because in Rust that is a unit struct with one value.
- `struct Foo` without a body is a parse error, because there are no standalone units.
- `enum Foo {}` is unambiguous under this keyword, and it would be a bottom type, converting to `never` with no literal fitting it. It is a parse error until something needs that type.

Every keyword option drops `=` and `|` as tokens and removes held option 2, because a multi-line enum is a braced list like a multi-line record. Values are unchanged in every option. Each keyword option adds `enum` (and `struct` in option 4) to the iso literal keywords and their semantic tokens.

### Held options in #1203

1. Declarations are separated by line breaks, and two on one line is an error.
2. Line breaks are allowed around `|` in an enum.
3. A trailing comma is allowed in type arguments.
4. A parse returns its first error, with no recovery.
5. A value with a duplicate key parses, and the check reports the duplicate.
6. `null` is an ordinary variable name.
7. Block strings are not values.
8. The check receives the variables in scope as name and type pairs.
9. `true` and `false` as entity names are untested.
10. Whether the `F32` limit compares the parsed value or the written magnitude is undecided. Under the parsed value, a literal slightly above `f32::MAX` that rounds down to it is accepted.
11. A variable fits a type only when the types are equal.
