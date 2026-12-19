# Iso type examples

Every relevant case, one example each. The design is [iso-types.md](iso-types.md), the algorithms are [iso-types-algorithms.md](iso-types-algorithms.md), and the tests are [#1203](https://github.com/isographlabs/isograph/pull/1203).

## Declarations

```text
// opaque: the host gives the type
entity Clock
entity Handle<T>

// struct: a wrapper or a record
struct Cursor(String)
struct Range { from: U8, to: U8 }
struct Empty {}
struct Box<T>(T)
struct Page<T> { items: Array<T>, next: Option<Cursor> }
struct Id<T>(String)                          // T is unused: Id<User> and Id<Post> are different types

// enum: each variant is a unit or wraps one type
enum Size { Compact, Full }
enum Filter { All, Between(Range) }
enum Either<A, B> { Left(A), Right(B) }
enum Tagged<T> { Only }                       // T is unused
enum Single { Only }                          // a type with one value

// built in
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }

// recursion needs no rule
struct Path { parent: Option<Path> }
enum Expr { Lit(I32), Neg(Expr), Add(Sum) }
struct Sum { left: Expr, right: Expr }
enum Nested<T> { Leaf(T), Deeper(Nested<Array<T>>) }

// nesting
struct Lookup<T> { found: Result<Option<T>, String> }

// declaration order does not matter
struct A(B)
struct B(I32)

// names
enum Density { Compact, Sparse }              // variant names are per enum
struct Compact(I32)                           // a variant may share an entity's name
```

```text
entity Clock(I32)                             // error: an opaque entity has no payload
struct Clock                                  // error: a struct needs a payload
enum Shape { Rect { w: I32 } }                // error: a variant wraps one type in parentheses
enum Never {}                                 // error: an enum has at least one variant (open)
struct A(Int)                                 // error: no type is named Int
struct A(Compact)                             // error: Compact is a variant, not a type
struct A(Array)                               // error: Array takes 1 type argument
struct A(Result<I32>)                         // error: Result takes 2 type arguments
struct A(String<I32>)                         // error: String takes no type arguments
struct Box<T>(T<I32>)                         // error: a type parameter takes no type arguments
struct Box<T>(U)                              // error: no type is named U
struct Box<String>(String)                    // error: a type parameter has the name of a type
struct Pair<A, A> { a: A }                    // error: A is declared twice
struct String(I32)                            // error: String is built in
struct Cursor(String)
entity Cursor                                 // error: Cursor is declared twice
struct User { name: String, name: I32 }       // error: name is declared twice
enum Size { Compact, Compact }                // error: Compact is declared twice
```

## Values

Every value of a generic type writes its type arguments. A value fits when its written type equals the expected type, and its payload is checked against its written type.

```text
"abc"                                                     // String
true                                                      // Boolean
-3                                                        // I32 (and every signed type)
255                                                       // U8 (and every wider integer type)
1.5                                                       // F64 (and F32)
Cursor("abc")                                             // Cursor
Range { from: 1, to: 16 }                                 // Range
Range { to: 16, from: 1 }                                 // Range: key order is free
Empty {}                                                  // Empty
Size.Compact                                              // Size
Single.Only                                               // Single
Filter.Between(Range { from: 1, to: 16 })                 // Filter
Expr.Add(Sum { left: Expr.Lit(1), right: Expr.Neg(Expr.Lit(2)) })   // Expr

Array<U8>[1, 2]                                           // Array<U8>
Array<U8>[]                                               // Array<U8>
Array<Array<I32>>[Array<I32>[1], Array<I32>[]]            // Array<Array<I32>>
Box<I32>(1)                                               // Box<I32>
Box<Box<I32>>(Box<I32>(1))                                // Box<Box<I32>>
Id<User>("u1")                                            // Id<User>
Page<Cursor> { items: Array<Cursor>[Cursor("a")], next: Option<Cursor>.None }   // Page<Cursor>
Either<I32, String>.Left(1)                               // Either<I32, String>
Tagged<User>.Only                                         // Tagged<User>
Option<I32>.Some(5)                                       // Option<I32>
Option<I32>.None                                          // Option<I32>
Option<Option<I32>>.Some(Option<I32>.None)                // Option<Option<I32>>
Result<Option<I32>, String>.Ok(Option<I32>.Some(1))       // Result<Option<I32>, String>
Result<Option<I32>, String>.Err("missing")                // Result<Option<I32>, String>
Lookup<U8> { found: Result<Option<U8>, String>.Ok(Option<U8>.None) }   // Lookup<U8>
```

```text
// expected U8
256                                                       // error: out of range
-1                                                        // error: out of range
1.0                                                       // error: a float is not an integer
"1"                                                       // error: a String is not a U8

// expected F32
1                                                         // error: an integer is not a float
1e39                                                      // error: out of range

// expected Cursor
"abc"                                                     // error: a wrapper is always named
Cursor(1)                                                 // error in the payload
Cursor { value: "abc" }                                   // error: Cursor wraps one value

// expected Range
Range { from: 1 }                                         // error: to is missing
Range { from: 1, to: 2, by: 3 }                           // error: Range declares no key by
Range { from: 1, from: 2, to: 3 }                         // error: from is written twice
Range(1)                                                  // error: Range is a record

// expected Size
Compact                                                   // error: no variable Compact
Size.Large                                                // error: Size declares no variant Large
Size.Compact(1)                                           // error: Compact takes no payload
Size(1)                                                   // error: a value of an enum is one of its variants
Density.Compact                                           // error: a Density is not a Size

// expected Filter
Filter.Between                                            // error: Between wraps one value

// expected Clock
Clock(1)                                                  // error: no literal is a value of an opaque entity

// expected Array<I32>
[1, 2]                                                    // error: Array takes 1 type argument
Array<I32>[1, "a"]                                        // error at item 1
Array<I64>[1, 2]                                          // error: an Array<I64> is not an Array<I32>

// expected Option<I32>
Option.Some(5)                                            // error: Option takes 1 type argument
Option.None                                               // error: Option takes 1 type argument
Option<U8>.Some(5)                                        // error: an Option<U8> is not an Option<I32>
Option<I32>.Some("a")                                     // error in the payload
Option<I32>.Some                                          // error: Some wraps one value
Option<I32>.None(5)                                       // error: None takes no payload
5                                                         // error: there is no implicit Option<I32>.Some
Some(5)                                                   // error: this is a wrapper of an entity named Some
null                                                      // error: no variable null

// expected Option<Option<I32>>
Option<Option<I32>>.Some(5)                               // error in the payload: 5 is not an Option<I32>
Option<Option<I32>>.Some(Option<U8>.None)                 // error in the payload: an Option<U8> is not an Option<I32>

// expected Id<User>
Id("u1")                                                  // error: Id takes 1 type argument
Id<Post>("u1")                                            // error: an Id<Post> is not an Id<User>

// expected Result<Option<U8>, String>
Result<Option<U8>, String>.Ok(Option<U8>.Some(300))       // error in the payload of the payload: out of range
```

## Variables

A variable fits only its exact type.

```text
field Root.Example(n: U8, i: I32, f: F32, c: Cursor, o: Option<I32>, b: Box<I32>, h: Handle<I32>) {
  takesU8(n)                                              // fits
  takesU16(n)                                             // error: a U8 is not a U16
  takesI64(i)                                             // error: an I32 is not an I64
  takesF64(f)                                             // error: an F32 is not an F64
  takesString(c)                                          // error: a Cursor is not a String
  takesOptionI32(o)                                       // fits
  takesOptionI32(Option<I32>.Some(i))                     // fits
  takesOptionI32(i)                                       // error: an I32 is not an Option<I32>
  takesNestedOption(Option<Option<I32>>.Some(o))          // fits
  takesNestedOption(o)                                    // error: an Option<I32> is not an Option<Option<I32>>
  takesBoxString(b)                                       // error: a Box<I32> is not a Box<String>
  takesHandleString(h)                                    // error: a Handle<I32> is not a Handle<String>
  takesArrayU8(Array<U8>[n, 7])                           // fits
  takesRange(Range { from: n, to: 46 })                   // fits
  takesU8(missing)                                        // error: Example declares no missing
}
```

## Field declarations

```text
field Root.president(number: U8) to President
field Root.Nothing()                                      // no parameters
field Size.label                                          // on an enum
field Cursor.decode                                       // on a struct
field Clock.now                                           // on an opaque entity
field String.uppercase                                    // on a built-in type (open)
field<T> Page<T>.contains(item: T)                        // on every Page
field Page<I32>.sum                                       // only on Page<I32>
field<T> Array<T>.length                                  // on every Array
field<T, E> Result<T, E>.isOk                             // T and E are in the parent, and nothing else uses them
field<T, E> Result<Option<T>, E>.isPresent                // only on a Result whose first type argument is an Option
field<T> Result<T, T>.either                              // only on a Result whose two type arguments are equal
field<T> T.describe                                       // on every type
field Root.printId<T>(id: Id<T>)                          // T is the field's own: the selection supplies it
field<T> T.asOk<E> to Result<T, E>                        // T comes from the parent, E from the selection (needs full types after to)
```

```text
field Page.count                                          // error: Page takes 1 type argument
field Page<T>.count                                       // error: no type is named T (type parameters are written after field)
field<T> Cursor<T>.count                                  // error: Cursor takes no type arguments
field<T, T> Result<T, T>.both                             // error: T is declared twice
field<Cursor> Page<Cursor>.count                          // error: a type parameter has the name of a type
field<T> Page<I32>.total                                  // error: T is declared after field and is not in the parent
field<T> Page<T>.add<U>                                   // error: U is declared after the name and is in no parameter type or result type
field<T> T.asOk<T> to Result<T, T>                        // error: T is declared twice
field<T> Page<T>.add(x: U)                                // error: no type is named U
field Root.president(number: Int)                         // error: no type is named Int
field Root.president(number: U8, number: U16)             // error: number is declared twice
field Root.paint(size: Size.Compact)                      // error: Size.Compact is a value, not a type
```

A field name is declared once per entity, whatever the parent's type arguments. A field on every type takes a name that no other field uses.

```text
field Option<Cursor>.after
field Option<Range>.after                                 // error: Option.after is declared twice
field Option<Range>.afterRange                            // fits

field<T> Page<T>.count
field Page<I32>.count                                     // error: Page.count is declared twice

field<T> T.describe
field User.describe                                       // error: describe is declared on every type
field<T> Page<T>.describe                                 // error: describe is declared on every type

struct User { name: String }
field User.name                                           // fits: a record key is not a selectable
```

## Selections

A selection writes only the field's own type arguments, the list after its name. The parent's type parameters come from matching the parent against the record's type, which is written where the record comes from.

```text
field Root.Gallery(ints: Page<I32>, names: Page<String>, maybe: Option<Cursor>, pairs: Result<I32, I32>, mixed: Result<I32, String>, user: Id<User>, post: Id<Post>) {
  president(1)
  president()                                             // error: number is not passed
  president(1, 2)                                         // error: president takes 1 argument
  printId<User>(user)                                     // the parameter is an Id<User>
  printId<User>(post)                                     // error: an Id<Post> is not an Id<User>
  printId(user)                                           // error: printId takes 1 type argument
  ints {
    contains(5)                                           // T = I32 from the record's type Page<I32>
    contains("a")                                         // error: a String is not an I32
    contains<I32>(5)                                      // error: contains declares no type parameters of its own
    sum                                                   // Page<I32>.sum
    describe                                              // T = Page<I32>
    asOk<String>                                          // T = Page<I32> from the record, E = String: a Result<Page<I32>, String>
    asOk                                                  // error: asOk takes 1 type argument
  }
  names {
    contains("a")                                         // T = String
    sum                                                   // error: sum is on Page<I32>, and this record is a Page<String>
  }
  maybe {
    after                                                 // the parent Option<Cursor> equals the record's type
  }
  pairs {
    either                                                // T = I32: both type arguments are I32
  }
  mixed {
    either                                                // error: either is on Result<T, T>, and I32 and String differ
  }
}

field<T> Page<T>.Summary(item: T) {
  contains(item)                                          // item is a T
  contains(5)                                             // error: no literal is a T
  contains(Option<T>.Some(item))                          // error: an Option<T> is not a T
  describe                                                // T.describe on a Page<T>
  sum                                                     // error: sum is on Page<I32>, and this record is a Page<T>
}

field<A, B> Root.Pairs(r: Result<A, B>) {
  r {
    either                                                // error: either is on Result<T, T>, and A and B differ
  }
}
```

## TypeScript

```text
String                          -> string
Boolean                         -> boolean
I8, I16, I32, U8, U16, U32      -> number
I64, I128, U64, U128            -> bigint
F32, F64                        -> number
Array<T>                        -> ReadonlyArray<T>

entity Clock                    -> type Clock = typeof Clock__entity
entity Handle<T>                -> type Handle<T> = ReturnType<typeof Handle__entity<T>>
struct Cursor(String)           -> type Cursor = { readonly kind: 'Cursor'; readonly value: string }
struct Range { from: U8, to: U8 }
                                -> type Range = { readonly kind: 'Range'; readonly value: { readonly from: number; readonly to: number } }
struct Empty {}                 -> type Empty = { readonly kind: 'Empty'; readonly value: {} }
struct Id<T>(String)            -> type Id<T> = { readonly kind: 'Id'; readonly value: string; readonly [typeArguments]?: [T] }
enum Size { Compact, Full }     -> type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' }
enum Filter { All, Between(Range) }
                                -> type Filter = { readonly kind: 'Filter.All' } | { readonly kind: 'Filter.Between'; readonly value: Range }
enum Option<T> { Some(T), None }
                                -> type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [typeArguments]?: [T] }

Id<User> and Id<Post>           -> neither assignable nor comparable to the other
Option<number> and Option<string>, both None
                                -> neither assignable nor comparable to the other
Id<U8> and Id<U16>              -> the same TypeScript type: both widths are number

Cursor("abc")                   -> { kind: 'Cursor', value: 'abc' }
Size.Compact                    -> { kind: 'Size.Compact' }
Filter.Between(Range { from: 1, to: 16 })
                                -> { kind: 'Filter.Between', value: { kind: 'Range', value: { from: 1, to: 16 } } }
Option<I32>.Some(5)             -> { kind: 'Option.Some', value: 5 }
Option<U64>.Some(5)             -> { kind: 'Option.Some', value: 5n }
Array<U8>[1, 2]                 -> [1, 2]

field Root.president(number: U8)
                                -> parameters: readonly [number: number]
field<T> Page<T>.contains(item: T)
                                -> parameters: readonly [item: T], in types generic over T
contains(5) on a Page<I32>     -> the generated reader writes Page__contains<number>
```

## Parsing

```text
Option<Option<I32>>                                       // >> closes both
Option<I32>.Some(5)                                       // a value may start with a type
Size . Compact                                            // Size.Compact
-0                                                        // 0
01                                                        // error: leading zero
.5                                                        // error
- 1                                                       // error: the minus sign belongs to the number
(1)                                                       // error: parentheses do not group values
entity entity                                             // an opaque entity named entity (open: contextual keywords)
struct A(I32) struct B(I32)                               // error: declarations are separated by line breaks
Option<I32>.Some { value: 5 }                             // error: a variant takes its payload in parentheses
```
