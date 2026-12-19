# Iso type examples

Iso literal source. Each comment says whether the line compiles or fits, and otherwise gives the error message. The design is [iso-types.md](iso-types.md), and the tests are [#1203](https://github.com/isographlabs/isograph/pull/1203).

## A project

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

## Arguments in selections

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

## Variables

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

## Lists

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

## Option and Result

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

## Wrappers, records and generics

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

## Declarations

```text
struct Cursor(String)                         // compiles
struct Empty {}                               // compiles
struct Box<T>(T)                              // compiles
struct Pair<A, B> { first: A, second: B }     // compiles
enum Either<A, B> { Left(A), Right(B) }       // compiles
enum Tagged<T> { Only }                       // compiles: an unused type parameter is not an error
struct Id<T>(String)                          // compiles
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

## Conversion to TypeScript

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
Id<User>, Id<Post>                 -> both { readonly kind: 'Id'; readonly value: string }

Cursor("abc")                      -> { kind: 'Cursor', value: 'abc' }
Size.Full                          -> { kind: 'Size.Full' }
Filter.InEra(Era.Modern)           -> { kind: 'Filter.InEra', value: { kind: 'Era.Modern' } }
Filter.Between(Range { from: 1, to: 16 })
                                   -> { kind: 'Filter.Between', value: { kind: 'Range', value: { from: 1, to: 16 } } }
Option.Some(5)                     -> { kind: 'Option.Some', value: 5 }      (for Option<I32>)
Option.Some(5)                     -> { kind: 'Option.Some', value: 5n }     (for Option<U64>)
[1, 2]                             -> [1, 2]
```

## Parsing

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

## Nested generics

```text
struct Lookup<T> { found: Result<Option<T>, String> }       // compiles
struct Grid<T> { cells: Array<Array<Option<T>>> }           // compiles
struct A(Result<Option<I32>>)                               // `Result` takes 2 type arguments, and this type writes 1.

field<T, E> Result<Option<T>, E>.isPresent                  // only on a Result whose first type argument is an Option
field<T> Root.find(key: Result<Option<T>, String>)          // new error: `T` appears in a parameter's type and not in the parent `Root`, so no selection can give it a value
field Root.lookup(key: Result<Option<I32>, String>)         // compiles

// parameter: key: Result<Option<I32>, String>
Result.Ok(Option.Some(1))                                   // fits
Result.Ok(Option.None)                                      // fits
Result.Err("missing")                                       // fits
Result.Ok(1)                                                // in the payload: This value does not fit `Option<I32>`.
Result.Ok(Option.Some("a"))                                 // in the payload, in the payload: This value does not fit `I32`.

// parameter: lookups: Array<Lookup<U8>>
[Lookup { found: Result.Ok(Option.Some(3)) }]               // fits
[Lookup { found: Result.Ok(Option.Some(300)) }]             // at item 0, key `found`, in the payload, in the payload: This value does not fit `U8`.
```

```text
Result<Option<I32>, String>        -> Result<Option<number>, string>
Lookup<U64>                        -> Lookup<bigint>
Result.Ok(Option.Some(1))          -> { kind: 'Result.Ok', value: { kind: 'Option.Some', value: 1 } }
```

## Field declarations

```text
field Root.president(number: U8) to President
field Root.presidents(after: Option<Cursor>, size: Size, filter: Filter) to President
field Root.byIds(ids: Array<U8>) to President
field President.Portrait(size: Size, scale: F32)
field President.yearsInOffice(since: I16)
field<T> Page<T>.count
field<T> Page<T>.contains(item: T)
field Page<I32>.sum                                   // only on Page<I32>
field<T, E> Result<T, E>.isOk
field<T> Option<T>.orElse(fallback: T)
field Option<Cursor>.after                            // only on Option<Cursor>
field<T> T.id                                         // on every type
field<T> Array<T>.length
field<T> Option<Array<T>>.flatten                     // only on an Option of an Array
field<T> Result<T, T>.either                          // only on a Result whose two type arguments are equal
field String.uppercase
field Size.label
field Root.Nothing()                                  // compiles: empty parameters
```

```text
field Root.president(number: Int) to President        // No type is named `Int`.
field Root.president(number: u8) to President         // No type is named `u8`.
field Root.presidents(after: Option) to President     // `Option` takes 1 type arguments, and this type writes 0.
field Root.presidents(after: Option<Curser>) to President
                                                      // No type is named `Curser`.
field Root.paint(size: Size.Compact)                  // parse error: a type is a name with type arguments, and `Size.Compact` is a value
field Root.president(number: U8, number: U16)         // `Root.president` declares `number` more than once.
field Page.count                                      // `Page` takes 1 type arguments, and this type writes 0.
field<T, U> Page<T, U>.count                          // `Page` takes 1 type arguments, and this type writes 2.
field<T> Cursor<T>.length                             // `Cursor` takes 0 type arguments, and this type writes 1.
field Page<T>.count                                   // No type is named `T`.
field<T> Page<T>.contains(item: U)                    // No type is named `U`.
field<Cursor> Page<Cursor>.count                      // The type parameter `Cursor` has the name of a type, so the name would refer to two types.
field<T, T> Result<T, T>.both                         // This declaration declares the type parameter `T` more than once.
field<T> Page<I32>.total                              // compiles: `T` is unused
field<T> Page<I32>.sum(x: T)                          // new error: `T` appears in a parameter's type and not in the parent `Page<I32>`, so no selection can give it a value

field<T> Page<T>.count
field Page<I32>.count                                 // new error: `Page<T>.count` and `Page<I32>.count` can both match one record

field Option<Cursor>.after
field Option<Name>.after                              // compiles: no record is both
field<T> Option<T>.after                              // new error: `Option<T>.after` and `Option<Cursor>.after` can both match one record

field<T> Option<Array<T>>.first
field Option<String>.first                            // compiles: no record is both
field Option<Array<I32>>.first                        // new error: `Option<Array<T>>.first` and `Option<Array<I32>>.first` can both match one record

field<T> Result<T, T>.either
field Result<I32, String>.either                      // compiles: I32 and String differ
field Result<I32, I32>.either                         // new error: `Result<T, T>.either` and `Result<I32, I32>.either` can both match one record

field<T> T.id
field User.id                                         // new error: `field<T> T.id` declares `id` on every type
```

```text
field Root.Gallery(n: U8, size: Size, after: Option<Cursor>, ints: Page<I32>, names: Page<String>, era: Era) {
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
    sum                                                 // new error: `Page.sum` is declared on `Page<I32>`, and this record is a `Page<String>`
  }
  ints {
    sum                                                 // fits
    id                                                  // fits: `field<T> T.id` with T = Page<I32>
  }
  after {
    after                                               // fits: `after` is an `Option<Cursor>`, which matches `Option<Cursor>.after` and not `Option<Name>.after`
  }
}
```

```ts
// generated by crates/typescript_artifacts, for field Root.presidents(after: Option<Cursor>, size: Size, filter: Filter)
export type Root__presidents__parameters = readonly [after: Option<Cursor>, size: Size, filter: Filter];

// for field Root.president(number: U8)
export type Root__president__parameters = readonly [number: number];

// for field Root.byIds(ids: Array<U64>)
export type Root__byIds__parameters = readonly [ids: ReadonlyArray<bigint>];
```
