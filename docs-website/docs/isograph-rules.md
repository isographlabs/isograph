# Detailed Isograph rules

This page is a list of exact rules for writing Isograph code. It is written for language models, and it also works as a reference for people. The linked pages explain the reasons.

## The most important rules

- Do not write GraphQL queries, fragments, `...` spreads, `$variables` or `!`. The plugin `graphql` makes the queries from the selections.
- These names do not exist: `entrypoint`, `@component`, `@loadable`, `@exposeField`, `useLazyReference`, `useResult`, `FragmentRenderer`, `IsographEnvironmentProvider`, `Environment`, `createNoopStore`.
- Import `iso` from the generated file `__isograph/iso`, under the name `iso`. Import the types of the entities from `__isograph/types`.
- Import `useCell` from `@isograph/react`. Import `applyDirectly`, `brand`, `wrapPromise` and `readAsync` from `@isograph/runtime`.
- Never edit a file in `__isograph`.
- Never import a field or a component that an `iso` literal declares. Select it by name in the selection set.
- Run `isograph compile` after a change, and then `tsc`. `isograph compile` ends after it has written the generated files. `isograph errors` does not wait for them, so `tsc` could read old files. The compiler does not check TypeScript types.

## Types

```iso
struct PetId(String) @description(
  "The server gives each pet an ID, such as p1."
)

struct Pet {
  id: PetId @id
  name: String
  photoUrl: String
  tagline: String
  stay: Stay
  owner: Option<Owner>
}
```

- `struct` and `enum` declarations go into `.iso` files or into `iso` literals. Such a literal is a statement of its own, without `export` and without a function: ``iso(`struct PetId(String)`);``. A `.iso` file cannot contain a `field`, an `entity` or a `fn`.
- The name of a type starts with an uppercase letter.
- The built-in types are `String`, `Number`, `Boolean`, `Array<T>`, `Cell<T>`, `InfalliblePromise<T>`, `Option<T>`, `Result<T>`, `Async<T>`, `Never`, `SourcePosition`, `Unit` and `Root`.
- `Option<T>` is a value that can be missing. There is no `null` in `iso`.
- `struct PetId(String)` is a string with its own type. In TypeScript, `brand<PetId>('p1')` creates one. An object literal for a struct or for an enum with type parameters also needs `brand`, such as `brand<Option<Owner>>({ kind: 'Option.None', value: null })`.
- A value of an enum is `{ kind: 'Stay.Boarding', value }` in TypeScript. A variant without a payload has `value: null`.
- `@id` marks the member that identifies a record. A struct has at most one.
- `@unwrappable` on an `enum` lets the enum be an unwrap. The enum has one type parameter `T` and two variants, as in `enum Access<T> @unwrappable { Denied(String), Granted(T) }`. The payload of one variant is `T`. The other variant has no payload, or a payload whose type does not contain `T`. If this payload is an `InfalliblePromise<Unit>`, an unwrap of the enum after an unwrap of `Cell`, as in `Cell* Async*`, replaces the promise of the field with one that resolves when the cell gets another value.
- A description is the directive `@description("...")`. It goes at the end of a member, a variant or a parameter. In a declaration, it goes at the end too, but before the `=>` of a `field` and before the opening brace of a `struct` or an `enum`.
- `//` and `/* */` are comments. In a `.iso` file they can stand before, between and after the declarations. In an `iso` literal they can stand only in front of a top-level `fn`.

[Types and fields](./fields.md) explains the declarations.

## Fields

```ts
export const pickupTime = iso(`
  field Kennel.pickupTime to Moment => {
    pickup
  }
`)(({ data }) => applyDirectly(new Date(data.pickup)));
```

- A literal selects a member of a struct by its name. Do not declare a field for it. A field with the name of a member is an error.
- A `field` literal must be exported: `export const x = iso(...)(...)`.
- The function must follow the literal directly.
- The name of the export can differ from the name of the field.
- A page, and a request that needs no record, go on `Root`. Every other field goes on the type of its record.
- Two fields of a type must not differ only in case, such as `Pet.card` and `Pet.Card`.
- A field cannot select itself on the same record. It can select itself on another record. If the type of its value then depends on the selected value, add a return type to the function.

The function receives `{ data, parameters, self }`.

- `data` is an object with what the field selects. It is `null` without a selection set.
- The value of a selected field can be a cell. Read it with `useCell` in a component, as in `useCell(data.taglineCell)`.
- `parameters` is an object with one property for each parameter: `({ parameters: { id } }) => ...`.
- `self` is the ID of the record if the struct has a member with `@id`. In `field Pet.x`, `self` is a `PetId`, so `self.name` is an error. Select `name` instead.
- `self` is the whole record if the type has no `@id`. It is `null` for a field on `Root`.

The function is not a component. Do not call hooks in it.

### With `to`

- `to Pet` means that other literals can select from the pet.
- `to Cell<Pet>` means that the value is a cell. Other literals can select from the pet in it with an unwrap of `Cell`, as in `=> Cell* { favoritePet { name } }`. The function returns the cell.
- If the type does not start with `Cell` and the function has the record already, it returns `applyDirectly(record)`.
- If the record arrives later, or if there are several records, the function returns an object with `mergedSelectionSet` and `readerSelectionSet`. Use the functions `promisedRecord` and `promisedRecords` from [Fetching data](./external-data-sources.md#a-field-that-leads-to-a-record).

### Without `to`

- The value is whatever the function returns, for example a component or a string.
- No literal can select from the value.

### `@disposable`

- The function returns a pair of the value and a cleanup: `[value, () => { ... }]`.
- Use it for everything that has to end, such as a request, a timer or a subscription.

## Components

```tsx
export const Avatar = iso(`
  field Pet.Avatar => {
    name
    photoUrl
  }
`)(({ data }) => {
  return function AvatarComponent() {
    return <img src={data.photoUrl} alt={data.name} width={48} />;
  };
});
```

- A component is a field without `to`. The function returns the component.
- A field without `to` has the type `_`, the part of a value whose type only TypeScript knows. `_` can also be a type argument after `to`, as in `to Async<Result<_>>`. It is an error in every other type.
- The inner function can use hooks and can take props.
- Do not pass data from a parent to a child as props if the child can select it. Use props for things that only the parent knows, such as a width or an event handler.
- In a list, give each child a `key`.

## Selections

```tsx
export const Banner = iso(`
  field Pet.Banner(width: Number) => {
    name
    small: croppedPhotoUrl(Crop { width: 320, height: 90 }, PhotoFormat.WebP)
    large: croppedPhotoUrl(Crop { width: width, height: 270 }, PhotoFormat.WebP)
  }
`)(({ data, parameters: { width } }) => {
  return function BannerComponent() {
    return (
      <img
        src={data.large}
        srcSet={`${data.small} 320w, ${data.large} ${width}w`}
        alt={data.name}
      />
    );
  };
});
```

- Two selections on one line need a comma.
- `small: croppedPhotoUrl(...)` gives the selection an alias. Two selections in one set must not have the same key. The keys `then` and `__proto__` are errors.
- Arguments go by position. `pet(id)` is right. `pet(id: id)` and `pet($id)` are errors.
- An argument is a parameter of the enclosing declaration or a constant such as `PetId("p1")` or `3`. A selection in a `fn` can use the parameters of that `fn` and of the field around it. [Parameters](./parameters.md#passing-arguments) lists all forms.
- Pass every argument, except for a parameter with `@global`. There are no default values.
- `details: { ... }` groups selections of the same record under one key. The alias is required.
- A member, or a field with `to`, that is selected without braces gives the whole value. A selection in braces on a `_` is an error.
- If the braces or the `match` after a field are on a list, they are on each item, and the selection gives an array. The same holds for the body of a `when` and for an arm of a `match`. They cannot select a field of the list itself, such as `field<T> Array<T>.size`.

### Enums

- `match stay { ... }` has one arm for each variant. The value has a `kind` and a `value`. The `value` of the arm `{}` is an empty object. `_ => {}` as the last arm covers the variants that remain.
- `when Some { ... }` selects from one variant. Its key is the name of the variant, `Some`. The value under the key is `null` if the record is another variant.

[Enums and `match`](./match.md) has an example of each.

### Unwraps

[Unwrapping fields](./unwrapping.md) is the guide with examples.

- An unwrap stands before a selection of any kind, as in `Cell* Async* nextVisit { date }`, `Cell* match nextVisit { ... }` and `details: Async* { name }`. It removes layers from this selection and from the fields in its braces.
- An unwrap also stands before the selection set after the `=>` of a field, and removes layers from the fields in it.
- `Async*` in `Async* nextVisit` is a starred unwrap.
- `Async(*await)` in `Async(*await) *await nextVisit` is an unwrap that introduces the name `await`.
- Only `Cell` and an enum with `@unwrappable` can be an unwrap. `Async`, `Result` and `Option` are enums with `@unwrappable`.
- The parentheses of an unwrap hold exactly one name. `Async(*await, *now)` is an error.
- An unwrap cannot introduce the name `_`. `Async(*_)` is an error.
- A name that an unwrap introduces cannot be introduced again by another unwrap before the same selection or by one inside this selection, also not in a nested `fn`.
- `*await name` is the field `name` with an entry before it. An entry is an introduced name or `*_`. A field can have several entries, as in `*catch *await name`.
- The unwraps before a field and before each selection around it are in scope, up to the nearest `fn`. An entry with a name that is not in scope is an error.
- The layers of a field are each `Cell`, each enum with one type argument and each list in its type, from the outside in, up to the first other type. `Cell<Async<Array<Pet>>>` has the layers `Cell`, `Async` and `Array`. A field without `to` has no layer. An enum is a layer only if each payload that contains its type parameter is the type parameter itself, as in `Ready(T)`. With `enum Fetched<T> { Failed, Done(Option<T>) }`, `Fetched<Pet>` is not a layer.
- The entry nearest to the field is for the outermost layer that is no list and that no star removes, and each further entry is for such a layer further in.
- An entry with a name removes its layer. `*_` keeps its layer.
- A starred unwrap that is in scope removes each layer of its type that has no entry. If unwraps of that type stand at several places, the nearest place decides whether a star removes such a layer.
- At a layer whose type is starred, an entry is for the layer only if it has a name that an unwrap of this type introduced. Otherwise the star removes the layer, and the entry, also `*_`, is for a layer further in.
- An entry without a layer is an error, and an entry with a name at a layer of another type is an error.
- A layer inside a `Cell` can be removed only if the `Cell` is removed by the same unwrap, as `Cell*` does for `Cell<Cell<String>>`, or by an unwrap that stands before it, at the same selection or at one further out. For an `Async` inside a `Cell`, write `Cell* Async* { ... }` and not `Async* Cell* { ... }`. The same holds if the selection stands in braces on the value in a `Cell`. Braces on a `Cell` that stays are not inside it, so `Async* { pet { slow } }` is valid with `field Root.pet to Cell<Pet>` and `field<T> T.slow to Async<Number>`.
- Braces and a `match` after a field are on its type without the lists and the unwrapped layers at the outside, up to the first layer of another type that stays. With `field Root.pet(id: String) to Cell<Async<Result<Pet>>>`, `=> Cell* Result* Async* { pet(id) { name } }` is valid, and the `match` in `=> Cell* Async* { match pet(id) { Err => {}, Ok => { name } } }` is on `Result<Pet>`. With `=> { pet(id) { name } }`, the braces are on the `Cell`, which has no field `name`.
- The body of a `when` and an arm of a `match` are on the payload in the same way. With `=> Cell* Result* { pet(id) { ... } }`, the braces are on `Async<Result<Pet>>`, and `when Ready { name }` in them is on `Pet`. The unwraps that are in scope where the `when` or the `match` stands remove the layers of the payload, also if the variant declares its type itself. With `enum Home { Inside(Cell<Pet>), Outside }` and `field Root.home to Home`, `=> Cell* { home { when Inside { name } } }` and `=> { home { Cell* when Inside { name } } }` select from the pet. In `=> Cell* { home { loadPet: fn() => { when Inside { name } } } }`, the braces after `Inside` are on the `Cell`.
- An unwrap also reaches the fields inside a list, and the list stays. A layer that is unwrapped in each item gives one layer around the selection that the unwrap stands before. With `field Root.pets to Cell<Async<Array<Pet>>>` and `field Pet.nickname to Cell<Async<String>>`, `Cell* Async* pets { nickname }` gives a `ReadonlyCell<Async<ReadonlyArray<{ nickname: string }>>>`. It is `Async.Pending` while one nickname is, and `Async.Ready` if the list is empty.
- Several unwraps can stand at one place, as in `details: Result(*catch) Async* { *catch name }`. No line break can stand between an unwrap and what it stands before, except inside the parentheses of an unwrap.
- An unwrap does not change the key. `Async* nextVisit` has the key `nextVisit`, and `next: Async* nextVisit` has the key `next`. Braces need an alias, with and without unwraps.
- The value of a selection with unwraps is its value without the removed layers, inside one layer for each unwrap, the first one outside. `Cell* Async* nextVisit`, with `nextVisit` of the type `Cell<Async<Visit>>`, gives a `ReadonlyCell<Async<Visit>>`. `Cell* match nextVisit { ... }` gives a `ReadonlyCell` of the value of the `match`, and `Cell* fn() => name` a `ReadonlyCell` of the function. With `=> Cell* Result* Async* { pet(id) { name } }`, `data` is a `ReadonlyCell<Result<Async<{ pet: { name: string } }>>>`. Its value is `{ kind: 'Result.Ok', value: { kind: 'Async.Pending', value } }` until the response arrives, and the inner `value` is a promise that resolves when `data` has another value. It never rejects. `Async* Result*` is also valid and gives `Async<Result<...>>`.
- The `when` in `=> Cell* Result* { pet(id) { when Ready { name } } }` loses the `Result` too. The key `Ready` is the object with `name`, or `null` while the `Async` is `Pending`.

### `fn` in a selection set

- `loadHistory: fn() => history` gives a function. The field is constructed when the component calls it.
- If the page also selects `history` on the same record without `fn`, a call returns the value that the page already has. Do not use this to request the field again. [Refetching](./refetching.md) shows how to do that.
- Give the selection an alias that starts with `load`.
- The function returns `[value, cleanup]`. Keep the pair in `useUpdatableDisposableClearableState` from `@isograph/react-disposable-state`, which runs the cleanup.
- Pass only the arguments of the `fn` to this function.

## `fn` literals

```ts
const loadPetPage = iso(`fn(id: PetId) => PetPage(id)`);
```

- A `fn` literal is the only way for the app to construct a field.
- The first argument of the call is an object with one property for each global of the page. It is `{}` if there is none. The parameters without `@global` follow: `loadPetPage({}, id)`.
- `cache: ResponseCache @global` declares a [global](./parameters.md#globals). The app passes it where it starts the page: `loadPetPage({ cache }, id)`. The function of the field reads it from `parameters`. No selection passes it, and the function of a `fn` in a selection set does not take it.
- In the literal that declares it, a global is a parameter like the others: a selection of that literal can pass it as an argument, as in `field Pet.Wide(width: Number @global) => { Banner(width) }`.
- All globals with one name that a page reaches must have the same type.
- The call returns `[value, cleanup]`. Call the cleanup exactly once, when the value is no longer used.
- Make the call outside of rendering, for example when the route changes.
- `fn(id: PetId) => { pet(id) { name } }` selects several fields. The value is an object.
- The selection must use every parameter of a `fn`. A `field` can leave a parameter to its function.

## Promises

- Give a field that loads a value the type `Cell<Async<Result<T>>>`. Its function returns `loaded(wrapPromise(promise))`. Copy `loaded` from [Pagination](./pagination.md#the-field). If the promise rejects, the value is `Result.Err`.
- Read an `Async` with `readAsync(value)` in a component inside a `<Suspense>`. It returns the payload of `Async.Ready`, and it throws the promise of `Async.Pending`, which suspends the component until the cell changes. It is not a hook. It does not accept the value of an arm `Pending => {}`, which has no promise.
- Call `readAsync` on the content of the cell of a field or of an unwrap such as `Cell* Result* Async*`. Do not call it on an `Async` that stays inside an unwrapped `Cell`, such as the one that `*_` keeps, because its promise does not resolve if the cell changes for another reason.

## The literal itself

- The argument of `iso` is one template literal without `${...}`.
- Write ``iso(`...`)`` with parentheses. The form without parentheses is an error.
- `isograph format` formats the literals.
