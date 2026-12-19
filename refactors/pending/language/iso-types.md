# Iso types

Isograph checks every value written in an iso literal against a type that Isograph itself declares. The check gives the same answer whatever language the artifacts are generated in. The host language receives a conversion of each type (TypeScript today) and never decides whether a value is valid.

The type system lives in the crate `crates/iso_types`, which depends only on `prelude`. [#1203](https://github.com/isographlabs/isograph/pull/1203) declares its public API and states the intended behavior as failing unit tests written as source text. Once the crate is implemented, it is brought into Isograph incrementally.

This doc supersedes the type model of [entity-shapes.md](../../past/language/entity-shapes.md) (brands, units, `Int`, `Option<T>` as `T | null`).

## Examples

Each example below is iso literal source. A comment states whether the declaration compiles or the value fits, and otherwise gives the error message that `crates/iso_types` reports. The error messages are the `#[error]` strings in #1203.

### A project

```text
entity Root
entity President
entity Clock
entity Handle<T>

struct Cursor(String)
struct Name { first: String, last: String, middle: Option<String> }
struct Page<T> { items: Array<T>, next: Option<Cursor> }
struct Range { from: U8, to: U8 }

enum Size { Compact, Full }
enum Era { Founding, Antebellum, Modern }
enum Filter {
  All,
  InEra(Era),
  Between(Range),
}

field Root.president(number: U8) to President
field Root.presidents(after: Option<Cursor>, size: Size, filter: Filter) to President
field President.Portrait(size: Size, scale: F32)
field President.yearsInOffice(since: I16)
```

### Arguments in selections

```text
field Root.MountRushmorePage {
  washington: president(1) {
    Portrait(Size.Full, 1.0)
  }
  lincoln: president(16) {
    Portrait(Size.Compact, 0.5)
  }
}
```

Every argument below is checked against the parameter that it fills.

```text
president(1)                       // fits U8
president(255)                     // fits U8
president(256)                     // This value does not fit `U8`.
president(-1)                      // This value does not fit `U8`.
president(-0)                      // fits U8: -0 is 0
president(1.0)                     // This value does not fit `U8`.
president("1")                     // This value does not fit `U8`.
president(true)                    // This value does not fit `U8`.
president(Option.Some(1))          // This value does not fit `U8`.

Portrait(Size.Full, 1.0)           // fits
Portrait(Size.Full, 1)             // second argument: This value does not fit `F32`.
Portrait(Size.Full, 1e39)          // second argument: This value does not fit `F32`.
Portrait(Size.Full, 1.0000001)     // fits F32: rounding is not an error
Portrait(Full, 1.0)                // first argument: No variable `Full` is in scope.
Portrait(Size.Large, 1.0)          // first argument: `Size` declares no variant `Large`.
Portrait(Era.Modern, 1.0)          // first argument: This value does not fit `Size`.
Portrait(Size.Full(1), 1.0)        // first argument: `Size.Full` takes no payload, so its value is written `Size.Full`.
Portrait(Size, 1.0)                // first argument: No variable `Size` is in scope.

presidents(Option.None, Size.Full, Filter.All)                          // fits
presidents(Option.Some(Cursor("abc")), Size.Full, Filter.All)           // fits
presidents(Cursor("abc"), Size.Full, Filter.All)                        // first argument: This value does not fit `Option<Cursor>`.
presidents(Option.Some("abc"), Size.Full, Filter.All)                   // first argument, in the payload: This value does not fit `Cursor`.
presidents(Option.None, Size.Full, Filter.InEra(Era.Modern))            // fits
presidents(Option.None, Size.Full, Filter.InEra)                        // third argument: `Filter.InEra` takes one value, so it is written `Filter.InEra(<value>)`.
presidents(Option.None, Size.Full, Filter.Between(Range { from: 1, to: 16 }))  // fits
presidents(Option.None, Size.Full, Filter.Between(Range { from: 1 }))          // third argument, in the payload: This record does not write the key `to`.
presidents(Option.None, Size.Full, Filter.Between(Range { from: 1, to: 16, step: 2 }))
                                                                               // third argument, in the payload: The constructor of this record declares no key `step`.
presidents(Option.None, Size.Full, Filter.Between(Range { from: 1, from: 2, to: 16 }))
                                                                               // third argument, in the payload: This record writes the key `from` more than once.
presidents(Option.None, Size.Full, Filter.Between(Range { from: 1, to: 300 })) // third argument, in the payload, at key `to`: This value does not fit `U8`.
presidents(Option.None, Size.Full, Filter.Between(1))                          // third argument, in the payload: This value does not fit `Range`.
presidents(Option.None, Size.Full, Filter.Between { from: 1, to: 16 })         // parse error: a variant value takes its payload in parentheses

yearsInOffice(-32768)              // fits I16
yearsInOffice(32768)               // This value does not fit `I16`.
```

### Variables

A variable is a parameter of the field that the selection is in. It fits a parameter only when the two types are equal.

```text
field Root.LineagePage(number: U8, size: Size, after: Option<Cursor>, cursor: Cursor) {
  president(number) {                   // fits: U8 is U8
    Portrait(size, 1.0)                 // fits: Size is Size
  }
  presidents(after, size, Filter.All)   // fits
  presidents(Option.Some(cursor), size, Filter.All)
                                        // fits: Option.Some(cursor) is an Option<Cursor>
  presidents(cursor, size, Filter.All)  // first argument: A variable of type `Cursor` does not fit `Option<Cursor>`.
  president(numbr)                      // No variable `numbr` is in scope.
}

field Root.Stepper(number: I32, wide: U16) {
  president(number)                     // A variable of type `I32` does not fit `U8`.
  yearsInOffice(wide)                   // A variable of type `U16` does not fit `I16`.
}

field Root.Handles(h: Handle<I32>) {
  useHandle(h)                          // where useHandle(handle: Handle<String>):
                                        // A variable of type `Handle<I32>` does not fit `Handle<String>`.
}
```

### Lists

```text
// parameter: tags: Array<String>
["a", "b"]                 // fits
[]                         // fits
["a", 1]                   // at item 1: This value does not fit `String`.
"a"                        // This value does not fit `Array<String>`.

// parameter: grid: Array<Array<Option<I32>>>
[[Option.Some(1), Option.None], [Option.Some("a")]]
                           // at item 1, item 0, payload: This value does not fit `I32`.

// parameter: sizes: Array<Size>
[Size.Compact, Size.Full]  // fits
[Size.Compact, Compact]    // at item 1: No variable `Compact` is in scope.
```

### Option and Result

```text
// parameter: limit: Option<I32>
Option.None                     // fits
Option.Some(5)                  // fits
5                               // This value does not fit `Option<I32>`.
Option.Some                     // `Option.Some` takes one value, so it is written `Option.Some(<value>)`.
Option.None(5)                  // `Option.None` takes no payload, so its value is written `Option.None`.
Some(5)                         // This value does not fit `Option<I32>`. It is a wrapper value of an entity named `Some`.
null                            // No variable `null` is in scope.

// parameter: limit: Option<Option<I32>>
Option.None                     // fits
Option.Some(Option.None)        // fits
Option.Some(Option.Some(5))     // fits
Option.Some(5)                  // in the payload: This value does not fit `Option<I32>`.

// parameter: outcome: Result<I32, String>
Result.Ok(1)                    // fits
Result.Err("no")                // fits
Result.Ok("no")                 // in the payload: This value does not fit `I32`.
Result.Err(1)                   // in the payload: This value does not fit `String`.
```

### Wrappers, records and generics

```text
// parameter: cursor: Cursor
Cursor("abc")                   // fits
"abc"                           // This value does not fit `Cursor`.
Cursor(1)                       // in the payload: This value does not fit `String`.
Cursor { value: "abc" }         // `Cursor` takes one value, so it is written `Cursor(<value>)`.

// parameter: name: Name
Name { first: "Abraham", last: "Lincoln", middle: Option.None }   // fits
Name { last: "Lincoln", first: "Abraham", middle: Option.None }   // fits: key order is free
Name { first: "Abraham", last: "Lincoln" }                        // This record does not write the key `middle`.
Name("Abraham")                                                   // `Name` is a record, so its value is written `Name { <key>: <value> }`.
Size.Compact                                                      // This value does not fit `Name`.

// parameter: page: Page<I32>
Page { items: [1, 2], next: Option.None }                         // fits
Page { items: ["a"], next: Option.None }                          // at key `items`, item 0: This value does not fit `I32`.

// parameter: size: Size
Size(1)                         // `Size` is an enum, so its value is one of its variants, `Size.<Variant>`.

// parameter: clock: Clock
Clock("now")                    // `Clock` is declared without a shape, so no literal is a value of it. Pass a variable of type `Clock`.
```

### Declarations

```text
struct Cursor(String)                         // compiles
struct Empty {}                               // compiles
struct Box<T>(T)                              // compiles
struct Pair<A, B> { first: A, second: B }     // compiles
enum Either<A, B> { Left(A), Right(B) }       // compiles
enum Tagged<T> { Only }                       // compiles: an unused type parameter is not an error
struct Settings { limit: Option<Option<I32>> }   // compiles
struct Path { parent: Option<Path> }          // compiles
struct Sum { left: Expr, right: Expr }
enum Expr { Lit(I32), Neg(Expr), Add(Sum) }   // compiles: Expr reaches itself through Sum
struct A(B)
struct B(I32)                                 // compiles: a declaration may refer to a later one
enum Size { Compact, Full }
enum Density { Compact, Sparse }              // compiles: variant names are per enum
struct Compact(I32)
enum Size { Compact, Full }                   // compiles: a variant may have an entity's name

struct A(Int)                                 // No type is named `Int`.
struct User { name: Strin }                   // No type is named `Strin`.
enum Shape { Circle(Integer) }                // No type is named `Integer`.
enum Size { Compact, Full }
struct A(Compact)                             // No type is named `Compact`.
struct A(Some<I32>)                           // No type is named `Some`.
struct A(Array)                               // `Array` takes 1 type arguments, and this type writes 0.
struct A(Array<I32, I32>)                     // `Array` takes 1 type arguments, and this type writes 2.
struct A(Result<I32>)                         // `Result` takes 2 type arguments, and this type writes 1.
struct A(String<I32>)                         // `String` takes 0 type arguments, and this type writes 1.
struct A(Option<Array>)                       // at type argument 0: `Array` takes 1 type arguments, and this type writes 0.
struct Box<T>(T<I32>)                         // `T` takes 0 type arguments, and this type writes 1.
struct String(I32)                            // This name is a built-in type (`String`, `Boolean`, a number type, `Array`, `Option` or `Result`) and cannot be declared.
enum Option<T> { Some(T), None }              // This name is a built-in type (...) and cannot be declared.
struct Cursor(String)
entity Cursor                                 // An earlier declaration declares this name.
struct Box<String>(String)                    // The type parameter `String` has the name of a type, so the name would refer to two types.
entity Handle<A, A>                           // This declaration declares the type parameter `A` more than once.
struct User { name: String, name: I32 }       // This record declares the key `name` more than once.
enum Size { Compact, Compact(I32) }           // This enum declares the variant `Compact` more than once.
```

### Conversion to TypeScript

```text
struct Cursor(String)              -> type Cursor = { readonly kind: 'Cursor'; readonly value: string };
struct Empty {}                    -> type Empty = { readonly kind: 'Empty'; readonly value: {} };
struct Box<T>(T)                   -> type Box<T> = { readonly kind: 'Box'; readonly value: T };
enum Size { Compact, Full }        -> type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' };
entity Clock                       -> type Clock = typeof Clock__entity;
entity Handle<T>                   -> type Handle<T> = ReturnType<typeof Handle__entity<T>>;

U8, I32, F32, F64                  -> number
U64, I128                          -> bigint
Array<Option<Cursor>>              -> ReadonlyArray<Option<Cursor>>
Page<I32>                          -> Page<number>

Cursor("abc")                      -> { kind: 'Cursor', value: 'abc' }
Size.Full                          -> { kind: 'Size.Full' }
Filter.InEra(Era.Modern)           -> { kind: 'Filter.InEra', value: { kind: 'Era.Modern' } }
Filter.Between(Range { from: 1, to: 16 })
                                   -> { kind: 'Filter.Between', value: { kind: 'Range', value: { from: 1, to: 16 } } }
Option.Some(5)                     -> { kind: 'Option.Some', value: 5 }      (for Option<I32>)
Option.Some(5)                     -> { kind: 'Option.Some', value: 5n }     (for Option<U64>)
[1, 2]                             -> [1, 2]
```

### Parsing

```text
Option<Option<I32>>          // parses: `>>` closes both
Option< I32 >                // parses
Result<I32, String,>         // parses: trailing comma
Array<>                      // error: a type is expected
Result<I32 String>           // error: a separator is expected
Size . Compact               // parses as Size.Compact
Size.
Compact                      // error: a line break after the period
-0                           // parses as 0
1e10                         // parses as a float
01                           // error: leading zero
.5                           // error
1.                           // error
1a                           // error
- 1                          // error: the minus sign belongs to the number
[1, 2,]                      // parses
[1,, 2]                      // error
[,1]                         // error
[1
 2]                          // parses: a line break separates items
(1)                          // error: parentheses do not group values
true                         // the Boolean, not a variable
entity entity                // parses: an opaque entity named `entity`
struct Foo                   // error: a struct needs a payload
struct A(I32) struct B(I32)  // error: declarations are separated by line breaks
enum Size { a: I32 }         // error: a variant is expected
enum Shape { Rect { w: I32 } }  // error: a variant's payload is a type in parentheses
Shape.Rect { w: 1 }          // error: a variant value takes its payload in parentheses
```

## Tokens

The tokenizer adds `<` and `>`, which are matched brackets like `(`, `{` and `[`. The keywords `struct` and `enum` join `entity`, `entrypoint` and `field`.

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
- inside a `struct` or `enum` declaration
- as the parent in `field User.avatar`, and after `to`. Both name a declared entity. A full type after `to`, such as `to Array<President>`, is a separate design.

## Declarations

```ebnf
declaration     = opaque | struct | enum ;
opaque          = "entity" , name , [ type-parameters ] ;
struct          = "struct" , name , [ type-parameters ] , payload ;
enum            = "enum" , name , [ type-parameters ] , "{" , variant , { separator , variant } , "}" ;
type-parameters = "<" , name , { separator , name } , ">" ;
payload         = "(" , type , ")"                       (* wrapper *)
                | "{" , [ record-keys ] , "}" ;          (* record *)
variant         = name , [ "(" , type , ")" ] ;
record-keys     = name , ":" , type , { separator , name , ":" , type } ;
```

```text
entity Clock                          // opaque, self type from the host
entity Handle<A, B>                   // opaque generic
struct Cursor(String)
struct User { name: String, friends: Array<String>, nick: Option<String> }
struct Empty {}
enum Size { Compact, Full }
struct Rect { w: I32, h: I32 }
enum Shape { Circle(I32), Rect(Rect), Point }
enum Either<A, B> { Left(A), Right(B) }
enum Option<T> { Some(T), None }      // built in
enum Result<T, E> { Ok(T), Err(E) }   // built in
```

- Every declaration declares an entity, in one namespace. `struct` and `enum` mean what they mean in Rust.
- An opaque entity takes its self type from the host: `` iso(`entity Clock`)<Date>() ``. An opaque entity may be generic. Opaque is not written `struct Clock`, which in Rust is a unit struct.
- Every struct and enum may be generic.
- `struct Foo` without a payload is a parse error, because there are no standalone units. A type with exactly one value is an enum with one variant.
- `enum Foo {}` is a parse error, because there is no bottom type.
- A variant is a unit or takes one type in parentheses. A record payload is a named struct: `Rect(Rect)`, so every record type has a name.
- A variant is not a type. `Size.Compact` is a value of `Size`, and `Compact` in type position is an unknown name.
- A record key is not a selectable. `struct User { name: String }` declares no `User.name`. A selection `name` on `User` refers only to a `field User.name` declaration, and `field User.name` may be declared next to the record key `name`.
- A declaration may refer to any declaration in the source, including itself and later ones. Recursion needs no rule: `tsc` 5.6.3 accepts the conversion of every recursive form, including non-regular ones such as `enum Foo<T> { Wrap(Foo<Foo<T>>) }`.

## Field declarations

A field declaration's parameters are typed with iso types. The rest of the declaration is unchanged from `parse_selectable_declaration` in `crates/isograph_parser/src/parse_iso_literal.rs`, except that the parent may write type parameters.

```ebnf
field-declaration = "field" , name , [ type-parameters ] , "." , name , [ parameters ] , [ "to" , name ] , [ directives ] , [ description ] , [ selection-set ] ;
parameters        = "(" , [ parameter , { separator , parameter } ] , ")" ;
parameter         = name , ":" , type ;
```

- A parameter's type is any type: `number: U8`, `after: Option<Cursor>`, `ids: Array<U32>`, `filter: Filter`, `clock: Clock`, `page: Page<I32>`. Before this design it was one entity name (`VariableDeclaration.type_: WithSpan<EntityNameWrapper>` in `crates/isograph_parser/src/variables.rs`).
- `to` still names an entity. A full type after `to` is a separate design.
- The parent is any entity: opaque, struct or enum.
- A field on a generic entity writes the entity's type parameters after its name, as many as the entity declares: `field Page<T>.count`. A parameter type in that field may use them: `field Page<T>.contains(item: T)`. This is the held option (a) of question O10 in [generic-entities.md](generic-entities.md): the literal itself says which names are type parameters, so `T` never needs another file's `struct Page<T>` to be read as a type parameter rather than an entity named `T`. Type parameters bind by position, so `field Page<U>.count` is the same field.
- A selection passes arguments by position, and each argument is checked against the parameter in the same position, with the field's type arguments substituted.
- A variable in an argument names a parameter of the field whose selection set contains the selection.

### Examples

```text
entity Root
entity President
struct Cursor(String)
struct Range { from: U8, to: U8 }
struct Page<T> { items: Array<T>, next: Option<Cursor> }
enum Size { Compact, Full }
enum Era { Founding, Antebellum, Modern }
enum Filter { All, InEra(Era), Between(Range) }

field Root.president(number: U8) to President
field Root.presidents(after: Option<Cursor>, size: Size, filter: Filter) to President
field Root.byIds(ids: Array<U8>) to President
field President.Portrait(size: Size, scale: F32)
field President.yearsInOffice(since: I16)
field Page<T>.count
field Page<T>.contains(item: T)
field Size.label
field Root.Nothing()                                  // compiles: empty parameters
```

Parameter types are checked when the declaration is validated, with the messages of the Declarations section. The type parameters of a field's parent are a new check in the compiler, and its message reuses the wording of the type argument count. `field Page<I32>.sum`, a field on one application of a generic entity, is not supported: `I32` is read as a type parameter's name.

```text
field Root.president(number: Int) to President        // No type is named `Int`.
field Root.president(number: u8) to President         // No type is named `u8`.
field Root.presidents(after: Option) to President     // `Option` takes 1 type arguments, and this type writes 0.
field Root.presidents(after: Option<Curser>) to President
                                                      // No type is named `Curser`.
field Root.paint(size: Size.Compact)                  // parse error: a type is a name with type arguments, and `Size.Compact` is a value
field Root.president(number: U8, number: U16)         // `Root.president` declares `number` more than once.
field Page.count                                      // `Page` takes 1 type arguments, and this declaration writes 0.
field Page<T, U>.count                                // `Page` takes 1 type arguments, and this declaration writes 2.
field Cursor<T>.length                                // `Cursor` takes 0 type arguments, and this declaration writes 1.
field Page<T>.contains(item: U)                       // No type is named `U`.
field Page<Cursor>.count                              // The type parameter `Cursor` has the name of a type, so the name would refer to two types.
field Page<I32>.sum                                   // The type parameter `I32` has the name of a type, so the name would refer to two types.
```

Selections, inside `field Root.Gallery(n: U8, size: Size, after: Option<Cursor>, ints: Page<I32>, names: Page<String>, era: Era)`:

```text
president(1)                                          // fits
president(n)                                          // fits: U8 is U8
president()                                           // `Root.president` declares `number`, and this selection does not pass it.
president(1, 2)                                       // Too many arguments: `Root.president` takes 1, and this selection passes 2.
president(m)                                          // `Root.Gallery` uses the variable `m`, which it does not declare.
president(size)                                       // A variable of type `Size` does not fit `U8`.

presidents(after, size, Filter.All)                   // fits
presidents(Option.None, Size.Full, Filter.InEra(era)) // fits: `era` is an `Era`
presidents(after, size, era)                          // third argument: A variable of type `Era` does not fit `Filter`.
presidents(Option.Some(after), size, Filter.All)      // first argument, in the payload: A variable of type `Option<Cursor>` does not fit `Cursor`.

byIds([1, 2, 3])                                      // fits
byIds([n, 7])                                         // fits
byIds(n)                                              // A variable of type `U8` does not fit `Array<U8>`.
byIds([])                                             // fits

ints {
  contains(5)                                         // fits: T is I32 here
  contains("a")                                       // This value does not fit `I32`.
}
names {
  contains("a")                                       // fits: T is String here
}
```

The last example needs the selection's parent type to be `Page<I32>`, which is a variable here. Selecting into a variable is [generic-entities.md](generic-entities.md)'s form (`attempt { ok { name } }`), and it is not part of this crate.

The field's function receives its parameters as a tuple of the converted types:

```ts
// generated by crates/typescript_artifacts, for field Root.presidents(after: Option<Cursor>, size: Size, filter: Filter)
export type Root__presidents__parameters = readonly [after: Option<Cursor>, size: Size, filter: Filter];

// for field Root.president(number: U8)
export type Root__president__parameters = readonly [number: number];

// for field Root.byIds(ids: Array<U64>)
export type Root__byIds__parameters = readonly [ids: ReadonlyArray<bigint>];
```

An entrypoint's arguments come from host code, which builds converted values: `{ kind: 'Option.None' }` for an `Option<Cursor>` parameter and `{ kind: 'Size.Full' }` for a `Size` parameter. Isograph checks the values written in iso literals. A value that host code builds is checked by the host's type checker against the converted types.

## Values

```ebnf
value        = variable | string | integer | float | "true" | "false"
             | "[" , [ value , { separator , value } ] , "]"
             | name , "(" , value , ")"                           (* wrapper *)
             | name , "{" , [ record-entries ] , "}"              (* record *)
             | name , "." , name                                  (* unit variant *)
             | name , "." , name , "(" , value , ")" ;            (* variant with a payload *)
record-entries = name , ":" , value , { separator , name , ":" , value } ;
```

```text
president(1)
search(User { name: "a", friends: [], nick: Option.None })
resize(Size.Compact)
next(Option.Some(Cursor("abc")))
draw(Shape.Rect(Rect { w: 1, h: -2 }))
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
- `E.V` or `E.V(v)` fits `E<args>` when `V` is a variant of `E`, `V` takes a payload exactly when the value writes one, and the payload fits the variant's type after the type arguments are substituted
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
- an unknown variant, a missing key, an extra key, a key written twice, or a body of the wrong kind (a payload on a unit variant, a missing payload, or record entries on a wrapper)
- a variable that is not in scope, or whose type is not the expected type

## Conversion to TypeScript

Each type has exactly one conversion. `String`, `Boolean`, the numbers and `Array` convert to native JavaScript values. Every other type is nominal, and its values carry a `kind`, so two nominal types with different names never convert to the same TypeScript type.

A type parameter that no value contains is allowed, and Isograph does not compute which parameters a value contains. `enum Tagged<T> { Only }`, `struct Id<T>(String)` and `struct List<T> { tail: Option<List<T>> }` compile. Two applications that differ only in such a parameter convert to the same TypeScript type: `Id<User>` and `Id<Post>` are both `{ readonly kind: 'Id'; readonly value: string }`. Isograph rejects a variable of type `Id<User>` where `Id<Post>` is expected, and the host's type checker does not.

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
type Shape = { readonly kind: 'Shape.Circle'; readonly value: number } | { readonly kind: 'Shape.Rect'; readonly value: Rect } | { readonly kind: 'Shape.Point' };
type Either<A, B> = { readonly kind: 'Either.Left'; readonly value: A } | { readonly kind: 'Either.Right'; readonly value: B };
type Option<T> = { readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' };
type Result<T, E> = { readonly kind: 'Result.Ok'; readonly value: T } | { readonly kind: 'Result.Err'; readonly value: E };
type Clock = typeof Clock__entity;
type Handle<A, B> = ReturnType<typeof Handle__entity<A, B>>;
```

A unit variant has no `value` key. A record's `value` is the record object. There are no brands. A use of a type applies the alias: `Option<Option<I32>>` converts to `Option<Option<number>>`.

The host pays for this uniformity: host code handles `{ kind: 'Option.Some', value: x }` where `x | null` would be shorter, every wrapper allocates an object, and a 64-bit or 128-bit argument is a `bigint`, which `JSON.stringify` rejects.

## Open questions

These are the held options of #1203.

1. Declarations are separated by line breaks, and two on one line is an error.
2. A trailing comma is allowed in type arguments.
3. A parse returns its first error, with no recovery.
4. A value with a duplicate key parses, and the check reports the duplicate.
5. `null` is an ordinary variable name.
6. Block strings are not values.
7. The check receives the variables in scope as name and type pairs.
8. `true` and `false` as entity names are untested.
9. Whether the `F32` limit compares the parsed value or the written magnitude is undecided. Under the parsed value, a literal slightly above `f32::MAX` that rounds down to it is accepted.
10. A variable fits a type only when the types are equal.
11. Keywords are contextual: `entity entity` parses as an opaque entity named `entity`. `struct struct` and `enum enum` are untested.
12. Type parameters follow the general separator rule, so `entity Handle<A, B,>` parses. No test covers it.

Integration questions, not part of #1203:

- The presidents demo declares `entity Int` and `entity String` with host self types, and `field String.uppercase`. Under this design `String` is built in, so `entity String` is a redeclared built-in, and `Int` does not exist. Whether a project may declare fields on a built-in type (`field String.uppercase`) is not decided.
- What `` iso(`struct Cursor(String)`) `` and `` iso(`enum Size { Compact, Full }`) `` evaluate to in the host is not decided, and neither is how host code builds a value such as `{ kind: 'Cursor', value: 'abc' }` to pass as an entrypoint argument.
