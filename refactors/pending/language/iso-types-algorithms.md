# Iso type algorithms

The algorithms of the iso type design, at a high level. The design and the crates are [iso-types.md](iso-types.md), and the cases are [iso-types-examples.md](iso-types-examples.md). Nothing here infers a type: every type that a check uses is written somewhere in the source, a selection's parent type parameters come from matching, which reads the record's written type, and a value that leaves its type arguments out takes those of the expected type, which is written where the value appears.

## 1. Parse

In `isograph_parser` (iso-types-integration.md, #1224). Tokenize with `logos`, match brackets into groups, split each group into chunks at its separators, and consume the grammar over the chunks. `<` and `>` are brackets. The parse is a spanned AST, which the checks below read directly through memos keyed by name (iso-types.md, "Where the checks run"). Parsing resolves no name and rejects only malformed text. A number keeps its text, `NumberLiteralText`, and the check parses it where `Number` is expected. A value keeps the type it writes before its payload.

## 2. Resolve a written type

Input: a written type, the type parameters in scope, and a function from an entity name to the number of type arguments it takes, or to the fact that its declaration has an error.

- Look up the name. A type parameter in scope comes first, then the first definition of the name, from `source_entity_definitions`: the entries of `BUILT_INS` (`String`, `Number`, `Boolean`, `Array`, `Option`, `Result` and `Never`) come before every declaration, and a declaration of one of their names is a later definition. A name of a declaration with an error is an invalid-declaration error, and a name that none of them holds is an unknown-entity error. One function does this lookup for every reader of a name.
- Resolve each type argument the same way.
- When the name and every argument resolve, compare the number of arguments with the arity of the name's first definition, the number of its type parameters. A type parameter takes none, so a type parameter written with arguments is an error.

Output: an `IsoType`, which is an entity applied to types or a type parameter. Otherwise every error of the name and of the arguments, each at the span of its node, or nothing more when a slot under the type did not parse, because the parse error reports it.

## 3. Validate declarations

Input: the first declaration of a name, which `entity_declaration` reads; a declaration whose literal's item parsed is a definition of its name, whatever the parse errors under the name.

- The definitions of a name are its entry of `BUILT_INS`, then its declarations in source order, and the first definition is the one in the namespace. Each later definition is the error of every later definition, "Entity `X` is defined more than once.", with the first definition as its related location when the first definition has one, and it is not validated further.
- For each remaining declaration:
  - Type parameters: the first of a name wins, and each later one of that name is an error at its span. One with the name of an entity, built-in or declared, is an error, once per distinct name.
  - Resolve the wrapper's payload, each record key's type and each variant's payload with the declaration's type parameters in scope (step 2).
  - A record key or a variant that repeats the name of an earlier one in its list is an error at its span, one error for each later occurrence.
  - A payload in parentheses that does not hold exactly one type is an error.
- A part that did not parse is an error of the declaration's own. A name resolves to `InvalidDeclaration` when an entity with an error of its own is reachable from it through the names in the types of the declarations, itself included, so that a declaration that names an invalid one is invalid too. `entity_validity` walks that graph inside one memo, because a memo that read the validity of each name it names would read itself through a recursive declaration. Inside the declaration of `A`, a type that names `B` reports `InvalidDeclaration` when such an entity is reachable from `B` without passing `A`.
- Each error is at the span of its node, and the errors of a file are reported literal by literal.

No cycle check and no check of which type parameters are used. Recursion through any declaration is allowed, and an enum may have no variants.

## 4. Validate field declarations

Input: every `field` declaration of one name, in source order (`fields_named`), and the declarations from step 3. A header part that did not parse is an error of the field, and the other parts are checked.

- Type parameters: across both lists, the parent type parameters then the field's own, each later one that repeats an earlier name is an error at its span. One with the name of a type is an error, once per distinct name.
- Resolve the parent with the parent type parameters in scope, and each parameter type and the type after `to` with both lists in scope (step 2).
- Each parent type parameter must be a name in the written parent. Each own type parameter must be a name in a written parameter type or in the written type after `to`.
- A parameter that repeats the name of an earlier parameter is an error at its span, and it is left out: the field keeps the first parameter of each name, the type of a later one is not resolved, and the error alone does not make the field invalid.
- Overlap: take every field whose parent resolves, with or without another error, in source order, and compare each with every earlier field of its name that has no overlap error itself. Rename the later field's parent type parameters apart (the suffix `'`, which no identifier ends in) and unify the two parents. A parent type parameter of either field unifies with any type, a bound one is followed to its binding, a repeated one must unify with equal types, when both sides are type parameters, the one of the later parent binds to the other, and binding a type parameter to a type in which it occurs fails (the occurs check). A unifier is the later-definition error on the later field, which names the earlier one and, when the parents differ, the earlier parent with the unifier applied. In that record, each type parameter of the later field that remains gets its own name back, unless the record names another type parameter with that name, in which case it keeps the suffix. A field with an overlap error does not exclude a later field, and an earlier field with another error still excludes a later one: the first declaration wins.
- The parent key of a field replaces each parent type parameter with its position in the order in which the parent first names it, so `Result<B, A>` and `Result<A, B>` have one key, `Result` applied to positions 0 and 1.
- The result is each declaration of the name with its key when its parent resolves, its overlaps, and every error at its node. A field is selectable when its header parsed, has no error other than a repeated parameter, and has no overlap. A type that names a declaration with an error is an error on the field.

The overlap check leaves at most one field of a name whose parent a given record type matches, so a selection's one-way matching (step 6) finds at most one field.

## 5. Resolve a selection and check its arguments

Resolution, in `resolve_selection`. Input: the type of the record, the selection, and the scope of the enclosing field (its type parameters, and its parameters with their types). The selection's arguments are not read.

- The candidates are the selectable fields of the selection's name. None is an invalid-field error when a field of the name has an error, and an unknown-field error otherwise.
- Match each candidate's parent against the record type (step 6). No match is an invalid-field error when a field of the name has an error, and otherwise a parent-mismatch error that names every candidate's parent.
- The selection writes as many type arguments as the field's own type parameters. Resolve each in the enclosing scope (step 2).
- The substitution maps each parent type parameter to its binding and each own type parameter to its type argument.

Output: the field, the type of each parent type parameter and then of each own type parameter, each parameter of the field with its type after the substitution, and the type after `to` after the substitution.

Argument check, in `check_arguments`. Input: the scope, the parameters that resolution returned, and the selection's arguments.

- Check each argument against the parameter at its position (step 7).
- A parameter without an argument is an error, and so are arguments beyond the parameters.

A wrong argument does not affect the resolution, so the nested selection set resolves against the returned record type whether or not the arguments fit.

Where the record type comes from:
- the parent of the field whose selection set holds the selection, or the record type that an entrypoint writes
- the record type that resolving the enclosing selection returned

## 6. Match a parent against a record type

One-way matching. Input: the parent pattern, the record type and an empty map of bindings.

- A parent type parameter that is not yet bound binds to the record type at its position. One that is bound must equal it, so `Result<T, T>` matches `Result<Number, Number>` and not `Result<Number, String>`.
- An entity matches the same entity when each type argument matches, left to right, with the bindings threaded through. A built-in entity is an entity, so `Array<p>` matches `Array<r>` when `p` matches `r`.
- A type parameter of the enclosing field in the record type matches a parent type parameter, which binds to it, and nothing else. `Page<Number>` does not match `Page<T>`.

## 7. Check a value

Input: a value, an expected type, and the scope. Output: the plan's value when the value has no problem and every slot under it parsed, and otherwise each problem at the span of its node.

- A variable: look it up in the scope. It fits when its type equals the expected type (step 8).
- A string, `true` or `false`, or a number: its type is the entity of the entry of `BUILT_INS` that its literal kind names (`String`, `Boolean` or `Number`), and it fits when that equals the expected type. An integer retains its text without an exactness check; JavaScript applies its ordinary rounding when evaluating the emitted literal. A float against `Number` is parsed as `f64` and must be finite, retaining the existing float policy.
- The checker accepts a list such as `[1, 2]` or `[]` when the enclosing parameter, record key, payload or array expects `Array<T>` and every item fits `T`. For any other expected type, the checker reports `LiteralMismatch` at the list.
- A constructed value that writes all of its type arguments: resolve the written type in the scope (step 2) and compare it with the expected type. A written type with some but not all of the arguments fails to resolve with an argument-count error.
- A constructed value that leaves its type arguments out (always the case for a type that takes none): look up its type name as step 2 does. The name must refer to the expected type, an entity or a type parameter without its arguments. The value's type is then the expected type, arguments included. Nothing is solved: the expected type passes down. A name that refers to another type is a name-mismatch error, and a name whose lookup fails has that error (unknown name, or invalid declaration).
- Then check the payload against that type. The shape of an entity comes from the entity that the lookup of the value's type name returned, with the type arguments substituted, so no name is looked up twice:
  - A wrapper struct and a wrapped payload: check the payload against the declared type with the entity's type arguments substituted.
  - A record struct and record entries: each later entry of a key that an earlier entry wrote is an error at its key, and its value is not checked; a key the struct does not declare and a declared key that is not written are errors, and each other entry is checked against its declared type with the type arguments substituted.
  - A variant: its type must be an enum. A variant of a struct or of a type parameter is an unknown-variant error, and a variant of an opaque entity, `String` and `Array` included, is a shape error. An undeclared variant, a payload on a unit variant and no payload on a payload variant are errors, and a payload is checked against the variant's type with the type arguments substituted.
  - Any other combination is a shape error: a constructed value of a type that does not take that form, a constructed value of `Array` (a list error), and a constructed value of another opaque entity or of a type parameter. No constructed value is a value of an opaque entity; only a literal of its kind is.
- A value with no problem gives the plan's value of it, in the same walk.

The recursion follows the value, which is finite, so it terminates for every recursive type.

## 8. Type equality and substitution

- Equality: two types are equal when they are the same entity with pairwise equal type arguments, or the same type parameter.
- Substitution: replace each type parameter that the substitution holds with its type, recursively. A type parameter it does not hold stays.

These are the only relations between types. There is no subtyping, no promotion and no variance, and `Never` equals only `Never`.

## 9. Convert to TypeScript

In `typescript_artifacts`, to its `module.rs` nodes.

- A type converts by its structure and by the TypeScript form of each entity, which is data of the entity's entry of `BUILT_INS`: `String`, `Boolean` and `Number` to `string`, `boolean` and `number`, `Array<T>` to `ReadonlyArray<T>`, every other entity (a struct, an enum, an opaque entity, `Option`, `Result` and `Never`) to its alias applied to the converted arguments, and a type parameter to its name. The conversion of a type reads no declaration.
- A declaration converts to a type alias. A wrapper of a payload whose entity has a primitive form (`String`, `Number`, `Boolean`) is that primitive, any other wrapper is `{ kind; value }`, and a record is `{ kind; ...keys }` with the keys by name. An enum is a union of `{ kind: 'E.V' }` and `{ kind: 'E.V'; value }`, one per variant by name, an enum without variants is `{ kind: 'E'; value: never }`, and the alias of an opaque entity is the type of its export, `typeof X__entity` or `ReturnType<typeof X__entity<...>>`.
- Every struct and every generic enum, one without variants included, intersects its type with the brand `{ readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn] }`, its name then each type argument as the parameter and the result of a function type, so TypeScript tells types and applications apart by name and by every type argument, as equality does (step 8). A type argument in both positions of the function type makes the brand invariant in it. An enum that is not generic has no brand.
- A record key named `kind` is a TypeScript host error, because the object of a record holds its `kind`.
- A checked value converts to JavaScript data from the plan's value, which holds the declared payload type of a wrapper. No value calls `brand`, because the brand exists only in the type: a wrapper whose declared payload has a primitive form is the primitive itself, any other wrapper and a variant are `{ kind, value }`, and a record is `{ kind, ...keys }` with its keys by name, whatever order the value or the struct writes them in. No generated type or value follows declaration order. A nested value converts the same way. A unit variant is `{ kind }`, a list is an array, a literal is its text (a string single-quoted), and a variable stays in place.
- A field's parameters convert to a labeled tuple of the converted parameter types. The types that use a field's type parameters are generic over the parent type parameters, then the field's own.
