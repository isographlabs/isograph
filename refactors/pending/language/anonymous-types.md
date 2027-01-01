# Anonymous types

This doc is speculative. Nothing in it is approved, and nothing waits for it.

An anonymous type is a struct or an enum that is written where its type is needed, such as `foo: struct { bar: String }`. It differs from the anonymous entity of [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#entity), which is the result of a `field` without `to`.

[The presidents demo](../../../demos/presidents/src/data-layer/entities.iso) has the best case for it. Without the descriptions, this part of the demo compiles today:

```iso
enum DeathReason {
  Assassination(Assassination)
  Medical(Medical)
}

struct Assassination {
  assassin: Name
}

struct Medical {
  reason: String
}
```

Nothing else in the demo uses the names of the two structs. With anonymous structs, only the enum is left:

```text
// a sketch: each `{` after `struct` is a parse error today
enum DeathReason {
  Assassination(struct { assassin: Name })
  Medical(struct { reason: String })
}
```

The selection in `Term.Nameplate` stays the same, because a `match` arm writes the name of the variant and not the name of its payload.

## Where it can stand

The grammar has room everywhere. A type name must start with an uppercase letter, so `struct` and `enum` cannot be type names. After `to struct { … }`, the `=>` stands before the selection set.

- The payload of a variant is the most useful place, because the name of the struct often repeats the name of the variant.
- A member of a struct is useful for the same reason, as in `pageInfo: PageInfo`. This includes `Array<struct { … }>` and `Option<struct { … }>`.
- The type after `to` is useful for a field whose result is a small record, such as `field President.facts to struct { birthplace: String, funFact: String }`.
- A parameter gains little. `crop(width: Number, height: Number)` already does the work of `crop(size: struct { width: Number, height: Number })`. The struct only adds names at the call.
- The parent of a field and the type arguments of a selection gain nothing.

## Can only a literal provide a value?

This is true for arguments in iso if each anonymous type is its own type, and false in TypeScript in every case.

- A literal in an argument works. It is `{ width: 40, height: 50 }` in place of `Size { width: 40, height: 50 }`. Its members can be variables, as in `{ width: width, height: 50 }`.
- A variable fits only a parameter of an equal type. Whether two anonymous types can be equal is the question of the next section.
- The function of a field with `to` passes a plain object to `applyDirectly`. For a named struct, TypeScript requires `brand<Size>({ width: 40, height: 50 })`, because the generated type has a brand. An anonymous struct has no name for a brand, so the object needs no call of `brand`.
- The app passes a plain object to a top-level `fn` in the same way, and a component does so for a `fn` inside a field.
- A response contains the record as plain data. The runtime does not check it. The author states its type, as in `cache.fetch<President>(…)`, and the anonymous struct is a part of that type.

## When are two anonymous types equal?

Today a type is the name of an entity and its type arguments, and two types are equal if both are equal.

### Each place is its own type

`struct { width: Number }` in two places gives two types.

- A parameter with an anonymous type accepts literals only. `Term.Thumbnail(size: struct { … })` cannot pass `size` to `Term.crop(size: struct { … })`, and a top-level `fn` cannot pass its parameter on either. An author who wants this declares a name.
- Two fields cannot share a global with an anonymous type, because a page can reach only one type for each global.
- An anonymous type as a type argument of a selection or in the parent of a field equals no other type. `field Option<struct { … }>.x` has no record, so it should be an error.
- An error has to name the place, such as ``the type of `size` in `Term.crop` ``. The text of the type would be the same on both sides of the message.
- A member has one declaration. Go to definition, rename, descriptions and the check for duplicates work as for a named struct.
- TypeScript does not know the difference. Its types for the two places are equal, so TypeScript code can pass a value from one to the other.

### Types with equal members are equal

The order of the members and their descriptions do not count.

- Variables, type arguments and globals work without a name, and TypeScript agrees with iso.
- `IsoType` needs a second form that holds the members. Equality, substitution, the matching of parents and the keys of fields each need a case for it.
- A member has as many declarations as there are equal types. Today a second declaration of `Size.width` is an error, so the check for duplicates needs an exception. Hover has several descriptions to choose from.
- A rename of `width` in one place makes the type differ from the others. The rename has to change every equal type, or it has to be refused.
- An error prints the type in full, which is long for a struct with many members.

I recommend the first choice. The place can stand where `EntityType` has the name of an entity, so the code that compares types does not change, and the editor needs no exception. The rule for authors is that a type that two places share has a name. The cost is that a parameter with an anonymous type accepts only literals, and a parameter is the least useful of the places above.

## Literals

`{ bar: "x" }` is not ambiguous. A value in an argument cannot start with `{` today: the error is `Expected a value, found a group opened by '{'.` A selection set never stands inside the parentheses of an argument list. A person can still confuse `size: { width: 40 }`, a member of a literal, with `size: { width }`, a selection set with an alias.

The compiler needs the type of the parameter to check such a literal, and so do hover and completion on its keys, which read the written name today. A literal of a named struct keeps its name: `{ width: 40, height: 50 }` does not fit `Size`.

## What it cannot have

- It cannot have `@id`. The ID is the `self` of a field that is declared on the struct, and no field can be declared on a struct without a name.
- It cannot have fields of its own. A field such as `field<T> T.luckyNumber` still applies. Its `self` is the record, with the type `unknown`.
- It cannot refer to itself. It can refer to the declaration around it, as in `struct Tree { children: Array<struct { label: String, tree: Tree }> }`, and to the type parameters of that declaration.
- It cannot be a wrapper. The only purpose of `struct Cursor(String)` is to give a string a type with a name.

## Anonymous enums

`when` and `match` would work, because they write only the names of the variants. Two other things depend on the name of the enum.

The first is `kind`. The value of `Neighbor.Predecessor` is `{ kind: 'Neighbor.Predecessor', value: null }`. For `side: enum { Predecessor, Successor }` there are two options:

- `kind: 'Predecessor'` is short. The type of `selectVariant` in the runtime requires a dot in `kind`, so it changes. The prefix is also what tells two enums apart in TypeScript, because an enum without type parameters has no brand.
- `kind: 'Root.neighbor.side.Predecessor'` contains the place. A rename of the parameter then changes the data that a response has to contain.

The second is the literal. `Predecessor` alone parses as a variable, so the literal needs a new form such as `.Predecessor`.

I recommend to leave anonymous enums out. The name of an enum is part of its values, so it is never only noise.

## TypeScript and the editor

The generated type contains the members in place. In `types.ts`, the variant `DeathReason.Medical` has `readonly value: { readonly reason: string }` in place of `readonly value: Medical`. TypeScript code that needs a name for the payload writes `Extract<DeathReason, { kind: 'DeathReason.Medical' }>['value']`. The execution plan does not change, because the step of a member contains only the name of the member.

Hover on a member shows its type and description, and go to definition on a use of the member leads to the place. The type has no name to hover, to go to or to rename.

## Without a new feature

A named struct next to its use does everything above and costs one name, which must be unique in the project. The name is only noise if all of these hold:

- One place uses the type.
- The name says no more than the name of the variant or member.
- No field is declared on the type.
- No TypeScript file imports it.

In the demo, `Assassination`, `Medical`, `Resignation`, `Death` and `PageInfo` meet all four. A payload with one member can also drop the struct, as in `Medical(String)`, which compiles today. A reader then has no member to select and needs a field on `String` to read the text.

## Open

- Are five names in a demo of this size enough reason for the feature? The alternative costs a few lines for each and no work in the compiler.
- Is it allowed in a parameter? To exclude parameters takes an extra rule and error. To allow them gives authors a parameter that no variable fits. I recommend to allow them, and to refuse an anonymous type only in the parent of a field.
- Is a payload written `Medical(struct { reason: String })` or `Medical { reason: String }`, as in Rust? The second is shorter and is also a parse error today, but it serves only payloads.
