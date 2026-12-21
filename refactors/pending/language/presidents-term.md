# The presidents demo displays a Term record

The Gallery, Lineage and Mount Rushmore views show the same years for every president. A component can read the starting year and the ending year separately. A single year such as `1841` appears once.

Upstream wraps the promise and returns the cleanup with it in `isograph/demos/disposable-state-ajax-demo/src/components/api.ts:29–37`. The generic type there describes JSON from an external URL. In i2, every route in `demos/presidents/src/data-layer/fakeEndpoint.ts:323–340` returns a known `FakePresident | null`. The endpoint can expose that result directly. The data layer uses the same promise conversion as `demos/presidents/src/data-layer/promisedRecord.ts:19–25`. Requests for the president, either neighbor and each predecessor in the lineage use the same conversion.

## Prefactor for the endpoint

The endpoint returns the type that `respond` provides. The timer, rejection path, cancellation and log order stay unchanged. Before, each field supplies a type argument and the endpoint asserts that the body has that type.

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, before
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>>
```

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, after
export function fetchDisposable(
  url: string,
): ItemCleanupPair<PromiseWrapper<FakePresident | null>>
```

The constructor changes from `new Promise<T>` to `new Promise<FakePresident | null>`. The body changes from `const body = respond(url) as T;` to `const body = respond(url);`. The return pair uses `wrapPromise(promise)` in place of `wrapPromise<T>(promise)`.

```ts
// from demos/presidents/src/data-layer/fields.ts, before
const [wrapper, cancel] = fetchDisposable<typeof President | null>(
  `/presidents/${number}`,
);
```

```ts
// from demos/presidents/src/data-layer/fields.ts, after
const [wrapper, cancel] = fetchDisposable(`/presidents/${number}`);
```

The same change applies to `Root.predecessor`, `Root.successor` and `President.predecessor` with their original URLs. The import of the `President` constant as a type goes away. The four resolvers still return `promisedRecord(wrapper)` with the existing field cleanup.

## Step 48

The generated aliases and the conversion of the type after `to` in step 21 allow `President.term` to return a record. The demo has no field declared on `Term`. This change can precede the `Name` wrapper in step 47.

### The entity and the response

```ts
// from demos/presidents/src/data-layer/entities.ts, before
export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();
```

```ts
// from demos/presidents/src/data-layer/entities.ts, after
import type { Term } from '../__isograph/types';

iso(`struct Term { start: Number, end: Number }`);

export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: string;
  readonly term: Term;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
}>();
```

The endpoint replaces `readonly yearsInOffice: string` with a pair of numeric fields. Each of the 37 responses carries the same years as before. A range such as `yearsInOffice: '1789–1797'` becomes `term: { start: 1789, end: 1797 }`. A single year such as `yearsInOffice: '1841'` becomes `term: { start: 1841, end: 1841 }`.

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, after
type FakePresident = {
  readonly number: number;
  readonly name: string;
  readonly term: { readonly start: number; readonly end: number };
  readonly portraitUrl: string;
  readonly portraitCredit: string;
};
```

### From the response to the record

Before, all four fields pass the wrapper from `fetchDisposable` to `promisedRecord`. After, they call `fetchPresident` with the same URL. The generated `President` and `Term` aliases from `../__isograph/types` describe the converted data. The conversion uses `brand` from `@isograph/runtime` on the actual value. A missing record stays null. The cleanup remains the original cancellation function.

```ts
// from demos/presidents/src/data-layer/fields.ts, after
function fetchPresident(
  url: string,
): ItemCleanupPair<PromiseWrapper<President | null>> {
  const [wrapper, cancel] = fetchDisposable(url);
  return [
    mapPromiseWrapper(wrapper, (body) =>
      body == null
        ? null
        : {
            ...body,
            term: brand<Term>({ kind: 'Term', ...body.term }),
          },
    ),
    cancel,
  ];
}
```

```ts
// from demos/presidents/src/data-layer/fields.ts, before
export const yearsInOffice = iso(`
  field President.yearsInOffice to String
`)(({ self }) => {
  log('constructing', 'President.yearsInOffice');
  return applyDirectly(self.yearsInOffice, self.yearsInOffice);
});
```

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const term = iso(`
  field President.term to Term
`)(({ self }) => {
  log('constructing', 'President.term');
  return applyDirectly(self.term, self.term);
});
```

### Display

Before, `Card` and `Nameplate` select `yearsInOffice` and print `{data.yearsInOffice}`. After, both select `term` and print `{yearsInOffice(data.term)}`. The formatter sits alongside `ordinal` in the application.

```ts
// from demos/presidents/src/application/yearsInOffice.ts, after
import type { Term } from '../__isograph/types';

export function yearsInOffice({ start, end }: Term): string {
  return start === end ? String(start) : `${start}–${end}`;
}
```

The CLI regenerates the artifacts alongside the source change. The old `President/fields/yearsInOffice` artifacts leave the demo. Verification compares all displayed year ranges with their original text and runs the CLI demo test, TypeScript and Vite.
