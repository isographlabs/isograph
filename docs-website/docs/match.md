# Enums and `match`

An enum is a type with several variants. A selection of a member or of a field whose type is an enum can select different fields for each variant.

The examples use this enum from [Types and fields](./fields.md):

```iso
enum Stay @description("Where the pet is now.") {
  AtHome
  Boarding(Kennel) @description("The pet stays with us.")
}
```

## `match`

`match` in front of a selection replaces its selection set with one arm for each variant:

```tsx title="src/pets/StayNote.tsx"
import { iso } from '../__isograph/iso';

export const StayNote = iso(`
  field Pet.StayNote => {
    name
    match stay {
      AtHome => {}
      Boarding => {
        number
        pickupTime {
          weekday
        }
      }
    }
  }
`)(({ data }) => {
  return function StayNoteComponent() {
    switch (data.stay.kind) {
      case 'Stay.AtHome':
        return <p>{data.name} is at home.</p>;
      case 'Stay.Boarding':
        return (
          <p>
            {data.name} is in kennel {data.stay.value.number} until{' '}
            {data.stay.value.pickupTime.weekday}.
          </p>
        );
    }
  };
});
```

- The selection set of an arm is on the payload of its variant. `number` is a member of `Kennel`, and `pickupTime` is a field on it.
- The value has a `kind` and a `value`. The `kind` is the name of the enum, a dot and the name of the variant, such as `Stay.Boarding`. The `value` holds what the arm selects. After a check of `kind`, TypeScript knows the type of `value`.
- An arm that selects nothing is `{}`, and its `value` is an empty object. A variant without a payload, such as `AtHome`, usually has this arm.
- Every variant needs an arm. If you add a variant to the enum, the compiler reports each `match` that does not have an arm for it.

A `match` can have an alias, as in `now: match stay { ... }`, and the selection after `match` can have arguments.

A `match` is on the type of the field without the layers at the outside that a type in front of a selection set removes, up to the first layer that stays, and braces after a field are too. With `field Root.pet(id: String) to Cell<Async<Result<Pet>>>`, the `match` in `=> Cell* { match pet(id) { ... } }` is on `Async<Result<Pet>>`, and the one in `=> Cell* Async* { match pet(id) { ... } }` is on `Result<Pet>`. Without `Cell*` it is on the `Cell`, which has no variants, so it is an error.

### A `match` in an arm

If the payload is an enum too, an arm can contain another `match`. The inner `match` stands directly after `=>` and names no field, because it is on the payload. `Option<Stay>` has a payload in `Some`, and that payload is a `Stay`:

```ts title="src/pets/nextStay.ts"
import { applyDirectly, brand } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Option, Stay } from '../__isograph/types';

export const nextStay = iso(`
  field Pet.nextStay to Option<Stay> => {
    stay
  }
`)(({ data }) =>
  applyDirectly(
    data.stay.kind === 'Stay.Boarding'
      ? brand<Option<Stay>>({
          kind: 'Option.Some',
          value: { kind: 'Stay.AtHome', value: null },
        })
      : brand<Option<Stay>>({ kind: 'Option.None', value: null }),
  ),
);

export const plan = iso(`
  field Pet.plan => {
    match nextStay {
      None => {}
      Some => match {
        AtHome => {}
        Boarding => {
          number
        }
      }
    }
  }
`)(({ data }) => {
  if (data.nextStay.kind === 'Option.None') {
    return 'No change is planned.';
  }
  switch (data.nextStay.value.kind) {
    case 'Stay.AtHome':
      return 'The pet goes home.';
    case 'Stay.Boarding':
      return `The pet moves to kennel ${data.nextStay.value.value.number}.`;
  }
});
```

### The wildcard

`_` stands for every variant that has no arm. It has to be the last arm. A wildcard is an error if every variant already has an arm.

```ts title="src/pets/isBoarding.ts"
import { iso } from '../__isograph/iso';

export const isBoarding = iso(`
  field Pet.isBoarding => {
    match stay {
      Boarding => {}
      _ => {}
    }
  }
`)(({ data }) => data.stay.kind === 'Stay.Boarding');
```

The arm of a wildcard can select only fields that are declared for every type, such as `field<T> T.describe`. This also holds if the wildcard stands for a single variant.

With a wildcard, the compiler no longer reports a variant that you add later.

## `when`

`when` selects from the payload of one variant. It stands in the selection set of the enum, next to other selections. Use it in a component that needs one variant and ignores the others:

```tsx title="src/pets/CallOwner.tsx"
import { iso } from '../__isograph/iso';

export const CallOwner = iso(`
  field Pet.CallOwner => {
    owner {
      when Some {
        name
        phone
      }
    }
  }
`)(({ data }) => {
  return function CallOwnerComponent() {
    const owner = data.owner.Some;
    return owner == null ? (
      <p>This pet has no owner.</p>
    ) : (
      <a href={`tel:${owner.phone}`}>Call {owner.name}</a>
    );
  };
});
```

- The value has one key for each `when`, with the name of the variant. An alias changes the key, as in `owner: when Some { name }`.
- The key is `null` if the value has another variant.
- The compiler does not check that every variant has a `when`.
- A selection set can contain several `when`, and also fields that are declared on the enum.

## Which one to use

Use `match` if the component shows something for each variant. Use `when` if the component needs only one variant, as with `Option<T>`.

## Data for one variant

Isograph constructs the fields in an arm of a `match`, or under a `when`, only if the value has that variant. A field that sends a request sends nothing for the other variants. [Data-driven dependencies](./data-driven-dependencies.md) uses this in a news feed.
