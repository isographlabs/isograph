# Directives that transform a field at build time

A directive on a field can transform the function of the field when the project is built. Upstream's `@component` is essentially such a transform. An author can define any number of these directives, and they just work.

That goal is decided. Everything below is a proposal or an open question, and nothing is implemented.

## Example

Today, the function of a component receives a cell and returns a component that reads the cell:

```tsx
export const PetCard = iso(`
  field Pet.PetCard {
    name
  }
`)(({ data }) => () => {
  const pet = useCell(data);
  return <strong>{pet.name}</strong>;
});
```

With `@component`, the author writes only the component, and it receives plain data:

```tsx
export const PetCard = iso(`
  field Pet.PetCard @component {
    name
  }
`)(({ data: pet }) => <strong>{pet.name}</strong>);
```

A field that selects `PetCard` receives the same component in both cases.

Upstream does this for `@component`: a wrapper around the function of the author reads the data, subscribes to it and passes the plain data on (`libs/isograph-react/src/core/componentCache.ts` and `libs/isograph-react/src/react/useReadAndSubscribe.ts`). The directive is a part of upstream's compiler, and an author cannot define another one.

i2 has no `@component`. Its compiler has a fixed list of directives. On a field, `@disposable` is the only one that changes what the function returns.

## Proposal: a transform is a TypeScript function

A transform receives the function of the author and returns a function that the field could have without the directive. For `@component`:

```tsx
export const component =
  <D, P, S>(
    render: (input: {
      readonly data: D;
      readonly parameters: P;
      readonly self: S;
    }) => ReactNode,
  ) =>
  ({
    data,
    parameters,
    self,
  }: {
    readonly data: ReadonlyCell<D>;
    readonly parameters: P;
    readonly self: S;
  }) =>
  () =>
    render({ data: useCell(data), parameters, self });
```

The generated plan applies the transform where it uses the function of the field:

```ts
field: component(PetCard),
```

The runtime needs no change, because it receives an ordinary function. The compiler has to do two things for the types:

- The function of the author is checked against the parameter of the transform, and not against the input of the field.
- The type of the field is what the transformed function returns.

## Independent choices

- Who defines a directive: an author in an `iso` literal, a plugin, or both. A plugin can define everything that an author can write in iso, so a directive of an author implies one of a plugin.
- What a transform can change: only the function, or also the selection set, the parameters and the target of the field. The proposal covers only the function.
- What a transform receives: only the function, or also facts about the field, such as its name and its selection set.
- Whether a directive has arguments, as in `@component(name: "Card")`.
- Where a directive can be: only on a declaration of a field, or also on a selection, a type or a `fn`.

## Open questions

1. In which order do several transforms on one field run? If they run from right to left, `@a @b` is `a(b(f))`. The function of the author is then checked against the parameter of `b`.
2. Can `@disposable` be defined as such a transform? It changes how the runtime treats the value, so a function around the field is not enough today.
3. Does a transform say that the function of the field can run before its data is there? A component can, and a function that computes a value from its data cannot. This is an open question of [one-cell-per-selection-set.md](../runtime/one-cell-per-selection-set.md#open-questions) too.
4. Can TypeScript infer the type of `data` for the function of the author through a generic transform? This is not tested.
