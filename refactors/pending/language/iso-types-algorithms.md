# Iso type algorithms

The algorithms that the iso type design needs, at a high level. The design is [iso-types.md](iso-types.md), and the cases are [iso-types-examples.md](iso-types-examples.md). Nothing here infers a type: every type that a check uses is written somewhere in the source.

## 1. Parse

Tokenize, match brackets, and consume the grammar, as the iso parser does. The result is written syntax: declarations, types and values with names as written. Parsing resolves no name and rejects only malformed text.

## 2. Resolve a written type

Input: a written type and a scope. The scope holds the type parameters in scope, the built-in types and the declared entities.

- Look up the name. A type parameter in scope comes first, then a built-in type, then a declared entity. A name that none of them holds is an unknown-name error.
- Compare the number of type arguments with what the name takes. A type parameter takes none.
- Resolve each type argument the same way, recording the path for errors.

Output: a resolved type. It is a built-in type, an entity applied to resolved type arguments, or a type parameter.

## 3. Validate declarations

Input: every `entity`, `struct` and `enum` declaration.

- Build the namespace: a name declared twice, or a built-in name declared, is an error.
- For each declaration:
  - Type parameters: a duplicate is an error, and so is one with the name of a type.
  - Resolve every type in the payload, the record keys and the variants with the declaration's type parameters in scope (step 2).
  - A duplicate record key or a duplicate variant is an error.

No cycle check and no check of which type parameters are used. Recursion through any declaration is allowed.

## 4. Validate field declarations

Input: every `field` declaration, and the namespace from step 3.

- Type parameters (`field<T, E>`): a duplicate is an error, and so is one with the name of a type.
- Resolve the parent with those type parameters in scope (step 2). The parent is a type: an applied entity, a built-in, or a bare type parameter (`field<T> T.describe`).
- Resolve every parameter type with the same scope.
- Every type parameter must appear in the parent. A selection binds the type parameters by matching the parent (step 6), so a type parameter outside the parent would never have a value.
- A parameter declared twice is an error.

## 5. Check overlap

Input: the parents of all field declarations that share a name.

- Group the declarations by field name. Within a group, compare two declarations when both parents have the same head entity, or when either parent is a bare type parameter.
- Two parents overlap when one record type could match both. Rename the type parameters of the two parents apart, then run first-order unification on the two parents, with an occurs check. They overlap when a unifier exists.
- An overlapping pair is an error naming both declarations.

Consequence: a selection of a name on a record of a given type matches at most one declaration (step 6).

## 6. Resolve a selection

Input: the type of the record that the selection is on, and the selected name.

- The candidates are the declarations of that name whose parent has the record's head entity, and the declarations whose parent is a bare type parameter.
- Match each candidate's parent against the record type. This is one-way matching: the parent's type parameters bind to parts of the record type, a type parameter that appears twice binds to equal types, and everything else must be equal. A type parameter in the record type (inside a generic field) matches only a parent type parameter.
- No match is an error ("`sum` is only on `Page<I32>`"). Step 5 guarantees that there is never more than one match.

Output: the declaration and the substitution from its type parameters to types.

Where the record type comes from:
- the entrypoint's entity, or the parent of the field whose selection set holds the selection
- the `to` entity of the enclosing selection
- the type of a variable that the selection selects into (`ints { ... }` where `ints: Page<I32>`)

Today `to` names an entity without type arguments, so a record reached through `to` has a generic entity's type only once full types after `to` exist.

## 7. Check arguments

Input: a selection's arguments, the declaration and substitution from step 6, and the variables in scope (the enclosing field's parameters, with their resolved types).

- Compare the number of arguments with the number of parameters.
- For each argument, the expected type is the parameter's type after the substitution. Check the value against it (step 8).

## 8. Check a value

Input: a value, an expected resolved type, and the variables in scope. Output: errors with paths (item index, record key, payload).

- A variable: look it up, and it fits when its type equals the expected type (step 9).
- A literal against a type parameter, or against an opaque entity: error.
- A string, `true` or `false`, an integer or a float: compare it with the built-in type. An integer must lie in the type's range, and a float must be finite and, for `F32`, at most `f32::MAX`.
- A list against `Array<T>`: check each item against `T`.
- `Name(v)` or `Name { ... }` against a struct `Name<args>`: substitute the args into the struct's payload, then check the payload, or check that the record has exactly the declared keys and check each value.
- `E.V` or `E.V(v)` against an enum `E<args>`: find the variant, check that a payload is written exactly when the variant has one, substitute the args and check the payload.

The recursion follows the value, which is finite, so it terminates for every recursive type.

## 9. Type equality and substitution

- Equality: two resolved types are equal when they are the same built-in, the same entity with pairwise equal type arguments, or the same type parameter.
- Substitution: replace each type parameter with its type, recursively.

These are the only relations between types. There is no subtyping, no promotion and no variance.

## 10. Convert to TypeScript

- A type converts by its structure: built-ins to native types, an applied entity to its alias applied to the converted arguments, a type parameter to the same name.
- A declaration converts to a type alias: a struct to `{ kind, value }`, an enum to a union of `{ kind: 'E.V', value? }`, and an opaque entity to `typeof X__entity` or `ReturnType<typeof X__entity<...>>`.
- A generic struct or enum also carries all of its type arguments in a property that exists only in the type: `readonly [typeArguments]?: [T1, ..., Tn]`, intersected with the union for an enum. `typeArguments` is a type-only `unique symbol` that the runtime package declares. Every generic struct and enum gets it, whether or not a value contains the type parameters, so TypeScript tells applications apart by every type argument, as type equality does (step 9). `Id<User>` and `Id<Post>` are not assignable or comparable to each other, and neither are an `Option<number>` and an `Option<string>` that both hold `None`. A fresh object literal fits any application.
- A field's parameters convert to a labeled tuple of the converted parameter types. A field with type parameters converts to generic TypeScript types.
- A literal argument converts to the JavaScript value that its expected type describes. An integer is a `number` or a `bigint` according to its type, and a nominal value is a `{ kind, value }` object.
