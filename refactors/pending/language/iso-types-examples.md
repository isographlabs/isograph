# Iso type examples

One example per decision. The design is [iso-types.md](iso-types.md), and the exhaustive cases are the tests in [#1203](https://github.com/isographlabs/isograph/pull/1203).

## Declarations

```text
entity Clock                                  // opaque: the host gives its type
entity Handle<T>                              // opaque generic
struct Cursor(String)                         // wrapper
struct Range { from: U8, to: U8 }             // record
struct Empty {}
struct Page<T> { items: Array<T>, next: Option<Cursor> }
enum Size { Compact, Full }
enum Filter { All, Between(Range) }           // a variant is a unit or wraps one type
enum Option<T> { Some(T), None }              // built in
enum Result<T, E> { Ok(T), Err(E) }           // built in
struct Id<T>(String)                          // an unused type parameter is allowed
```

## Values

```text
"abc"  true  -3  1.5  [1, 2]                  // String, Boolean, integers, floats, Array
Cursor("abc")                                 // a wrapper is always named: "abc" is not a Cursor
Range { from: 1, to: 16 }
Size.Compact                                  // a variant is always qualified: Compact is a variable
Filter.Between(Range { from: 1, to: 16 })

// generic: each type argument comes from the parameter that the value fills
Option.Some(5)                                // parameter limit: Option<I32>, so T = I32
Option.None                                   // parameter limit: Option<I32>, so T = I32
Result.Ok(1)                                  // parameter r: Result<I32, String>, so E = String although nothing writes it
Id("u1")                                      // parameter owner: Id<User>, so T = User
Page { items: [], next: Option.None }         // parameter page: Page<Cursor>, so T = Cursor and [] is an Array<Cursor>
```

## Checks

```text
// parameter: number: U8
1                                             // fits
256                                           // error: out of range
1.0                                           // error: a float is not an integer
n                                             // fits when n: U8, and is an error when n: I32 or n: U16

// parameter: limit: Option<I32>
Option.Some(5)                                // fits
5                                             // error: no implicit Option.Some
```

## Field declarations

```text
field Root.president(number: U8) to President
field<T> Page<T>.contains(item: T)            // on every Page
field Page<I32>.sum                           // only on Page<I32>
field<T> T.describe                           // on every type
field User.describe                           // error: overlaps T.describe
field<T, E> Result<Option<T>, E>.isPresent    // parents nest
field<T, E> Result<T, E>.isOk                 // T and E are in the parent, and nothing else uses them
field<T> Page<I32>.total                      // error: T is not in the parent
field<T> Page<I32>.add(x: T)                  // error: T is not in the parent

field Option<Cursor>.after
field Option<Range>.after                     // allowed: no record is both
field<T> Option<T>.after                      // error: overlaps Option<Cursor>.after
```

## Selections

```text
field Root.Gallery(ints: Page<I32>, names: Page<String>) {
  president(1)
  ints {
    contains(5)                               // T is I32
    sum
  }
  names {
    contains("a")                             // T is String
    sum                                       // error: sum is only on Page<I32>
  }
}

field<T> Page<T>.Summary(item: T) {
  contains(item)                              // fits: item is a T
  contains(5)                                 // error: no literal fits a type parameter
}
```

## TypeScript

```text
U8, I32, F64                    -> number
U64, I128                       -> bigint
Array<T>                        -> ReadonlyArray<T>
Cursor("abc")                   -> { kind: 'Cursor', value: 'abc' }
Size.Compact                    -> { kind: 'Size.Compact' }
Id<T>                           -> { kind: 'Id', value: string, [typeArguments]?: [T] }
Option<I32>, Option<String>     -> neither assignable nor comparable to the other, None included
field Root.president(number: U8) -> parameters: readonly [number: number]
```
