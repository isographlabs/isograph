# The components and tests of both demos read what the types in front of their selection sets give

not behavior-preserving

This PR is not built. It starts from [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), which follows [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md) and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md). None of them is built, and nothing in this file has run.

After [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), the types in front of the selection sets of `demos/pets` and `demos/presidents` act, and the components still read a cell at each field, so neither demo type checks. This PR changes 15 components, one literal and two tests, so that each component reads `data` as its literal gives it. `PetCard` of `demos/pets` is one of them. Its literal does not change.

```tsx
// Pet.name and Pet.tagline: Cell<Async<Result<String>>>. Pet.age: Cell<Async<Result<Number>>>. Pet.id is a string.
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async* Result* {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  // data: ReadonlyCell<Async<Result<{ age: number; id: string; name: string; tagline: string }>>>
  return function PetCardComponent() { … };
});
```

```tsx
// before: TypeScript rejects `data.name`, `data.age`, `data.tagline` and `data.id`, because `data` is a cell
const name = useCell(data.name);
const age = useCell(data.age);
const tagline = useCell(data.tagline);
// The component checks `Async.Pending` and `Result.Err` once for each of the three values.
return (
  <a className="card" href={`#/pets/${data.id}`}>
    <strong>{name.value.value}</strong>
    <span>{tagline.value.value}</span>
    <small>Age: {age.value.value}</small>
  </a>
);
```

```tsx
// after
const card = useCell(data);
if (card.kind === 'Async.Pending') {
  return <p>Loading…</p>;
}
if (card.value.kind === 'Result.Err') {
  return <p>The request failed.</p>;
}
const { id, name, age, tagline } = card.value.value;
return (
  <a className="card" href={`#/pets/${id}`}>
    <strong>{name}</strong>
    <span>{tagline}</span>
    <small>Age: {age}</small>
  </a>
);
```

## What

The sources of the demos are those of commit 9f0e9e59f6 in the worktree `fields-declare-cell`, with what the PRs before this one change in them: the thirteen functions of `demos/presidents` return `applyDirectly(…)` with a cell, and the member `SillyPet.mood` has the type `Cell<SillyMood>`. This file assumes that [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) changes only generated files in the demos.

Each reader keeps the types in front of its selection set that it has, with one exception, `loadFacts`. The component reads `data` with one `useCell`. It gets plain values where a type in front removes a layer, and it checks `kind` where its literal has a `match`. Three changes recur, and the lists below refer to them by their letter.

- (a) `useCell(data.x)` becomes a read of `x` from `useCell(data)`, because a reader with `Cell*` gets one `ReadonlyCell` of the object of its selection set.
- (b) `<ReadCell cell={x}>{(value) => { … }}</ReadCell>` on a field becomes a function in the component with the same body, which is called at that place, because `x` is a plain value.
- (c) A test reads `data` with `getUnsafe()` before the key, as in `page.getUnsafe().pet`, which was `page.pet.getUnsafe()`.

Every literal of both demos compiles when this PR starts, except possibly `loadFavorites`, which the section "Waits for the rule for lists" has. The lists say for each reader whether its component type checks. The types of `data` are written without `readonly`. The PR adds no struct, no enum and no function signature.

### `demos/pets`

Four readers change, and two need no change.

1. [PetCard.tsx](../../../demos/pets/src/PetCard.tsx), `Pet.PetCard`: as above. It does not type check, because `data.name`, `data.age`, `data.tagline` and `data.id` do not exist on a cell.
2. [HomePage.tsx](../../../demos/pets/src/HomePage.tsx), `Root.HomePage => Cell* { makayla: match pet("pet-1") { … } … }` with six aliases. It does not type check: `data.makayla` does not exist on a cell, and `Card` calls `useCell` on a plain value. The literal does not change.

   ```tsx
   return function HomePageComponent() {
     const pets = useCell(data); // new
     …
     <Card pet={pets.makayla} /> // was data.makayla, and the same for the five other pets
     …
   };

   type Pets = ReturnType<Root__HomePage__param['data']['getUnsafe']>; // was Root__HomePage__param['data']

   // was `{ pet: cell }`, with `const pet = useCell(cell);` as the first line of the body
   function Card({ pet }: { readonly pet: Pets[keyof Pets] }) {
   ```

3. [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx), `Pet.PetDetails => Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }`. It does not type check, because `data.nicknames` and `data.favoritePhrase` do not exist on a cell. The literal does not change. `Cell*` and `Result*` remove their layers from both fields, `*await` removes the `Async` of `nicknames`, and `*_` keeps the `Async` of `favoritePhrase`. `nicknames` needs no rule for lists, because its three removed layers are outside its `Array`, and an item is a `String`. The comment above the literal, which says that the forms change nothing yet, is deleted.

   ```tsx
   // data: ReadonlyCell<Async<Result<{ favoritePhrase: Async<Option<string>>; nicknames: ReadonlyArray<string> }>>>
   return function PetDetailsComponent() {
     const details = useCell(data);
     if (details.kind === 'Async.Pending') {
       return <p>Loading…</p>;
     }
     if (details.value.kind === 'Result.Err') {
       return <p>The request failed.</p>;
     }
     const { nicknames, favoritePhrase } = details.value.value;
     if (favoritePhrase.kind === 'Async.Pending') {
       return <p>Loading…</p>;
     }
     return (
       <>
         <h2>Nicknames</h2>
         <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
         <h2>Favorite phrase</h2>
         <p>{favoritePhrase.value.value ?? 'None'}</p>
       </>
     );
   };
   ```

4. [PetPage.tsx](../../../demos/pets/src/PetPage.tsx), `Root.PetPage(id: String) => Cell* { match pet(id) { … } }`. It does not type check, because `data.pet` does not exist on a cell. The literal does not change, and the component gets change (a): `const { pet } = useCell(data);`, which was `const pet = useCell(data.pet);`.
5. No change: the two top-level `fn`s of [PetsApp.tsx](../../../demos/pets/src/PetsApp.tsx), `fn() => HomePage` and `fn(id: String) => PetPage(id)`. Each selects one component and type checks. The demo has no field function of its own.

[app.test.ts](../../../demos/pets/test/app.test.ts) gets change (c) in its second test: `const { pet } = page.getUnsafe();`, which was `const pet = page.pet.getUnsafe();`.

### `demos/presidents`

Eleven readers change, one waits, and 29 readers and functions need no change. Each of the eleven compiles and does not type check, because its component reads a key of `data`, and `data` is a cell.

1. [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx), `President.BiographySection => Cell* { Biography }`. The literal does not change. Change (a): `const { Biography: biography } = useCell(data);`, which was `const biography = useCell(data.Biography);`.
2. [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx), `Term.Card => Cell* { president { match fetch { … } } id yearsInOffice luckyNumber }`. The literal does not change.

   ```tsx
   const card = useCell(data); // new
   const fetch = card.president.fetch; // was useCell(data.president.fetch)
   …
   const { id, yearsInOffice, luckyNumber } = card; // was data
   ```

3. [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx), `Term.Nameplate`, with the same `match fetch` below `president`. The literal does not change.

   ```tsx
   const nameplate = useCell(data); // new
   const fetch = nameplate.president.fetch; // was useCell(data.president.fetch)
   …
   const { id, yearsInOffice, termEnd } = nameplate; // was data
   ```

4. [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx), `Term.Lineage => Cell* { Card, match predecessor { … } }`. The literal does not change.

   ```tsx
   return function LineageComponent({ onSelect }) {
     const { Card, predecessor } = useCell(data); // new
     const earlier = () => { … }; // change (b) for <ReadCell cell={data.predecessor}>
     return (
       <>
         <li className="lineage-link">
           <Card onSelect={onSelect} /> {/* was data.Card */}
         </li>
         {earlier()}
       </>
     );
   };
   ```

5. [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx), `Root.Stepper(termId: TermId) => Cell* { previous: match neighbor(…) { … }, next: match neighbor(…) { … } }`. The literal does not change. Change (a): `const { previous, next } = useCell(data);`, which was `useCell(data.previous)` and `useCell(data.next)`.
6. [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx), `Term.TimelineRow => Cell* { Card, president { match fetch { … match facts { … } … } } }`. The literal does not change.

   ```tsx
   const { Card, president } = useCell(data); // new
   const fetch = president.fetch; // was useCell(data.president.fetch)
   …
   const { facts } = fetch.value.value;
   const factList = () => { … }; // change (b) for <ReadCell cell={facts}>
   return (
     <div className="timeline-row">
       <Card onSelect={onSelect} /> {/* was data.Card */}
       <div className="timeline-facts">{factList()}</div>
     </div>
   );
   ```

7. [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx), `President.RevealFunFact`. A call of `loadFacts` returns one cell of an `Async<Result<{ … }>>`, so `state.funFact`, `state.name` and `state.birthplace` do not exist. The component shows each fact with its own loading state and its own message for an error, so the literal keeps the `Async` and the `Result` at each fact.

   ```tsx
   // before
   export const RevealFunFact = iso(`
     field President.RevealFunFact => {
       loadFacts: fn() => Cell* Async(*await) Result(*catch) {
         name
         *catch *await funFact
         *catch *await birthplace
       }
     }
   `)(({ data, self }) => …);

   // after. A call of `loadFacts` returns a
   // ReadonlyCell<{ birthplace: Async<Result<string>>; funFact: Async<Result<string>>; name: Name }>.
   export const RevealFunFact = iso(`
     field President.RevealFunFact => {
       loadFacts: fn() => Cell* {
         name
         funFact
         birthplace
       }
     }
   `)(({ data, self }) => …);
   ```

   ```tsx
   // was <FunFact funFact={state.funFact} … /> and <Birthplace name={state.name} birthplace={state.birthplace} … />
   <ReadCell cell={state}>
     {({ name, funFact, birthplace }) => (
       <>
         <FunFact funFact={funFact} onTryAgain={load} />
         <Birthplace name={name} birthplace={birthplace} onTryAgain={load} />
       </>
     )}
   </ReadCell>
   ```

   `FunFact` and `Birthplace` take an `Async<Result<string>>` in place of a `ReadonlyCell<Async<Result<string>>>`, and each loses its `useCell`.

8. [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx), `Root.GalleryPage(termId: TermId) => Cell* { match term(termId) { … }, predecessor: match neighbor(…) { … }, successor: match neighbor(…) { … }, Stepper(termId) }`. The literal does not change.

   ```tsx
   // was useCell(data.predecessor) and useCell(data.successor)
   const { term, predecessor, successor, Stepper } = useCell(data);
   const hero = () => {
     // the three checks of `term` and the two checks of `fetch`, as before
     const { president, Nameplate } = term.value.value.value;
     const fetch = president.fetch; // was <ReadCell cell={president.fetch}>
     …
   };
   …
   <figure className="hero">{hero()}</figure> // change (b) for <ReadCell cell={data.term}>
   …
   <Stepper onSelect={onSelect} /> // was data.Stepper
   ```

9. [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx), `Root.LineagePage(termId: TermId) => Cell* { match term(termId) { … } }`. The literal does not change. The component gets `const { term } = useCell(data);` and change (b) for `<ReadCell cell={data.term}>`.
10. [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx), `Root.MountRushmorePage`, with four aliases `match term(…)`, `silly`, `sillyPet` and `log`. The literal does not change.

    ```tsx
    const { washington, jefferson, roosevelt, lincoln, silly, sillyPet } = useCell(data); // was data
    const faces = [washington, jefferson, roosevelt, lincoln];
    const face = (term: (typeof faces)[number]) => { … }; // change (b) for <ReadCell cell={face}>
    …
    <li key={index} className="face">{face(term)}</li>
    …
    {sillyPet.mood.Hungry?.wants} // `Cell*` removes the cell of `mood`, so the `useCell` on it goes
    ```

11. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx), `Root.TimelinePage(pageSize: Number)`, with `firstPage: match presidentsConnection(…) { … }` and `loadMoreTerms: fn(after: Option<Cursor>) => Cell* { match presidentsConnection(pageSize, after) { … } }`. The literal does not change. It needs no rule for lists, because no selection below `edges` has a layer: `id` is a `TermId`, and `TimelineRow` is a component.

    ```tsx
    function FirstPage({ onSelect }: SelectProps) {
      const { firstPage } = useCell(data); // was useCell(data.firstPage)
      …
    }

    function TermList({ firstPage, onSelect }: TermListProps) {
      const { loadMoreTerms } = useCell(data); // was data
      const loadPage = useCallback(
        (_first: number, after: Option<Cursor>) => {
          // page: ReadonlyCell<{ presidentsConnection: … }>
          const [page, cleanup] = loadMoreTerms(after);
          // was [page.presidentsConnection, cleanup]. `mapCell` is the one of `@isograph/runtime`.
          return [mapCell(page, ({ presidentsConnection }) => presidentsConnection), cleanup] as const;
        },
        [loadMoreTerms],
      );
      …
    }
    ```

12. No change, because no selection has a layer that a type in front removes, and each type checks:
    - `NameplateControls`, `Portrait`, `ZoomablePortrait` and `ZoomControls`. `President.isFavorite` and `President.zoom` have no `to`, so their cells are values of the type `_`, and `useCell` stays on them.
    - `President.tabTitle` and `Term.yearsInOffice`, which select members without a layer.
    - `PresidentRef.fetch` and `TermRef.fetch`, which select `when Id { fetch }` without a type in front. `data.Id.fetch` is the cell, and the function returns it in `applyDirectly(…)`.
    - The four top-level `fn`s of [App.tsx](../../../demos/presidents/src/application/App.tsx), each of which selects one component.
    - The 17 functions of fields without a selection set: `isFavorite`, `zoom`, `funFact`, `birthplace`, `facts`, `asString`, `uppercase`, `luckyNumber`, `fetchPresidentWithId`, `fetchTermWithId`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor` in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts), `Biography` in `BiographySection.tsx` and `greeting` in `MountRushmorePage.tsx`.

[generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts) gets change (c). `load` takes a function that returns the value of a page, and the test passes `() => page.getUnsafe().firstPage` and `() => next.getUnsafe().presidentsConnection`. It calls `page.getUnsafe().loadMoreTerms(…)`.

### Waits for the rule for lists

`loadFavorites` of [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx) is not changed by this PR. Its `match` is on `fetch`, whose type starts with `Cell`, below the lists `presidents` and `terms`, and no rule says whether the `Cell*` of the `fn` removes a layer of a selection below a list.

```ts
const loadFavorites = iso(`
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => Cell* {
    match presidents(ids) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          presidents {
            terms {
              match fetch {
                Pending => {}
                Ready => match {
                  Err => {}
                  Ok => {
                    Card
                  }
                }
              }
            }
          }
        }
      }
    }
  }
`);
```

- Whether the literal compiles when this PR starts depends on what [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) does at a list, which this file does not know.
- `loadFavoritesPage` does not type check in either case: a call of `loadFavorites` returns a cell, so `data.presidents` does not exist. At run time, the Favorites page fails at that read.

## Why

The PRs before this one leave the components of the demos as they were, and `AGENTS.md` asks that the demos exercise what is new. After this PR, the pages of both demos run with types in front of their selection sets that act: `PetCard` gets plain values from `Cell* Async* Result*`, `PetDetails` has a type that introduces a name, an entry and a `*_`, and each other reader with `Cell*` reads one cell.

## Changes

1. The 15 components, the literal of `loadFacts` and the two tests of the lists above.
2. The generated files of `demos/presidents`, which change for `loadFacts`, and [graph.mmd](../../../demos/presidents/graph.mmd) and [graph.dot](../../../demos/presidents/graph.dot) from `./scripts/regenerate-demo-graphs.sh`.
3. Docs. In [graphql.md](../../../docs-website/docs/plugins/graphql.md) and [introduction.md](../../../docs-website/docs/plugins/introduction.md), each code block whose title is `PetCard.tsx`, `HomePage.tsx`, `PetPage.tsx` or `PetDetails.tsx` of `demos/pets/src` shows the lines of that file as they are after this PR, and the paragraph after `PetCard.tsx` in `graphql.md` describes `useCell(data)`. In [presidents-demo.md](../../../docs-website/docs/presidents-demo.md), three sentences change: a component reads `data` with one `useCell`, the four faces of Mount Rushmore are values in the cell of the page, and `loadFacts` has `Cell*` alone.
4. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line: "`loadFavorites` of `demos/presidents` and `loadFavoritesPage` wait for the rule for lists. The Favorites page does not type check and fails at run time. `demos/presidents/src/application/pages/FavoritesPage.tsx`".

## Tests and demo

The PR is the demo change, and it adds no test. The pages show the same text as before the types in front acted. A component with `Cell*` renders again as a whole when one cell of its selection set holds a new value, where a `ReadCell` rendered one part.

- `demos/pets`: compile, typecheck and all tests pass again. The two tests of `app.test.ts` render `HomePage` and `PetDetails` and read the `data` of `PetPage`.
- `demos/presidents`: the tests pass again, and `generatedPlan.test.ts` reads the `data` of `TimelinePage`. `favorites.test.ts` calls only the function of `Root.presidents`. The typecheck reports `FavoritesPage.tsx` and no other file. The compiler writes no generated file while a literal has an error ([compile.rs](../../../crates/isograph_cli/src/compile.rs)), so if `loadFavorites` does not compile, no check of this demo runs before the rule for lists exists.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo build --locked -p ts_graphql_react_isograph_cli -p isograph_test_plugin_cli
target/debug/isograph format --check --config demos/pets/isograph.config.json
target/debug/isograph format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter presidents-demo typecheck
pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

Every command passes if `loadFavorites` compiles, except `pnpm --filter presidents-demo typecheck`, which reports only `FavoritesPage.tsx`.

## Depends on

- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), after which the types in front of a selection set act.
- [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md) and the PR that gives `SillyPet.mood` the type `Cell<SillyMood>`, for the state of `fields.ts` and of `MountRushmorePage.tsx` that the lists assume.

## Approval

`AGENTS.md` asks for no PR and no approval for a change of a demo, of a test and of the docs, and this PR changes nothing else. [enum-block-prs.md](./enum-block-prs.md) lists it with the approval of the owner.

## Decisions needed before the build

### The owner decides

- Does the Favorites page stay broken until the rule for lists exists?
  - It stays, as the section "Waits for the rule for lists" says. The typecheck of `demos/presidents` fails in one file, and possibly its compile. This file is written with this option.
  - This PR moves `match fetch { … Card }` into a component field on `TermRef` with `Cell*`, and `loadFavorites` selects that component below `terms`, as `TimelinePage` selects `TimelineRow` below `edges`. No layer is then below a list, every check passes, and the demo has no reader with a layer below a list.
- Does a component that subscribes to one part by itself keep a cell for that part?
  - No. The reader keeps the `Cell*` in front of its selection set, `data` is one cell, and change (b) replaces each `ReadCell`. This file is written with this option.
  - Yes. The part gets a block after an alias, as in `washington: Cell* { match term(TermId(1)) { … } }`, and the field loses its `Cell*` where no other selection needs it. `data` stays an object, each `ReadCell` stays and reads one more key, and one part renders again without the others. It changes the literals of `HomePage`, `Lineage`, `TimelineRow`, `GalleryPage`, `LineagePage` and `MountRushmorePage`.
- Which form does `loadFacts` get?
  - `Cell*` alone, as item 7 of `demos/presidents` says. The component keeps a loading state and a message for each fact. No reader of `demos/presidents` then has a type that introduces a name or an entry, and `PetDetails` of `demos/pets` has both. This file is written with this option.
  - It keeps `Cell* Async(*await) Result(*catch)` and its entries. The component then gets one `Async<Result<{ name; funFact; birthplace }>>`, shows both facts together, and has one message for an error. `FunFact` and `Birthplace` become one function.
- Does one reader get a block after an alias with starred enum types? No reader of a demo has a block after an alias, `Option*`, or braces on a field whose enum layers a type in front removes.
  - No. Each reader keeps its `match`, which changes its component least. This file is written with this option.
  - `Stepper` gets `previous: Async* Result* Option* { neighbor(termId, Neighbor.Predecessor) { id } }` and the same for `next`. `stepTo` then reads `neighbor.value.value.value.neighbor.id`, and the value of `Pending`, `Err` and `None` is `null` in place of the empty object of an arm.

### Built as written

- `PetDetails` shows "Loading…" while `favoritePhrase` is `Pending`, so the page looks as before. Both fields come from one request.
- `loadPage` of `TimelinePage` takes the page out of the object of the block with `mapCell`, because a block has a key for each selection.
- The type `Pets` of `HomePage.tsx` is the return type of `getUnsafe` of `data`.
- The names `pets`, `card`, `details`, `nameplate`, `earlier`, `factList`, `hero` and `face` in the components.
