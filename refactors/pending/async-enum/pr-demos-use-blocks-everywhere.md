# Every reader of both demos has the types in front of its selection set that an app would write

not behavior-preserving

The PR does not split. Each of its six readers could change in a commit of its own, and no other PR needs such a commit.

## What

This PR is the milestone of [enum-block-prs.md](./enum-block-prs.md): after it, `Cell*` and the other types in front of a selection set are used everywhere in the demos where an app would use them. It changes literals and the functions of components, and no crate and no library. Nothing in this file is built, and nothing has run. "Before" in this file is the code after [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), which nobody has written, so each "before" is derived from the files at commit 9cda7d7d11 on `i2` and from the PR files of the series.

A reader gets the starred form wherever every field with a layer in its selection set loses that layer. It gets a name and entries where one field keeps a layer, and a block after an alias where a part of the page has its own loading state. `useCell` stands exactly where a cell is left: once on `data` under `Cell*`, and on a field without `to` whose value is a cell.

`Card` is the representative reader.

```tsx
// PresidentRef.fetch: Cell<Async<Result<President>>>. No other selection has a layer.
// before
export const Card = iso(`
  field Term.Card => Cell* {
    president {
      fetch {
        Portrait
        name
        luckyNumber
      }
    }
    id
    yearsInOffice
    luckyNumber
  }
`)(({ data, self }) => {
  return function CardComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    const fetch = selected.president.fetch;
    if (fetch.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    if (fetch.value.kind === 'Result.Err') {
      return <EmptyFrame>The president did not load.</EmptyFrame>;
    }
    const president = fetch.value.value;
    const { id, yearsInOffice, luckyNumber } = selected;
    …
  };
});

// after
export const Card = iso(`
  field Term.Card => Cell* Async* Result* {
    president {
      fetch {
        Portrait
        name
        luckyNumber
      }
    }
    id
    yearsInOffice
    luckyNumber
  }
`)(({ data, self }) => {
  return function CardComponent({ onSelect }: SelectProps) {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    if (card.value.kind === 'Result.Err') {
      return <EmptyFrame>The president did not load.</EmptyFrame>;
    }
    const { president, id, yearsInOffice, luckyNumber } = card.value.value;
    // president.fetch.name is a Name, and president.fetch.Portrait is the component
    …
  };
});
```

1. The declaration of `Card` says with `Async* Result*` that the component handles `Pending` and `Err` once, for everything that it selects.
2. `data` is a `ReadonlyCell<Async<Result<{ readonly president: { readonly fetch: { … } }; readonly id: TermId; … }>>>`, which was a `ReadonlyCell<{ readonly president: { readonly fetch: Async<Result<{ … }>> }; … }>`.
3. The component reads the cell with `useCell(data)` and checks `kind` on that value. The page shows the same as before.

## Why

The demos are what a reader of the repository copies. After [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), most readers have `Cell*` alone, which is what the earlier PRs needed to compile, and they still check `Pending` and `Err` on a nested value. This PR gives each reader the declaration that says which layers it handles, so the demos show the forms side by side: stars, a name with entries, and a block after an alias.

## Changes

Each change is a literal and the function of its component. The generated files follow from `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json`. The `@description` of a declaration stays and is left out below.

1. [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L9-L59): as above.
2. [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L7-L66): `PresidentRef.fetch` is the only selection with a layer. `termEnd` has the type `TermEnd`, an enum without a type argument, so it is no layer, and its `match` stays.

   ```tsx
   // PresidentRef.fetch: Cell<Async<Result<President>>>
   export const Nameplate = iso(`
     field Term.Nameplate => Cell* Async* Result* {
       president {
         fetch {
           name {
             asString {
               uppercase
             }
           }
           portraitCredit
           NameplateControls
         }
       }
       id
       yearsInOffice
       match termEnd {
         Completed => {}
         DiedInOffice => {
           date
           successorName
           match reason {
             Assassination => {
               assassin
             }
             Medical => {
               reason
             }
           }
         }
         Resigned => {
           effectiveDate
           letterUrl
         }
       }
     }
   `)(({ data, self }) => {
     return function NameplateComponent() {
       // before: the same literal with `=> Cell* {`, and
       //   const selected = useCell(data);
       //   const fetch = selected.president.fetch;
       //   the two checks on `fetch`, and `const president = fetch.value.value;`
       const nameplate = useCell(data);
       if (nameplate.kind === 'Async.Pending') {
         return <figcaption className="nameplate">Loading…</figcaption>;
       }
       if (nameplate.value.kind === 'Result.Err') {
         return <figcaption className="nameplate">The president did not load.</figcaption>;
       }
       const { id, yearsInOffice, termEnd } = nameplate.value.value;
       const president = nameplate.value.value.president.fetch;
       …
     };
   });
   ```

3. [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L8-L77): the row waits for `fetch` and shows the card while `facts` loads, so `fetch` loses its layers and `facts` keeps its `Async` and its `Result`. That needs a name and entries.

   ```tsx
   // PresidentRef.fetch: Cell<Async<Result<President>>>. President.facts: Cell<Async<Result<Facts>>>.
   // before
   export const TimelineRow = iso(`
     field Term.TimelineRow => Cell* {
       Card
       president {
         fetch {
           facts {
             birthplace
             funFact
           }
         }
       }
     }
   `)(({ data, self }) => {
     return function TimelineRowComponent({ onSelect }: SelectProps) {
       const { Card, president } = useCell(data);
       const fetch = president.fetch;
       if (fetch.kind === 'Async.Pending') {
         return <p className="fun-fact-pending">Loading…</p>;
       }
       if (fetch.value.kind === 'Result.Err') {
         return <p>The president did not load.</p>;
       }
       const { facts } = fetch.value.value;
       …
     };
   });

   // after
   export const TimelineRow = iso(`
     field Term.TimelineRow => Cell* Async(*await) Result(*catch) {
       Card
       president {
         *catch *await fetch {
           facts {
             birthplace
             funFact
           }
         }
       }
     }
   `)(({ data, self }) => {
     return function TimelineRowComponent({ onSelect }: SelectProps) {
       const row = useCell(data);
       if (row.kind === 'Async.Pending') {
         return <p className="fun-fact-pending">Loading…</p>;
       }
       if (row.value.kind === 'Result.Err') {
         return <p>The president did not load.</p>;
       }
       const { Card, president } = row.value.value;
       // facts: Async<Result<{ readonly birthplace: string; readonly funFact: string }>>
       const { facts } = president.fetch;
       …
     };
   });
   ```

4. [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L9-L161): the hero has its own loading state next to the two neighbors, so `term` goes into a block after an alias. The hero then checks `Pending`, `Err` and `None` once, in place of three checks for `term` and two for `fetch`, and it has one message for an error, "The term did not load."

   ```tsx
   // Root.term and Root.neighbor: Cell<Async<Result<Option<Term>>>>. PresidentRef.fetch: Cell<Async<Result<President>>>.
   export const GalleryPage = iso(`
     field Root.GalleryPage(termId: TermId) => Cell* {
       hero: Async* Result* Option* {
         term(termId) {
           president {
             fetch {
               tabTitle
               ZoomablePortrait
               RevealFunFact
               BiographySection
             }
           }
           Nameplate
         }
       }
       predecessor: neighbor(termId, Neighbor.Predecessor) {
         Card
       }
       successor: neighbor(termId, Neighbor.Successor) {
         Card
       }
       Stepper(termId)
     }
   `)(({ data, parameters: { termId } }) => {
     return function GalleryPageComponent({ onSelect }: SelectProps) {
       // before: the same literal with `term(termId) { … }` in place of `hero: Async* Result* Option* { term(termId) { … } }`.
       // `selected.term` was an Async<Result<Option<{ president: { fetch: Async<Result<{ … }>> }; Nameplate }>>>,
       // with three checks on it and two on `president.fetch`.
       const selected = useCell(data);
       const hero = () => {
         // selected.hero: Async<Result<Option<{ term: { president: { fetch: { … } }; Nameplate } }>>>
         if (selected.hero.kind === 'Async.Pending') {
           return <HeroPlaceholder><PendingFrame>Loading…</PendingFrame></HeroPlaceholder>;
         }
         if (selected.hero.value.kind === 'Result.Err') {
           return <HeroPlaceholder><EmptyFrame>The term did not load.</EmptyFrame></HeroPlaceholder>;
         }
         if (selected.hero.value.value.kind === 'Option.None') {
           return <HeroPlaceholder><EmptyFrame>No such president.</EmptyFrame></HeroPlaceholder>;
         }
         const { president, Nameplate } = selected.hero.value.value.value.term;
         const { ZoomablePortrait, RevealFunFact, BiographySection } = president.fetch;
         return <>…</>;
       };
       // `predecessor` and `successor` are read as before
       …
     };
   });
   ```

5. [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L11-L20): each field with a layer in `loadFacts` has both entries, so the starred form says the same. The type of a call and the component do not change.

   ```tsx
   // President.funFact and President.birthplace: Cell<Async<Result<String>>>. President.name: Name.
   export const RevealFunFact = iso(`
     field President.RevealFunFact => {
       loadFacts: fn() => Cell* Async* Result* {
         name
         funFact
         birthplace
       }
     }
   `)(({ data, self }) => {
     // before: `loadFacts: fn() => Cell* Async(*await) Result(*catch) { name, *catch *await funFact, *catch *await birthplace }`
     …
   });
   ```

6. [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx), which the PR for `_` has added.

   ```tsx
   // President.Biography: Cell<Async<Result<_>>>
   export const BiographySection = iso(`
     field President.BiographySection => Cell* Async* Result* {
       Biography
     }
   `)(({ data, self }) => {
     return function BiographySectionComponent() {
       // before: the same literal with `=> {`, `const biography = useCell(data.Biography);`,
       // the two checks on `biography`, and `const Panel = biography.value.value;`
       const section = useCell(data);
       if (section.kind === 'Async.Pending') {
         return <div className="biography">Loading…</div>;
       }
       if (section.value.kind === 'Result.Err') {
         return <div className="biography">The biography did not load.</div>;
       }
       const Panel = section.value.value.Biography;
       …
     };
   });
   ```

7. Docs. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L39-L44) and each other page under `docs-website/docs` that shows one of the six readers get the new literal and function. `grep -rn "Term.Card\|Term.Nameplate\|Term.TimelineRow\|Root.GalleryPage\|RevealFunFact\|BiographySection" docs-website/docs` lists them.
8. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

These declarations and `fn`s stay as they are after [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md).

- `PetCard` has `Cell* Async* Result*` since [pr-fields-declare-cell.md](./pr-fields-declare-cell.md).
- `PetPage` and `Stepper` get their form in [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md).
- `HomePage` and `MountRushmorePage` keep `Cell*` alone, because each card and each face shows its own loading state.
- `Lineage` keeps `Cell*` alone, because it shows the card of the term before `predecessor` has loaded.
- `LineagePage` keeps `Cell*` alone. It selects `term` with `fetch` for the `tabTitle` and with `Lineage`, and stars would make the lineage wait for `fetch`.
- `NameplateControls`, `ZoomControls`, `ZoomablePortrait` and `Portrait` select no field with a layer. `President.isFavorite` and `President.zoom` have no `to`, so their cells are values of the type `_`, and `useCell` stays on them.
- `loadMoreTerms` has no block, because `useConnectionSpecPagination` takes the cell of one page.
- `PresidentRef.fetch` and `TermRef.fetch` select `fetch` in a `when`, and their function returns the cell of that field, so the cell stays.
- `tabTitle` and `yearsInOffice` select no field with a layer.
- The two top-level `fn`s of [PetsApp.tsx](../../../demos/pets/src/PetsApp.tsx#L22-L23) and the four of [App.tsx](../../../demos/presidents/src/application/App.tsx#L48) (lines 48, 53, 58 and 62) select one field without a layer.
- A declaration without a selection set has no place for a type in front: each other field of [fields.ts](../../../demos/presidents/src/data-layer/fields.ts), `President.Biography` and `SillyPet.greeting`.

## Tests and demo

The PR is the demo change, and it adds no test. No test of `demos/presidents` asserts the text of a loading state or of an error: `grep -rn "did not load" demos/presidents/test` finds nothing. The only text that a page shows differently is the error of `fetch` in the hero of `GalleryPage`, which is "The term did not load." from this PR on.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo build -p isograph_test_plugin
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), which is not on `i2`. Every PR of the series before it is on `i2` with it.
- Change 6 needs the PR for `_`, [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), which is on `i2` and has added `BiographySection`.

## Approval

`AGENTS.md` asks for no PR and no approval for a change of a demo and of the docs, and this PR changes nothing else. [enum-block-prs.md](./enum-block-prs.md) lists it with the approval of the owner.

## Decisions needed before the build

The owner decides:

- What is the rule for a type with a `Cell` and an `Array`? Item 4 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) says that no rule for a list is decided, and [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build) has the options. Three readers wait for it, and this file does not design them.
  - `PetDetails` selects `nicknames`, a list inside a cell. It has `Cell* Async(*await) Result(*catch)`, with `*catch *await` before `nicknames` and `*catch *_` before `favoritePhrase`.
  - `TimelinePage` selects `edges` of `presidentsConnection`, a list inside a cell. It has `Cell*` alone.
  - `loadFavorites` selects `fetch`, a cell, below the lists `presidents` and `terms`. It has `Cell*` alone.

Built as written:

- A reader gets the starred form wherever an app would write it, and a name with entries only where one field keeps a layer, which is `TimelineRow`.
- `GalleryPage` has one message for an error of the hero, where it had one for `term` and one for `fetch`.
- `loadFacts` gets the starred form, so after this PR `TimelineRow` is the reader of `demos/presidents` with a name and entries, and `PetDetails` is the one of `demos/pets`.
- The name of the alias `hero`.
