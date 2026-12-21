# Iso type examples

Every relevant case, one example each. The design is [iso-types.md](iso-types.md), the algorithms are [iso-types-algorithms.md](iso-types-algorithms.md), and the tests are [#1203](https://github.com/isographlabs/isograph/pull/1203).

## Declarations

```text
// opaque: the host gives the type
entity Clock
entity Handle<T>

// struct: a wrapper or a record
struct Cursor(String)
struct Score(Number)
struct Flag(Boolean)
struct Range { from: Number, to: Number }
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
enum Void {}                                  // a type with no values, different from Never
enum NoValue<T> {}                            // a generic type with no values

// built in, the entries of BUILT_INS
entity String
entity Boolean
entity Number
entity Array<T>
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
enum Never {}

// recursion needs no rule
struct Path { parent: Option<Path> }
enum Expr { Lit(Number), Neg(Expr), Add(Sum) }
struct Sum { left: Expr, right: Expr }
enum Nested<T> { Leaf(T), Deeper(Nested<Array<T>>) }

// nesting
struct Lookup<T> { found: Result<Option<T>, String> }

// declaration order does not matter
struct A(B)
struct B(Number)

// names
enum Density { Compact, Sparse }              // variant names are per enum
struct Compact(Number)                        // a variant may share an entity's name
```

```text
entity Clock(Number)                          // error: an opaque entity has no payload
struct Clock                                  // error: a struct needs a payload
enum Shape { Rect { w: Number } }             // error: a variant wraps one type in parentheses
struct A(Int)                                 // error: Entity Int is not defined
struct A(I32)                                 // error: Entity I32 is not defined
struct A(Compact)                             // error: Compact is a variant, not a type
struct A(Array)                               // error: Array takes 1 type argument
struct A(Result<Number>)                      // error: Result takes 2 type arguments
struct A(String<Number>)                      // error: String takes no type arguments
struct Box<T>(T<Number>)                      // error: a type parameter takes no type arguments
struct Box<T>(U)                              // error: Entity U is not defined
struct Box<String>(String)                    // error: a type parameter has the name of a type
struct Pair<A, A> { a: A }                    // error: A is declared twice
struct Triple<A, A, A> { a: A }               // error at index 1 and at index 2: each later A is declared again (two errors)
struct Box<String, String>(String)            // error: String is declared again at index 1, and it has the name of a type (one error of each)
struct Number(String)                         // error: Number is defined more than once (its first definition is the built-in entity)
enum Never {}                                 // error: Never is defined more than once (its first definition is the built-in entity)
struct Cursor(String)
entity Cursor                                 // error: Cursor is declared twice
struct User { name: String, name: Number }    // error: name is declared twice
enum Size { Compact, Compact }                // error: Compact is declared twice
struct User { kind: String }                  // TypeScript host error: a record key is not named kind (the TypeScript object holds the kind)
struct User { kind: String, kind: Number }    // error: kind is declared twice, and the TypeScript host error on the first kind (one error of each)
struct User { name: String, name: Number, name: Boolean }   // error at index 1 and at index 2: each later name is declared again
enum Size { Compact, Compact, Compact }       // error at index 1 and at index 2: each later Compact is declared again
```

```text
// declarations next to a declaration with an error
                                              // an empty source compiles
struct Cursor(String)                         // the declaration of Cursor
entity Cursor                                 // error: Cursor is declared twice
struct A(Int)                                 // error: Entity Int is not defined
struct B(Number)                              // compiles: the error of A leaves B valid
struct C(A)                                   // error: the declaration of A has an error
struct D(Option<C>)                           // error at the type argument: the declaration of C has an error

// A is declared by a literal whose body has a parse error, and each line is its own source
struct B(A)                                   // error: the declaration of A has an error
struct B(A<Missing>)                          // error: the declaration of A has an error, and no type is named Missing
struct A(Number)                              // error: A is declared twice

// Option and String are declared by literals whose bodies have a parse error
struct A(Option<Number>)                      // compiles: a built-in entity is the first definition of its name
struct B(String)                              // compiles
```

## Values

A value of a generic type writes all of its type arguments or none. Written, they must equal the expected type's. Left out, they are the expected type's, which is always known where a value appears: a parameter's type, a payload's declared type, a key's declared type, an array's item type. Nothing is solved: the expected type passes down. The payload is then checked against that type.

```text
"abc"                                                     // String
true                                                      // Boolean
-3                                                        // Number
1.5                                                       // Number
1e10                                                      // Number
Cursor("abc")                                             // Cursor
Range { from: 1, to: 16 }                                 // Range
Range { to: 16, from: 1 }                                 // Range: key order is free
Empty {}                                                  // Empty
Size.Compact                                              // Size
Single.Only                                               // Single
Filter.Between(Range { from: 1, to: 16 })                 // Filter
Expr.Add(Sum { left: Expr.Lit(1), right: Expr.Neg(Expr.Lit(2)) })   // Expr

Array<Number>[1, 2]                                       // Array<Number>
Array<Number>[]                                           // Array<Number>
Array<Array<Number>>[Array<Number>[1], Array<Number>[]]   // Array<Array<Number>>
Box<Number>(1)                                            // Box<Number>
Box<Box<Number>>(Box<Number>(1))                          // Box<Box<Number>>
Id<User>("u1")                                            // Id<User>
Page<Cursor> { items: Array<Cursor>[Cursor("a")], next: Option<Cursor>.None }   // Page<Cursor>
Either<Number, String>.Left(1)                            // Either<Number, String>
Tagged<User>.Only                                         // Tagged<User>
Option<Number>.Some(5)                                    // Option<Number>
Option<Number>.None                                       // Option<Number>
Option<Option<Number>>.Some(Option<Number>.None)          // Option<Option<Number>>
Result<Option<Number>, String>.Ok(Option<Number>.Some(1)) // Result<Option<Number>, String>
Result<Option<Number>, String>.Err("missing")             // Result<Option<Number>, String>
Result<Number, Never>.Ok(1)                               // Result<Number, Never>
Lookup<Number> { found: Result<Option<Number>, String>.Ok(Option<Number>.None) }   // Lookup<Number>
```

```text
// the type arguments left out: each value next to its expected type
Option.Some(5)                                            // expected Option<Number>: fits as Option<Number>.Some(5)
Option.None                                               // expected Option<Number>: fits
Array[1, 2]                                               // expected Array<Number>: fits
Array[]                                                   // expected Array<Number>: fits
Id("u1")                                                  // expected Id<User>: fits as Id<User>("u1")
Tagged.Only                                               // expected Tagged<User>: fits
Option.Some(Option.None)                                  // expected Option<Option<Number>>: the inner value is expected to be an Option<Number>
Page { items: Array[Cursor("a")], next: Option.None }     // expected Page<Cursor>: items is expected to be an Array<Cursor>
Option<Option<Number>>.Some(Option.None)                  // expected Option<Option<Number>>: written outside, left out inside
Result.Err("missing")                                     // expected Result<Option<Number>, String>: fits
```

```text
// expected Number
-0                                                        // fits: negative zero
-0.0                                                      // fits: negative zero
9007199254740992                                          // fits: 2^53 is exact
9007199254740993                                          // accepted; JavaScript rounds it to 9007199254740992
9007199254740993.0                                        // fits as 9007199254740992: a literal with a fraction or an exponent is rounded
1e308                                                     // fits
1e309                                                     // error: not finite
"1"                                                       // error: a String is not a Number

// expected Cursor
"abc"                                                     // error: a wrapper is always named
Cursor(1)                                                 // error in the payload
Cursor { value: "abc" }                                   // error: Cursor wraps one value
Cursor.Foo                                                // error: Cursor declares no variant Foo

// expected String
String("a")                                               // error: String is an opaque entity, so it has no constructed value
String.Foo                                                // error: String is an opaque entity, so it has no constructed value

// expected Number, with struct A(Int) declared
A(1)                                                      // error: the declaration of A has an error

// expected Range
Range { from: 1 }                                         // error: to is missing
Range { from: 1, to: 2, by: 3 }                           // error: Range declares no key by
Range { from: 1, from: 2, to: 3 }                         // error: from is written twice, at the entry at index 1
Range { from: 1, from: 2, from: 3, to: 4 }                // error at the entry at index 1 and at the entry at index 2
Range(1)                                                  // error: Range is a record

// expected Size
Compact                                                   // error: no variable Compact
Size.Large                                                // error: Size declares no variant Large
Size.Compact(1)                                           // error: Compact takes no payload
Size(1)                                                   // error: a value of an enum is one of its variants
Density.Compact                                           // error: a Density is not a Size
Option.None                                               // error: an Option is not a Size

// expected Filter
Filter.Between                                            // error: Between wraps one value

// expected Clock
Clock(1)                                                  // error: Clock is an opaque entity, so it has no constructed value

// expected Never
Never.Some                                                // error: Never declares no variant Some
Void.Some                                                 // error: a Void is not a Never

// expected Array<Number>
[1, 2]                                                    // error: a list is written after its type's name, as in Array[1, 2]
Array(1)                                                  // error: Array is a list, so its value is written Array[<items>]
Array.Foo                                                 // error: Array is a list, so its value is written Array[<items>]
Array["a"]                                                // error at item 0: a String is not a Number
Array<Number>[1, "a"]                                     // error at item 1
Array<String>["a"]                                        // error: an Array<String> is not an Array<Number>

// expected Option<Number>
Option.Some("a")                                          // error in the payload: a String is not a Number
Option<String>.None                                       // error: an Option<String> is not an Option<Number>
Option<Number>.Some("a")                                  // error in the payload
Option<Number>.Some                                       // error: Some wraps one value
Option<Number>.None(5)                                    // error: None takes no payload
5                                                         // error: there is no implicit Option<Number>.Some
Some(5)                                                   // error: this is a wrapper of an entity named Some
null                                                      // error: no variable null

// expected Option<Option<Number>>
Option<Option<Number>>.Some(5)                            // error in the payload: 5 is not an Option<Number>
Option<Option<Number>>.Some(Option<String>.None)          // error in the payload: an Option<String> is not an Option<Number>

// expected Result<Option<Number>, String>
Result<Option<Number>>.Ok(Option.None)                    // error: Result takes 2 type arguments; they are written all or none

// expected Id<User>
Id<Post>("u1")                                            // error: an Id<Post> is not an Id<User>

// expected Result<Number, Never>
Result<Number, Never>.Err(1)                              // error in the payload: 1 is not a Never
Result<Number, String>.Ok(1)                              // error: a Result<Number, String> is not a Result<Number, Never>

// expected Result<Option<Number>, String>
Result<Option<Number>, String>.Ok(Option<Number>.Some(1e309))   // error in the payload of the payload: not finite

// expected T, in the selection set of field<T> T.t
T(1)                                                      // error: no constructed value is a T
T.Foo                                                     // error: T declares no variant Foo
```

## Variables

A variable fits only its exact type. Never fits only Never: it is not a subtype of anything.

```text
field Root.Example(n: Number, c: Cursor, o: Option<Number>, b: Box<Number>, h: Handle<Number>, r: Result<User, Never>, x: Never) {
  takesNumber(n)                                          // fits
  takesString(c)                                          // error: a Cursor is not a String
  takesOptionNumber(o)                                    // fits
  takesOptionNumber(Option<Number>.Some(n))               // fits
  takesOptionNumber(n)                                    // error: a Number is not an Option<Number>
  takesNestedOption(Option<Option<Number>>.Some(o))       // fits
  takesNestedOption(o)                                    // error: an Option<Number> is not an Option<Option<Number>>
  takesBoxString(b)                                       // error: a Box<Number> is not a Box<String>
  takesHandleString(h)                                    // error: a Handle<Number> is not a Handle<String>
  takesArrayNumber(Array<Number>[n, 7])                   // fits
  takesRange(Range { from: n, to: 46 })                   // fits
  takesResultNever(r)                                     // fits
  takesResultString(r)                                    // error: a Result<User, Never> is not a Result<User, String>
  takesNever(x)                                           // fits
  takesString(x)                                          // error: a Never is not a String
  takesResultString(Result<User, String>.Err(x))          // error in the payload: a Never is not a String
  takesNumber(missing)                                    // error: Example declares no missing
}
```

## Field declarations

The type after `to` is the type of the record that the selections under the field read. It is a full type: it can apply generic types and use the field's type parameters, from both lists. A field with no `to` leads to an anonymous entity, as today.

```text
field Root.president(number: Number) to President
field Root.Nothing()                                      // no parameters
field Size.label                                          // on an enum
field Cursor.decode                                       // on a struct
field Clock.now                                           // on an opaque entity
field String.uppercase to String                          // on a built-in entity, as any other entity
field Number.double to Number
field Boolean.not to Boolean
field<T> Page<T>.contains(item: T)                        // on every Page
field Page<Number>.sum                                    // only on Page<Number>
field<T> Array<T>.length                                  // on every Array
field<T, E> Result<T, E>.isOk                             // T and E are in the parent, and nothing else uses them
field<T, E> Result<Option<T>, E>.isPresent                // only on a Result whose first type argument is an Option
field<T> Result<T, T>.either                              // only on a Result whose two type arguments are equal
field<T> Result<T, Never>.value to T                      // only on a Result that cannot be an Err
field<T> T.describe                                       // on every type
field Root.printId<T>(id: Id<T>)                          // T is the field's own: the selection supplies it
field<T> T.asOk<E> to Result<T, E>                        // T comes from the parent, E from the selection
field<T> Option<T>.isSome
field<T> Page<T>.first to Option<T>                       // a parent type parameter in the type after to
field Root.firstPage to Page<Number>                      // a generic type applied after to
field<T> T.identity to T                                  // a type parameter alone after to
field User.impossible to Never                            // allowed: its function can never construct the record
```

```text
field Page.count                                          // error: Page takes 1 type argument
field Page<T>.count                                       // error: Entity T is not defined (type parameters are written after field)
field<T> Cursor<T>.count                                  // error: Cursor takes no type arguments
field<T, T> Result<T, T>.both                             // error: T is declared twice
field<Cursor> Page<Cursor>.count                          // error: a type parameter has the name of a type
field<T> Page<Number>.total                               // error: T is declared after field and is not in the parent
field<T> Page<T>.add<U>                                   // error: U is declared after the name and is in no parameter type and not after to
field<T> T.asOk<T> to Result<T, T>                        // error: T is declared twice
field<T> Page<T>.add(x: U)                                // error: Entity U is not defined
field Root.president(number: Int)                         // error: Entity Int is not defined
field Root.president(number: Number, number: String)      // error: number is declared twice; the field keeps number: Number and is valid otherwise
field Root.president(number: Number, number: String, number: Boolean)   // error at index 1 and at index 2
field<T> T.asOk<T, T> to Result<T, T>                     // error at index 1 and at index 2: the index counts T after field, then the field's own
field Root.paint(size: Size.Compact)                      // error: Size.Compact is a value, not a type
field User.x to Page                                      // error: Page takes 1 type argument
field User.x to Page<T>                                   // error: Entity T is not defined
field<T> Page<T>.x to Result<T>                           // error: Result takes 2 type arguments
field<T> T.x to T<Number>                                 // error: a type parameter takes no type arguments
field User.x to Size.Compact                              // error: Size.Compact is a value, not a type
```

Two fields of one name are an error when one record type could match both parents. The check unifies the two parents (first-order unification, each field's type parameters renamed apart, repeated type parameters bound to equal types, with the occurs check), and the error names both fields and the common record type, the unifier applied to the parent. Fields of one name on different entities never overlap.

```text
field Option<Cursor>.after
field Option<Range>.after                                 // fits: no record is both an Option<Cursor> and an Option<Range>

field<T> Option<T>.after
field Option<Cursor>.after                                // error: overlaps on Option<Cursor>

field<T, E> Result<T, E>.x
field Result<String, Foo>.x                               // error: overlaps on Result<String, Foo>

field<T> Result<T, Foo>.y
field Result<String, Bar>.y                               // fits: Foo and Bar differ

field<T> Result<T, T>.z
field Result<String, Foo>.z                               // fits: T cannot be both String and Foo

field<T> Result<T, String>.w
field<U> Result<Number, U>.w                              // error: overlaps on Result<Number, String>

field<T> Result<T, Option<T>>.v
field<U> Result<Option<U>, U>.v                           // fits: only an infinite type matches both (occurs check)

field<T> T.describe
field User.describe                                       // error: overlaps on User

field Option<Cursor>.x
field<T> Option<T>.x                                      // error: overlaps on Option<Cursor>
field Option<Range>.x                                     // fits: the field with an error does not exclude it

field<T> Option<T>.x
field<T> Option<T>.x                                      // error: overlaps on Option<T>, the earlier parent as written

field<T> Box<T>.x
field<U> Box<Option<U>>.x                                 // error: overlaps on Box<Option<U>>: U keeps its name, because the record names no earlier U

field<T, U> Result<T, U>.x
field<T, V> Result<V, Option<T>>.x                        // error: overlaps on Result<T, Option<T'>>: the later T keeps its suffix, because the record names the earlier T

field Root.x(a: Int)                                      // error: Entity Int is not defined
field Root.x                                              // error: overlaps on Root: the first declaration wins although it has an error

field Gone.x                                              // error: Entity Gone is not defined
field<T> T.x                                              // fits: a field whose parent does not resolve overlaps nothing

field Size.label
field Cursor.label                                        // fits: different entities

struct User { name: String }
field User.name                                           // fits: a record key is not a selectable
```

```text
// fields next to a field with an error
field Root.broken(x: Int)                                 // error: Entity Int is not defined
field Root.fine                                           // valid: the error of broken leaves it valid
field<T> T.describe                                       // valid: the earlier of two overlapping fields
field User.describe                                       // error: overlaps on User, so a selection of describe on a User selects T.describe
field A.x                                                 // error, with struct A(Int) declared: the declaration of A has an error

field Root.president(number: Number, number: String)      // error: number is declared twice
field Root.Calls {
  president(1)                                            // fits: president takes the one parameter number: Number
}

field Root.x(a: Int)                                      // error: Entity Int is not defined
field Root.x                                              // error: overlaps on Root
field Root.Selects {
  x                                                       // error: a field named x has an error in its declaration
}

field Root.Uses {
  broken                                                  // error: a field named broken has an error in its declaration
  unconverted                                             // error, where a field declaration of unconverted has a parse error: a field named unconverted has an error in its declaration
}
```

The parent key of a field replaces each parent type parameter by its position in the order in which the parent first names it, and says whether the field is on every type, on every application of its parent's name, or on some applications.

```text
field<A, B> Result<B, A>.swap                             // key: Result applied to positions 0 and 1, as for field<A, B> Result<A, B>.isOk; general: Result
field User.name                                           // general: User
field String.uppercase to String                          // general: String
field Option<Cursor>.after                                // specific: Option applied to Cursor
field<T> Result<T, T>.either                              // specific: Result applied to positions 0 and 0
field<T> T.describe                                       // every type
```

## Selections

A selection writes only the field's own type arguments, the list after its name. The parent's type parameters come from matching the parent against the record's type, which is written where the record comes from: the parent of the enclosing field, or the type after `to` of the enclosing selection. Nothing else gives a record type, and a parameter is never selected into. The record under a selection has the type after `to`, with both lists of type parameters replaced.

```text
field Root.ints to Page<Number>
field Root.names to Page<String>
field Root.maybe to Option<Cursor>
field Root.ranged to Option<Range>
field Root.pairs to Result<Number, Number>
field Root.mixed to Result<Number, String>
field Root.greeting to String

field Root.Gallery(user: Id<User>, post: Id<Post>) {
  president(1)
  president()                                             // error: number is not passed
  president(1, 2)                                         // error: president takes 1 argument
  printId<User>(user)                                     // the parameter is an Id<User>
  printId<User>(post)                                     // error: an Id<Post> is not an Id<User>
  printId(user)                                           // error: printId takes 1 type argument (a selection has no expected type to take it from)
  ints {                                                  // the record is a Page<Number>
    contains(5)                                           // T = Number from the record's type Page<Number>
    contains("a")                                         // error: a String is not a Number
    contains<Number>(5)                                   // error: contains declares no type parameters of its own
    sum                                                   // Page<Number>.sum
    describe                                              // T = Page<Number>
    asOk                                                  // error: asOk takes 1 type argument
    asOk<String> {                                        // the record is a Result<Page<Number>, String>
      isOk                                                // T = Page<Number>, E = String
      value                                               // error: value is on Result<T, Never>, and this record's type is Result<Page<Number>, String>
    }
    asOk<Never> {                                         // the record is a Result<Page<Number>, Never>
      value {                                             // the record is a Page<Number>
        sum
      }
    }
    first {                                               // the record is an Option<Number>
      isSome                                              // T = Number
      sum                                                 // error: sum is on Page<Number>, and this record's type is Option<Number>
    }
    identity {                                            // the record is a Page<Number>
      sum
    }
  }
  names {
    contains("a")                                         // T = String
    sum                                                   // error: sum is on Page<Number>, and this record's type is Page<String>
  }
  maybe {
    after                                                 // Option<Cursor>.after: its parent equals the record's type
  }
  ranged {
    after                                                 // Option<Range>.after, the other field of the name
  }
  pairs {
    either                                                // T = Number: both type arguments are Number
  }
  mixed {
    either                                                // error: either is on Result<T, T>, and Number and String differ
  }
  firstPage {                                             // the record is a Page<Number>
    sum
  }
  greeting {                                              // the record is a String
    uppercase                                             // String.uppercase
  }
}

field<T> Page<T>.Summary(item: T) {
  contains(item)                                          // item is a T
  contains(5)                                             // error: no literal is a T
  contains(Option<T>.Some(item))                          // error: an Option<T> is not a T
  contains(Option.Some(item))                             // error: an Option is not a T
  describe                                                // T.describe on a Page<T>
  sum                                                     // error: sum is on Page<Number>, and this record's type is Page<T>
  first {                                                 // the record is an Option<T>
    isSome
  }
}

field<A, B> Result<A, B>.Pairs {
  either                                                  // error: either is on Result<T, T>, and A and B differ
}

field<A> Option<A>.F {
  after                                                   // error: after is on Option<Cursor> and Option<Range>, and this record's type is Option<A>
}
```

## TypeScript

Every struct and every generic enum, one without variants included, carries a required type-only brand, `{ readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn] }`, its name then each type argument as the parameter and the result of a function type, intersected with its type. A type argument in both positions makes the brand invariant in it. `nominal` is a type-only `unique symbol` that the runtime package exports. A wrapper of a payload whose entity has a primitive TypeScript form in `BUILT_INS` (`String`, `Number` or `Boolean`) is that primitive with the brand. Every other wrapper is `{ kind, value }` with the brand, and a record is its `kind` and then its keys by name, with the brand. An enum that is not generic has no brand and is a union of plain objects, one per variant by name. No generated type or value follows the order of the declaration. No object literal has the brand, so TypeScript that a user writes builds a value of a struct or a generic enum with the runtime's `brand<T>(value)`, which takes the value without its brand. `as` stays possible. A value written in an iso literal converts to plain data with the JavaScript shape of its type, because the brand exists only in the type.

```text
String                          -> string
Boolean                         -> boolean
Number                          -> number
Array<Number>                   -> ReadonlyArray<number>
Option<Number>                  -> Option<number>
Clock                           -> Clock

entity Clock                    -> type Clock = typeof Clock__entity
entity Handle<T>                -> type Handle<T> = ReturnType<typeof Handle__entity<T>>
struct Cursor(String)           -> type Cursor = string & { readonly [nominal]: readonly ['Cursor'] }
struct Score(Number)            -> type Score = number & { readonly [nominal]: readonly ['Score'] }
struct Flag(Boolean)            -> type Flag = boolean & { readonly [nominal]: readonly ['Flag'] }
struct Id<T>(String)            -> type Id<T> = string & { readonly [nominal]: readonly ['Id', (value: T) => T] }
struct Box<T>(T)                -> type Box<T> = { readonly kind: 'Box'; readonly value: T } & { readonly [nominal]: readonly ['Box', (value: T) => T] }
struct Range { from: Number, to: Number }
                                -> type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: readonly ['Range'] }
struct Empty {}                 -> type Empty = { readonly kind: 'Empty' } & { readonly [nominal]: readonly ['Empty'] }
enum Size { Compact, Full }     -> type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' }
enum Filter { All, Between(Range) }
                                -> type Filter = { readonly kind: 'Filter.All' } | { readonly kind: 'Filter.Between'; readonly value: Range }
enum Option<T> { Some(T), None }
                                -> type Option<T> = ({ readonly kind: 'Option.None' } | { readonly kind: 'Option.Some'; readonly value: T }) & { readonly [nominal]: readonly ['Option', (value: T) => T] }
enum Result<T, E> { Ok(T), Err(E) }
                                -> type Result<T, E> = ({ readonly kind: 'Result.Err'; readonly value: E } | { readonly kind: 'Result.Ok'; readonly value: T }) & { readonly [nominal]: readonly ['Result', (value: T) => T, (value: E) => E] }
enum Tagged<T> { Only }         -> type Tagged<T> = { readonly kind: 'Tagged.Only' } & { readonly [nominal]: readonly ['Tagged', (value: T) => T] }
enum Never {}                   -> type Never = { readonly kind: 'Never'; readonly value: never }
enum Void {}                    -> type Void = { readonly kind: 'Void'; readonly value: never }
enum NoValue<T> {}              -> type NoValue<T> = { readonly kind: 'NoValue'; readonly value: never } & { readonly [nominal]: readonly ['NoValue', (value: T) => T] }

Id<User> and Id<Post>           -> neither assignable nor comparable to the other
Option<number> and Option<string>
                                -> neither assignable nor comparable to the other
Option<Cursor> and Option<string>
                                -> neither assignable to the other: the brand is invariant in T, so a Cursor that is a string does not make an Option<Cursor> an Option<string>
NoValue<number> and NoValue<string>
                                -> neither assignable to the other
Result<number, Never> and Result<number, string>
                                -> a Result<number, Never> is not assignable to a Result<number, string>
Size and Density                -> neither assignable to the other: their kinds differ
Never and Void                  -> neither assignable to the other
Never and string                -> a Never is not assignable to a string
{ kind: 'Never', value: 1 }     -> not a Never: no value has the type never

Cursor("abc")                   -> 'abc'
Score(1)                        -> 1
Flag(true)                      -> true
Size.Compact                    -> { kind: 'Size.Compact' }
Filter.Between(Range { from: 1, to: 16 })
                                -> { kind: 'Filter.Between', value: { kind: 'Range', from: 1, to: 16 } }
User { name: "x" }              -> { kind: 'User', name: 'x' }
Range { to: 16, from: 1 }       -> { kind: 'Range', from: 1, to: 16 }: kind first, then the keys by name
Range { from: n, to: 2 }        -> { kind: 'Range', from: n, to: 2 }: the variable n in place
Box<Number>(1)                  -> { kind: 'Box', value: 1 }
Option<Number>.Some(5)          -> { kind: 'Option.Some', value: 5 }
Option.None, expected Option<Number>
                                -> { kind: 'Option.None' }
Option.Some(Option.None), expected Option<Option<Number>>
                                -> { kind: 'Option.Some', value: { kind: 'Option.None' } }
Id("u1"), expected Id<User>     -> 'u1'
Result<Number, Never>.Ok(1)     -> { kind: 'Result.Ok', value: 1 }
Array<Number>[1, 2]             -> [1, 2]

// hand-written TypeScript, with
// type Unbranded<T> = T extends string ? string : T extends number ? number : T extends boolean ? boolean : T extends unknown ? Omit<T, typeof nominal> : never
// declare function brand<T extends { readonly [nominal]: unknown }>(value: Unbranded<T>): T
const a = brand<Cursor>('abc')                                       // fits
const b = brand<Cursor>(1)                                           // error: a number is not a string
const c: Cursor = 'abc'                                             // error: the brand is missing
const d: PostId = cursor                                            // error: a Cursor is not a PostId (struct PostId(String))
const e: number = score + 1                                         // fits: a branded number is a number (struct Score(Number))
const f: Option<number> = { kind: 'Option.None' }                   // error: the brand is missing
const g = brand<Option<number>>({ kind: 'Option.None' })             // fits
const h = brand<Option<number>>({ kind: 'Option.Some', value: 'a' }) // error: a string is not a number
const i = brand<Option<number>>({ kind: 'Option.Bogus' })            // error: no such variant
const j: Option<string> = g                                         // error: an Option<number> is not an Option<string>
const k: Option<number> = brand({ kind: 'Option.Some', value: 5 })   // fits: brand takes T from the expected type
const l = brand<Range>({ kind: 'Range', from: 1, to: 2, by: 3 })     // error: Range has no key by
const m: Size = { kind: 'Size.Large' }                              // error: no such variant
const n = { kind: 'Option.None' } as Option<number>                 // fits: as stays possible

field Root.president(number: Number)
                                -> parameters: readonly [number: number]
field Root.Gallery(user: Id<User>, after: Option<Cursor>)
                                -> parameters: readonly [user: Id<User>, after: Option<Cursor>], in the order of the declaration
field Root.Nothing()            -> parameters: readonly []
field<T> Page<T>.contains(item: T)
                                -> parameters: readonly [item: T], in types generic over T
contains(5) on a Page<Number>   -> the type argument number: the generated reader writes Page__contains<number>
field Root.president(number: Number) to President
                                -> the record type is President
field<T> T.asOk<E> to Result<T, E>
                                -> the record type is Result<T, E>, in types generic over T and E
```

## Printing

```text
Either<Array<Option<Number>>, Result<String, Cursor>>     // prints as written
```

## Parsing

```text
Option<Option<Number>>                                    // >> closes both
Option<Number>.Some(5)                                    // a value may start with a type
Size . Compact                                            // Size.Compact
-0                                                        // negative zero
01                                                        // error: leading zero
.5                                                        // error
- 1                                                       // error: the minus sign belongs to the number
(1)                                                       // error: parentheses do not group values
entity entity                                             // an opaque entity named entity: no name is reserved
struct A(Number) struct B(Number)                         // error: an iso literal holds one declaration
Result<Number, String,>                                   // a trailing comma is allowed in every list
Option<Number>.Some { value: 5 }                          // error: a variant takes its payload in parentheses
```
