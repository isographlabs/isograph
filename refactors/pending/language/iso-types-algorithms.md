# Iso type algorithms

The algorithms of the iso type design, at a high level. The design and the crates are [iso-types.md](iso-types.md), and the cases are [iso-types-examples.md](iso-types-examples.md). Nothing here infers a type: every type that a check uses is written somewhere in the source, a selection's parent type parameters come from matching, which reads the record's written type, and a value that leaves its type arguments out takes those of the expected type, which is written where the value appears.

## 1. Parse

In `isograph_parser` (iso-types-integration.md, #1204). Tokenize with `logos`, match brackets into groups, split each group into chunks at its separators, and consume the grammar over the chunks. `<` and `>` are brackets. The parse is a spanned AST, which the `written` module converts to the written forms of `iso_types`: declarations, types and values with names as written. Parsing resolves no name and rejects only malformed text. A number keeps its text, and a value keeps the type it writes before its payload.

## 2. Resolve a written type

Input: a written type, the type parameters in scope, and a function from an entity name to the number of type arguments it takes.

- Look up the name. A type parameter in scope comes first, then `String`, `Boolean`, `Number` and `Array`, then a declared entity, `Option`, `Result` and `Never` included. A name that none of them holds is an unknown-name error.
- Resolve each type argument the same way, with its index prepended to the path of each of its errors.
- When the name and every argument resolve, compare the number of arguments with what the name takes. A type parameter, `String`, `Boolean` and `Number` take none, and `Array` takes one.

Output: an `IsoType`, which is a built-in, an entity applied to types, or a type parameter. Otherwise every error, each with its path of type argument indices.

## 3. Validate declarations

Input: every `entity`, `struct` and `enum` declaration.

- Build the namespace from the built-in enums and the declarations. A built-in name declared is an error, and so is a name declared earlier. Neither declaration is validated further.
- For each remaining declaration:
  - Type parameters: a repeated one is an error, and so is one with the name of a built-in type or of an entity.
  - A record key named `kind` is an error, because the TypeScript object of a record holds its `kind` next to its keys.
  - Resolve the wrapper's payload, each record key's type and each variant's payload with the declaration's type parameters in scope (step 2).
  - A repeated record key or variant is an error.
- Sort the errors by declaration index.

No cycle check and no check of which type parameters are used. Recursion through any declaration is allowed, and an enum may have no variants.

## 4. Validate field declarations

Input: every `field` declaration, and the declarations from step 3.

- Type parameters: across both lists, a repeated one is an error, and so is one with the name of a type.
- Resolve the parent with the parent type parameters in scope, and each parameter type and the type after `to` with both lists in scope (step 2).
- Each parent type parameter must be a name in the written parent. Each own type parameter must be a name in a written parameter type or in the written type after `to`.
- A repeated parameter is an error.
- Overlap: for each pair of valid fields of one name, rename the later field's parent type parameters apart (a `'` suffix until no name is shared) and unify the two parents. A parent type parameter of either field unifies with any type, a bound one is followed to its binding, a repeated one must unify with equal types, and binding a type parameter to a type that holds it fails (the occurs check). A unifier is an error on the later field that names the earlier one and the earlier parent with the unifier applied.

The overlap check leaves at most one field of a name whose parent a given record type matches, so a selection's one-way matching (step 6) finds at most one field.

## 5. Resolve a selection and check its arguments

Resolution, in `Fields::resolve_selection`. Input: the type of the record, the selection, and the scope of the enclosing field (its type parameters, and its parameters with their types). The selection's arguments are not read.

- The candidates are the fields of the selection's name. None is an unknown-field error.
- Match each candidate's parent against the record type (step 6). No match is a parent-mismatch error that names every candidate's parent.
- The selection writes as many type arguments as the field's own type parameters. Resolve each in the enclosing scope (step 2).
- The substitution maps each parent type parameter to its binding and each own type parameter to its type argument.

Output: the index of the field, the type of each parent type parameter and then of each own type parameter, each parameter of the field with its type after the substitution, and the type after `to` after the substitution.

Argument check, in `Declarations::check_arguments`. Input: the scope, the parameters that resolution returned, and the selection's arguments.

- Check each argument against the parameter at its position (step 7).
- A parameter without an argument is an error, and so are arguments beyond the parameters.

A wrong argument does not affect the resolution, so the nested selection set resolves against the returned record type whether or not the arguments fit.

Where the record type comes from:
- the parent of the field whose selection set holds the selection, or the entity of an entrypoint
- the record type that resolving the enclosing selection returned

## 6. Match a parent against a record type

One-way matching. Input: the parent pattern, the record type and an empty map of bindings.

- A parent type parameter that is not yet bound binds to the record type at its position. One that is bound must equal it, so `Result<T, T>` matches `Result<Number, Number>` and not `Result<Number, String>`.
- `String`, `Boolean` and `Number` match themselves. `Array<p>` matches `Array<r>` when `p` matches `r`. An entity matches the same entity when each type argument matches, left to right, with the bindings threaded through.
- A type parameter of the enclosing field in the record type matches a parent type parameter (which binds to it) or the same type parameter, and nothing else. `Page<Number>` does not match `Page<T>`.

## 7. Check a value

Input: a value, an expected type, and the scope. Output: errors with paths of steps (item index, record key, payload).

- A variable: look it up in the scope. It fits when its type equals the expected type (step 8).
- A string, `true` or `false`, or a number: its type is `String`, `Boolean` or `Number`, and it fits when that equals the expected type. A number against `Number` then reads the text as JavaScript's `Number()` does: a float must be finite, and an integer must equal its `Number` exactly.
- A list without its type's name: an error, because a list is written `Array[1, 2]`.
- A list or a constructed value that writes all of its type arguments: resolve the written type in the scope (step 2) and compare it with the expected type. A written type with some but not all of the arguments fails to resolve with an argument-count error.
- A list or a constructed value that leaves its type arguments out (always the case for a type that takes none): its type name must be the expected type's name, the name of an entity, a built-in type or a type parameter without its arguments. The value's type is then the expected type, arguments included. Nothing is solved: the expected type passes down. A name that is not the expected type's name is a name-mismatch error when it names a type, and an unknown-name error otherwise.
- Then check the payload against that type:
  - `Array<T>` and a list: check each item against `T`.
  - A wrapper struct and a wrapped payload: check the payload against the declared type with the entity's type arguments substituted.
  - A record struct and record entries: a repeated key, a key the struct does not declare, and a declared key that is not written are errors, and each other entry is checked against its declared type with the type arguments substituted.
  - An enum and a variant: an undeclared variant, a payload on a unit variant and no payload on a payload variant are errors, and a payload is checked against the variant's type with the type arguments substituted.
  - Any other combination is a shape error, and an opaque entity takes no literal at all.

The recursion follows the value, which is finite, so it terminates for every recursive type.

## 8. Type equality and substitution

- Equality: two types are equal when they are the same built-in, the same entity with pairwise equal type arguments, or the same type parameter.
- Substitution: replace each type parameter that the substitution holds with its type, recursively. A type parameter it does not hold stays.

These are the only relations between types. There is no subtyping, no promotion and no variance, and `Never` equals only `Never`.

## 9. Convert to TypeScript

In `iso_types_typescript`.

- A type converts by its structure: `String`, `Boolean` and `Number` to `string`, `boolean` and `number`, `Array<T>` to `ReadonlyArray<T>`, a struct or an enum to its alias applied to the converted arguments, an opaque entity to `typeof X__entity` or `ReturnType<typeof X__entity<...>>`, and a type parameter to its name.
- A declaration converts to a type alias. A wrapper of a payload written `String`, `Number` or `Boolean` is that primitive, any other wrapper is `{ kind; value }`, and a record is `{ kind; ...keys }`. An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, an enum without variants is `{ kind: 'E'; value: never }`, and an opaque entity is the type of its export.
- Every struct and every generic enum intersects its type with the brand `{ readonly [nominal]: ['Name', T1, ..., Tn] }`, its name then all of its type arguments, so TypeScript tells types and applications apart by name and by every type argument, as equality does (step 8). An enum that is not generic has no brand.
- A value converts with the type it was checked against (step 7), which carries the type arguments that the value left out. A struct value and a value of a generic enum are `make<T>(...)` around the payload: the primitive itself for a primitive wrapper, `{ kind, value }` for any other wrapper and for a variant, `{ kind, ...keys }` for a record. A nested value converts with its payload's, key's or item's type, which `Declarations::applied_shape` gives with the type arguments substituted. A value of an enum that is not generic is the plain object, a list is an array, and a literal is its text (a string single-quoted).
- A field's parameters convert to a labeled tuple of the converted parameter types. The types that use a field's type parameters are generic over the parent type parameters, then the field's own.
