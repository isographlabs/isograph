# Unwrapping fields

An unwrap is a type before a selection, such as `Async*` in `Async* nextVisit { date }` and in `=> Async* { ... }`. It removes this type from the selected fields and puts it once around all of them. A component then waits once for the values of several fields.

The examples use the types from [Types and fields](./fields.md#types) and three fields that send requests:

```iso title="src/data/visit.iso"
struct Visit {
  date: String
  reason: String
}
```

```ts title="src/data/clinic.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Option, Pet, Visit } from '../__isograph/types';
import { loaded } from './latestRecord';
import { request } from './request';

export const lastWeight = iso(`
  field Pet.lastWeight to Cell<Async<Result<Number>>> @disposable
`)(({ self }) => {
  const [wrapper, cancel] = request<number>(`/api/pets/${self}/weight`);
  return [applyDirectly(loaded(wrapper)), cancel];
});

export const nextVisit = iso(`
  field Pet.nextVisit to Cell<Async<Result<Option<Visit>>>> @disposable
`)(({ self }) => {
  const [wrapper, cancel] = request<Option<Visit>>(`/api/visits/${self}`);
  return [applyDirectly(loaded(wrapper)), cancel];
});

export const patient = iso(`
  field Root.patient(id: PetId) to Cell<Async<Result<Option<Pet>>>> @disposable
`)(({ parameters: { id } }) => {
  const [wrapper, cancel] = request<Option<Pet>>(`/api/patients/${id}`);
  return [applyDirectly(loaded(wrapper)), cancel];
});
```

[Fetching data](./external-data-sources.md#a-request) contains `request`, and [Pagination](./pagination.md#the-field) contains `loaded`. The fields of the [GraphQL plugin](./plugins/graphql.md) have such types too.

## A field without an unwrap

Without an unwrap, the component receives the value of each field with its whole type:

```tsx title="src/pets/VisitDate.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const VisitDate = iso(`
  field Pet.VisitDate => {
    nextVisit
  }
`)(({ data }) => {
  // data: { nextVisit: ReadonlyCell<Async<Result<Option<Visit>>>> }
  return function VisitDateComponent() {
    const visit = readAsync(useCell(data.nextVisit));
    if (visit.kind === 'Result.Err') {
      return <p>The visit did not load.</p>;
    }
    if (visit.value.kind === 'Option.None') {
      return <p>No visit is planned.</p>;
    }
    return <p>Next visit: {visit.value.value.date}</p>;
  };
});
```

- A `Cell` holds a value that can change. `useCell` returns the current value and renders the component again after each change.
- An `Async` is `Async.Pending` while the value is loading, and then `Async.Ready`. `readAsync` returns the value of an `Async.Ready`. For an `Async.Pending`, it suspends the component until the cell changes, and React shows the fallback of the nearest `Suspense`.
- A `Result` is `Result.Err` if the request failed, and otherwise `Result.Ok`.
- An `Option` is `Option.None` if there is no value, and otherwise `Option.Some`.

The `value` of `Ready`, `Ok` and `Some` holds the next type. The types of `data` in this guide are the generated ones without `readonly`.

The component that renders `VisitDate` puts a `Suspense` around it. The name of the pet stays visible while the visit is loading:

```tsx title="src/pets/PetSchedule.tsx"
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';

export const PetSchedule = iso(`
  field Pet.PetSchedule => {
    name
    VisitDate
  }
`)(({ data: { name, VisitDate } }) => {
  return function PetScheduleComponent() {
    return (
      <>
        <h2>{name}</h2>
        <Suspense fallback={<p>Loading…</p>}>
          <VisitDate />
        </Suspense>
      </>
    );
  };
});
```

The `Suspense` has to be around the component that calls `readAsync`. A `Suspense` that this component returns itself has no effect on it.

## One check for several fields

This component needs the last weight, the next visit and the owner of a pet. It unwraps all four types:

```tsx title="src/pets/VisitReminder.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const VisitReminder = iso(`
  field Pet.VisitReminder => Cell* Result* Async* Option* {
    name
    lastWeight
    nextVisit {
      date
    }
    owner {
      phone
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<Option<{
  //   lastWeight: number;
  //   name: string;
  //   nextVisit: { date: string };
  //   owner: { phone: string };
  // }>>>>
  return function VisitReminderComponent() {
    const reminder = useCell(data);
    if (reminder.kind === 'Result.Err') {
      return <p>The reminder did not load.</p>;
    }
    const loaded = readAsync(reminder.value);
    if (loaded.kind === 'Option.None') {
      return <p>There is nobody to remind.</p>;
    }
    const { name, lastWeight, nextVisit, owner } = loaded.value;
    return (
      <a href={`tel:${owner.phone}`}>
        {name} ({lastWeight} kg) has a visit on {nextVisit.date}.
      </a>
    );
  };
});
```

- `Cell*` gives the component one cell, so it calls `useCell` once. The cell gets a new value when one of the fields changes.
- `Result*` gives `Result.Err` as soon as one field failed.
- `Async*` gives `Async.Pending` until every field is ready, so the component calls `readAsync` once.
- `Option*` gives `Option.None` if one field has no value. Here that is a pet without a visit or without an owner.

An unwrap does not change a field without its type, such as `name`. Leave out an unwrap whose type no field has, because it puts its type around the value all the same. A type without an unwrap stays at its field. Without `Option*`, `nextVisit` and `owner` are an `Option`, and the component selects from them with [`match`](#match-and-when).

The braces after a field are on the type that is left. All four types of `nextVisit` are unwrapped, so its braces select from `Visit`. The same holds for a member of a struct. With a member `position: Cell<Position>`, `position { room }` selects from the `Position` in the cell.

If the type that is left is a list, the braces are on each item, and the value is an array. With a field `petsAfter` of the type `Cell<Async<Result<Array<Pet>>>>`, `Cell* Result* Async* { petsAfter(0, 20) { name } }` gives the value `{ name: string }[]` for `petsAfter`.

An unwrap does not delay a request. The requests for `lastWeight` and `nextVisit` start at the same time.

## Where an unwrap stands

An unwrap stands before any selection, and before the braces after the `=>` of a field. There is no line break between an unwrap and what it stands before.

### After the `=>` of a field

`VisitReminder` above has its unwraps there. They are around the whole `data`. Use this place if the component shows nothing until every field is there.

### Before a field

Unwraps before a field are for this field and for the fields in its braces. Use this place if something next to the field shows first. This component shows the name at once. `NextVisit` reads the field, so that only this part waits:

```tsx title="src/pets/NameAndVisit.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';

export const NameAndVisit = iso(`
  field Pet.NameAndVisit => {
    name
    Cell* Result* Async* Option* nextVisit {
      date
    }
  }
`)(({ data }) => {
  // data: {
  //   name: string;
  //   nextVisit: ReadonlyCell<Result<Async<Option<{ date: string }>>>>;
  // }
  function NextVisit() {
    const nextVisit = useCell(data.nextVisit);
    const visit =
      nextVisit.kind === 'Result.Ok' ? readAsync(nextVisit.value).value : null;
    return visit != null && <p>Next visit: {visit.date}</p>;
  }

  return function NameAndVisitComponent() {
    return (
      <>
        <h2>{data.name}</h2>
        <Suspense fallback={<p>Loading…</p>}>
          <NextVisit />
        </Suspense>
      </>
    );
  };
});
```

The key in `data` is the name of the field, as it is without an unwrap. Its value is the value of the field with the unwrapped types around it.

`NextVisit` shows nothing if the request failed or if the pet has no visit. The `value` of `None` is `null`.

If a page selects the same field several times, each selection needs an alias. Unwrap `Cell` once after the `=>` and the other types at each selection. Each `Weight` has a `Suspense` of its own, so the weight of one pet does not wait for the other pet:

```tsx title="src/pets/Scales.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import type { Root__Scales__param } from '../__isograph/entities/Root/fields/Scales/param_type';
import { iso } from '../__isograph/iso';

export const Scales = iso(`
  field Root.Scales => Cell* {
    makayla: Result* Async* Option* patient(PetId("p1")) {
      name
      lastWeight
    }
    mimi: Result* Async* Option* patient(PetId("p2")) {
      name
      lastWeight
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<{
  //   makayla: Result<Async<Option<{ lastWeight: number; name: string }>>>;
  //   mimi: Result<Async<Option<{ lastWeight: number; name: string }>>>;
  // }>
  return function ScalesComponent() {
    const { makayla, mimi } = useCell(data);
    return (
      <>
        <Suspense fallback={<p>Loading…</p>}>
          <Weight patient={makayla} />
        </Suspense>
        <Suspense fallback={<p>Loading…</p>}>
          <Weight patient={mimi} />
        </Suspense>
      </>
    );
  };
});

type Patients = ReturnType<Root__Scales__param['data']['getUnsafe']>;

function Weight({ patient }: { readonly patient: Patients[keyof Patients] }) {
  const loaded =
    patient.kind === 'Result.Ok' ? readAsync(patient.value).value : null;
  return (
    loaded != null && (
      <p>
        {loaded.name}: {loaded.lastWeight} kg
      </p>
    )
  );
}
```

### Before braces with an alias

Braces with an alias group fields that wait together. This component shows the name at once, and the weight and the visit together:

```tsx title="src/pets/PetHealth.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';

export const PetHealth = iso(`
  field Pet.PetHealth => {
    name
    health: Cell* Result* Async* Option* {
      lastWeight
      nextVisit {
        date
      }
    }
  }
`)(({ data }) => {
  // data: {
  //   health: ReadonlyCell<Result<Async<Option<{
  //     lastWeight: number;
  //     nextVisit: { date: string };
  //   }>>>>;
  //   name: string;
  // }
  function Health() {
    const health = useCell(data.health);
    const loaded =
      health.kind === 'Result.Ok' ? readAsync(health.value).value : null;
    return (
      loaded != null && (
        <p>
          {loaded.lastWeight} kg, next visit on {loaded.nextVisit.date}
        </p>
      )
    );
  }

  return function PetHealthComponent() {
    return (
      <>
        <h2>{data.name}</h2>
        <Suspense fallback={<p>Loading…</p>}>
          <Health />
        </Suspense>
      </>
    );
  };
});
```

### After the `=>` of a `fn`

A nested `fn` [loads fields on demand](./loadable-fields.md). Its call returns a pair of the unwrapped value and a cleanup:

```ts title="src/pets/healthLoader.ts"
import { iso } from '../__isograph/iso';

export const healthLoader = iso(`
  field Pet.healthLoader => {
    loadHealth: fn() => Cell* Result* Async* {
      lastWeight
      nextVisit
    }
  }
`)(({ data }) => {
  // data: {
  //   loadHealth: () => ItemCleanupPair<ReadonlyCell<Result<Async<{
  //     lastWeight: number;
  //     nextVisit: Option<Visit>;
  //   }>>>>;
  // }
  return data.loadHealth;
});
```

A top-level `fn` has the same form:

```ts title="src/pets/loadPatient.ts"
import { iso } from '../__isograph/iso';

export const loadPatient = iso(`
  fn(id: PetId) => Cell* Result* Async* Option* patient(id) {
    name
    lastWeight
  }
`);
```

### The order of the unwraps

The first unwrap is the outermost type of the value. Use the order `Cell* Result* Async* Option*`, and leave out what you do not need.

- `Cell*` stands before the unwrap of each type that is inside the `Cell`. `Async* Cell*` is an error for `lastWeight`.
- Enums can stand in any order, and the order decides what the component receives first. With `Result*` before `Async*`, it shows an error as soon as one field fails, and does not wait for the other requests.

## Unwrapping only some fields

An unwrap with a name in parentheses, such as `Async(*await)`, unwraps only the fields that have this name before them. You choose the name. This component waits for the weight, and the visit has its own “Loading…”:

```tsx title="src/pets/WeightFirst.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const WeightFirst = iso(`
  field Pet.WeightFirst => Cell* Result* Async(*await) {
    *await lastWeight
    nextVisit
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<{
  //   lastWeight: number;
  //   nextVisit: Async<Option<Visit>>;
  // }>>>
  return function WeightFirstComponent() {
    const health = useCell(data);
    if (health.kind === 'Result.Err') {
      return <p>The data did not load.</p>;
    }
    const { lastWeight, nextVisit } = readAsync(health.value);
    return (
      <p>
        {lastWeight} kg, next visit:{' '}
        {nextVisit.kind === 'Async.Pending'
          ? 'Loading…'
          : (nextVisit.value.value?.date ?? 'none')}
      </p>
    );
  };
});
```

`nextVisit` keeps its `Async` inside the unwrapped cell, so the component checks its `kind`. Do not pass it to `readAsync`. Its promise belongs to the field, and it does not resolve if the cell changes for another reason.

A field can have several names before it. The name next to the field is for its outermost type, and each name further left is for a type further in. Types that a `*` unwraps do not count. `*_` keeps the type at its place, so that a name can be for a type inside it:

```ts title="src/pets/healthWithNames.ts"
import { iso } from '../__isograph/iso';

export const healthWithNames = iso(`
  field Pet.healthWithNames => Cell* Result(*catch) Async(*await) {
    *catch *await lastWeight
    *catch *_ nextVisit
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<{
  //   lastWeight: number;
  //   nextVisit: Async<Option<Visit>>;
  // }>>>
  return data;
});
```

`*await` unwraps the `Async` of `lastWeight`, and `*catch` its `Result`. In `nextVisit`, `*_` keeps the `Async`, and `*catch` unwraps the `Result` in it.

## Nested selection sets

An unwrap also unwraps the fields in the braces of other fields. In `Scales` above, `Async*` unwraps `patient` and the `lastWeight` in its braces, so each group waits for both.

The fields of the items of a list are unwrapped too, and the list stays. With `Cell* Result* Async* { litter { pets { lastWeight } } }`, where `pets` is a member with an `Array<Pet>`, each item is `{ lastWeight: number }`, and the page waits for every pet. To show each pet as soon as its weight is there, select a component on it.

An unwrap does not change a component that you select. A component has the type `_`, and it reads its own fields. Unwraps around `patient(id) { VisitReminder }` therefore wait only for `patient`, and `VisitReminder` suspends by itself. Put a `Suspense` around `<VisitReminder />` in the page. If the only `Suspense` is around the page, and `patient` becomes another pet while `VisitReminder` waits for its fields, the page can keep showing the fallback.

If unwraps at two places around a field are of the same type, the nearest one unwraps the field:

```ts title="src/pets/separateVisit.ts"
import { iso } from '../__isograph/iso';

export const separateVisit = iso(`
  field Root.separateVisit(id: PetId) => Cell* Result* Async* Option* {
    patient(id) {
      name
      lastWeight
      Async* Option* nextVisit {
        date
        reason
      }
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<Option<{
  //   patient: {
  //     lastWeight: number;
  //     name: string;
  //     nextVisit: Async<Option<{ date: string; reason: string }>>;
  //   };
  // }>>>>
  return data;
});
```

The page waits for `patient` and `lastWeight`, and not for `nextVisit`. `Result*` stands only at the page, so a failed `nextVisit` gives `Result.Err` for the whole page.

### `match` and `when`

`match` and `when` are on the type that is left, as the braces are. Use [`match`](./match.md) for a type that one field handles by itself. Here a pet without a visit is no reason to hide its weight:

```tsx title="src/pets/WeightAndVisit.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const WeightAndVisit = iso(`
  field Pet.WeightAndVisit => Cell* Result* Async* {
    lastWeight
    match nextVisit {
      None => {}
      Some => {
        date
      }
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<{
  //   lastWeight: number;
  //   nextVisit:
  //     | { kind: 'Option.None'; value: Record<PropertyKey, never> }
  //     | { kind: 'Option.Some'; value: { date: string } };
  // }>>>
  return function WeightAndVisitComponent() {
    const health = useCell(data);
    if (health.kind === 'Result.Err') {
      return <p>The data did not load.</p>;
    }
    const { lastWeight, nextVisit } = readAsync(health.value);
    return (
      <p>
        {lastWeight} kg, next visit:{' '}
        {nextVisit.kind === 'Option.Some' ? nextVisit.value.date : 'none'}
      </p>
    );
  };
});
```

`when` stands in the braces of the field. `nextVisit { when Some { date } }` gives `{ Some: { date: string } | null }`.

Unwraps stand before the `match` or the `when`, as in `Cell* match nextVisit { ... }`, and names stand after the `match`, as in `match *await nextVisit { ... }`. An unwrap also unwraps the fields in the arms of a `match` and under a `when`, and a type inside the variant. With `Cell*`, the arm `Some` of an `Option<Cell<Pet>>` selects from the pet in the cell.

### A nested `fn`

An unwrap ends at a nested `fn`. The fields in the `fn` keep their types, and the names from outside do not exist there. Put unwraps after the `=>` of the `fn`, as `healthLoader` above does.

## Your own enums

`@unwrappable` makes an unwrap of your own enum possible. This enum says why the user must not see a value:

```iso title="src/data/access.iso"
enum Access<T> @unwrappable {
  Denied(String)
  Granted(T)
}
```

```ts title="src/data/records.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Access } from '../__isograph/types';
import { loaded } from './latestRecord';
import { request } from './request';

export const diagnosis = iso(`
  field Pet.diagnosis to Cell<Async<Result<Access<String>>>> @disposable
`)(({ self }) => {
  const [wrapper, cancel] = request<Access<string>>(`/api/diagnoses/${self}`);
  return [applyDirectly(loaded(wrapper)), cancel];
});

export const medication = iso(`
  field Pet.medication to Cell<Async<Result<Access<String>>>> @disposable
`)(({ self }) => {
  const [wrapper, cancel] = request<Access<string>>(`/api/medications/${self}`);
  return [applyDirectly(loaded(wrapper)), cancel];
});
```

```tsx title="src/pets/MedicalRecord.tsx"
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const MedicalRecord = iso(`
  field Pet.MedicalRecord => Cell* Result* Async* Access* {
    diagnosis
    medication
  }
`)(({ data }) => {
  // data: ReadonlyCell<Result<Async<Access<{
  //   diagnosis: string;
  //   medication: string;
  // }>>>>
  return function MedicalRecordComponent() {
    const record = useCell(data);
    if (record.kind === 'Result.Err') {
      return <p>The record did not load.</p>;
    }
    const access = readAsync(record.value);
    if (access.kind === 'Access.Denied') {
      return <p>{access.value}</p>;
    }
    const { diagnosis, medication } = access.value;
    return (
      <p>
        {diagnosis}: {medication}
      </p>
    );
  };
});
```

If one field is `Access.Denied`, the value is this `Access.Denied` with its text. The enum needs one type parameter and two variants. One variant holds the type parameter, and the other one does not contain it.

If the other variant holds an `InfalliblePromise<Unit>`, as `Pending` of `Async<T>` does, an unwrap of the enum after `Cell*` replaces the promise of the field with one that resolves when the cell gets another value. A component can wait for this promise, whichever of the unwrapped fields changes first.

## Errors

- ``Field `Cell<Async<Result<Option<Visit>>>>.date` is not defined.`` is the error of `=> { nextVisit { date } }`. The braces are on a type that no unwrap has removed. Unwrap each type in the message, as in `=> Cell* Result* Async* Option* { nextVisit { date } }`. If only an `Option` is left, `match` works too.
- `... is an opaque entity, so it has no variants to match.` is the error of `=> { match nextVisit { ... } }`. The `match` is on the `Cell`. Add `Cell*`.
- `` `Result<Option<Visit>>` declares no variant `Pending`. `` is the error of an arm `Pending` in `=> Cell* Async* { match nextVisit { ... } }`. `Async*` has already unwrapped the `Async`. Write the arms `Err` and `Ok`, or remove `Async*`.
- `` `Async*` does not fit `Cell<Async<Result<Number>>>`. `` is the error of `=> Async* { lastWeight }` and of `=> Async* Cell* { lastWeight }`. The `Async` is inside a `Cell`, so write `Cell* Async*`.
- `` `*catch` does not fit `Cell<Async<Result<Number>>>`. `` is the error of `=> Cell* Result(*catch) Async(*await) { *catch lastWeight }`. The name next to the field is for the `Async`. Write `*catch *await lastWeight`, or `*catch *_ lastWeight` to keep the `Async`.
- ``The name `*await` is not in scope.`` means that no unwrap around the field has this name. An unwrap outside of a nested `fn` does not count.
- ``Expected `Cell` or an enum with `@unwrappable`, found `Stay`.`` is the error of `=> Stay* { ... }`. Use `match` for an enum such as `Stay`.
- ``This selection needs an alias, like `details: ...`.`` is the error of `=> { Async* { nextVisit } }`. Braces have no name of their own. Write `visit: Async* { nextVisit }`, or `Async* nextVisit`.
- `Expected a selection, found nothing more.` means that nothing follows an unwrap in the same line.
- `Expected a selection set, like '{ name }' or '{}'` is the error of `=> Async* nextVisit`. Braces follow the `=>` of a field, as in `=> { Async* nextVisit }`.

[The detailed rules](./isograph-rules.md#unwraps) say exactly which unwrap is for which type.

## What does not work yet

- The types of `pet` and `pets` in [Fetching data](./external-data-sources.md#a-field-that-leads-to-a-record) do not state that the value is a `PromiseWrapper`. Do not use an unwrap on them or in their braces. The value is then wrong, and the compiler reports no error.
