# Every reader of both demos removes its layers with types in front of its selection sets

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), which follows [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) and [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md). The literals and components are those of `demos/pets` and `demos/presidents` on `origin/i2`, which has PR 2524, with what these PRs change in them.

After [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), a type in front of a selection set removes its layers, and the components of both demos still read a cell at each field, so neither demo type checks. This PR changes 13 literals, 15 components and two tests and adds one component field. Each reader then removes every layer that a type in front can remove, and its component gets plain values. `PetPage` of `demos/pets` is one of them.

```tsx
// Root.pet(id: String): Cell<Async<Result<Option<Pet>>>>
// before
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            loadDetails: fn() => PetDetails
          }
        }
      }
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<{ pet: Async<Result<Option<{ PetCard: …; loadDetails: … }>>> }>
  return function PetPageComponent() {
    // TypeScript rejects `data.pet`, because `data` is a cell.
    const pet = useCell(data.pet);
    // The three checks of `pet.kind`, `pet.value.kind` and `pet.value.value.kind` follow.
    const { PetCard, loadDetails } = pet.value.value.value;
    …
  };
});
```

```tsx
// after
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* Async* Result* Option* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Async<Result<Option<{ pet: { PetCard: …; loadDetails: … } }>>>>
  return function PetPageComponent() {
    const page = useCell(data);
    // The three checks are on `page.kind`, `page.value.kind` and `page.value.value.kind`.
    const { PetCard, loadDetails } = page.value.value.value.pet;
    …
  };
});
```

## What

Three PRs before this one change a demo, and the lists below start from their result.

- `loadMoreTerms` of `TimelinePage` is `fn(after: Option<Cursor>) => Cell* { match presidentsConnection(pageSize, after) { … } }`, and `loadPage` returns `[page.presidentsConnection, cleanup]`.
- `SillyPet.mood` has the type `Cell<SillyMood>`, and `MountRushmorePage` reads it with `useCell(sillyPet.mood)`.
- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) changes the component of `PetDetails` and the line `const { pet } = page.getUnsafe();` of `app.test.ts`.

The readers have two forms.

1. A reader whose component shows one state for all of its fields has the starred types in front of its own selection set, and `data` is one value inside the layers.
2. A part of a page that waits, fails or is missing by itself is a block after an alias, with its enum types starred, below the `Cell*` of the field. The component checks the `kind`s of each such part.

The types of `data` are written without `readonly`, and `…` is the type of a component or of a nested `fn`, which does not change. The PR adds no struct, no enum and no function signature.

### `demos/pets`

1. [PetCard.tsx](../../../demos/pets/src/PetCard.tsx), `Pet.PetCard`. The literal stays.

   ```tsx
   // Pet.name and Pet.tagline: Cell<Async<Result<String>>>. Pet.age: Cell<Async<Result<Number>>>. Pet.id: String.
   export const PetCard = iso(`
     field Pet.PetCard => Cell* Async* Result* {
       id
       name
       age
       tagline
     }
   `)(({ data }) => {
     // data: ReadonlyCell<Async<Result<{ age: number; id: string; name: string; tagline: string }>>>
     return function PetCardComponent() {
       // It was useCell(data.name), useCell(data.age) and useCell(data.tagline), with three checks each.
       const card = useCell(data);
       if (card.kind === 'Async.Pending') {
         return <p>Loading…</p>;
       }
       if (card.value.kind === 'Result.Err') {
         return <p>The request failed.</p>;
       }
       const { id, name, age, tagline } = card.value.value;
       // The JSX reads these four, which were `data.id`, `name.value.value`, `age.value.value` and `tagline.value.value`.
       …
     };
   });
   ```

2. [HomePage.tsx](../../../demos/pets/src/HomePage.tsx), `Root.HomePage`. Before, it is `=> Cell* { makayla: match pet("pet-1") { … Some => { PetCard } } … }`. The five other aliases are `mimi` with `"pet-2"`, `henry` with `"pet-3"`, `tiberius` with `"pet-4"`, `kiki` with `"pet-5"` and `rezor` with `"pet-6"`, and each gets the form of `makayla`.

   ```tsx
   export const HomePage = iso(`
     field Root.HomePage => Cell* {
       makayla: Async* Result* Option* {
         pet("pet-1") {
           PetCard
         }
       }
       …
     }
   `)(({ data }) => {
     // data: ReadonlyCell<{ makayla: Async<Result<Option<{ pet: { PetCard: … } }>>>; … }>
     return function HomePageComponent() {
       const pets = useCell(data); // new
       …
       <Card pet={pets.makayla} /> // was data.makayla, and the same for the five others
       …
     };
   });

   type Pets = ReturnType<Root__HomePage__param['data']['getUnsafe']>; // was Root__HomePage__param['data']

   // It was `{ pet: cell }`, with `const pet = useCell(cell);` as the first line.
   function Card({ pet }: { readonly pet: Pets[keyof Pets] }) {
     // The three checks stay.
     const { PetCard } = pet.value.value.value.pet; // was pet.value.value.value
     return <PetCard />;
   }
   ```

3. [PetPage.tsx](../../../demos/pets/src/PetPage.tsx), `Root.PetPage`, as above.
4. `Pet.PetDetails` does not change and keeps `=> Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }`. The two top-level `fn`s of [PetsApp.tsx](../../../demos/pets/src/PetsApp.tsx) do not change, because each selects one component.

In the second test of [app.test.ts](../../../demos/pets/test/app.test.ts), `const pet = page.getUnsafe();` replaces `const { pet } = page.getUnsafe();`, and the test returns `pet.value.value.value.pet.loadDetails`.

### `demos/presidents`

1. [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx), `President.BiographySection`. Before, it is `=> Cell* { Biography }`.

   ```tsx
   // President.Biography: Cell<Async<Result<_>>>
   export const BiographySection = iso(`
     field President.BiographySection => Cell* Async* Result* {
       Biography
     }
   `)(({ data, self }) => {
     // data: ReadonlyCell<Async<Result<{ Biography: … }>>>
     return function BiographySectionComponent() {
       const biography = useCell(data); // was useCell(data.Biography)
       // The two checks stay.
       const Panel = biography.value.value.Biography; // was biography.value.value
       …
     };
   });
   ```

2. [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx), `Term.Card`. Before, it is `=> Cell* { president { match fetch { … Ok => { Portrait, name, luckyNumber } } }, id, yearsInOffice, luckyNumber }`.

   ```tsx
   // Term.president: PresidentRef. PresidentRef.fetch: Cell<Async<Result<President>>>.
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
     // data: ReadonlyCell<Async<Result<{ id: TermId; luckyNumber: number; president: { fetch: { luckyNumber: number; name: Name; Portrait: … } }; yearsInOffice: string }>>>
     return function CardComponent({ onSelect }: SelectProps) {
       const card = useCell(data); // was const fetch = useCell(data.president.fetch)
       // The two checks are on `card.kind` and `card.value.kind`.
       const { id, yearsInOffice, luckyNumber } = card.value.value; // was data
       const president = card.value.value.president.fetch; // was fetch.value.value
       …
     };
   });
   ```

3. [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx), `Term.Nameplate`. Before, it has the same `match fetch` below `president`. `match termEnd` and its arms stay as they are.

   ```tsx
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
         …
       }
     }
   `)(({ data, self }) => {
     // data: ReadonlyCell<Async<Result<{ id: TermId; president: { fetch: { name: { asString: { uppercase: string } }; NameplateControls: …; portraitCredit: string } }; termEnd: …; yearsInOffice: string }>>>
     return function NameplateComponent() {
       const nameplate = useCell(data); // was const fetch = useCell(data.president.fetch)
       // The two checks are on `nameplate.kind` and `nameplate.value.kind`.
       const { id, yearsInOffice, termEnd } = nameplate.value.value; // was data
       const president = nameplate.value.value.president.fetch; // was fetch.value.value
       …
     };
   });
   ```

4. [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx), `Term.Lineage`. Before, it is `=> Cell* { Card, match predecessor { … Some => { Lineage } } }`. The card shows while the predecessor loads, so the predecessor is a block after an alias.

   ```tsx
   // Term.predecessor: Cell<Async<Result<Option<Term>>>>
   export const Lineage = iso(`
     field Term.Lineage => Cell* {
       Card
       earlier: Async* Result* Option* {
         predecessor {
           Lineage
         }
       }
     }
   `)(({ data, self }): Component<SelectProps> => {
     // data: ReadonlyCell<{ Card: …; earlier: Async<Result<Option<{ predecessor: { Lineage: … } }>>> }>
     return function LineageComponent({ onSelect }) {
       const { Card, earlier } = useCell(data); // new
       // It has the body of the function in <ReadCell cell={data.predecessor}>, with `earlier` for its parameter.
       const predecessor = () => {
         …
         const { Lineage } = earlier.value.value.value.predecessor; // was predecessor.value.value.value
         return <Lineage onSelect={onSelect} />;
       };
       return (
         <>
           <li className="lineage-link">
             <Card onSelect={onSelect} /> {/* was data.Card */}
           </li>
           {predecessor()} {/* was the <ReadCell> */}
         </>
       );
     };
   });
   ```

5. [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx), `Root.Stepper`. Before, it is `=> Cell* { previous: match neighbor(termId, Neighbor.Predecessor) { … Some => { id } }, next: match neighbor(termId, Neighbor.Successor) { … Some => { id } } }`.

   ```tsx
   // Root.neighbor(termId: TermId, side: Neighbor): Cell<Async<Result<Option<Term>>>>
   export const Stepper = iso(`
     field Root.Stepper(termId: TermId) => Cell* {
       previous: Async* Result* Option* {
         neighbor(termId, Neighbor.Predecessor) {
           id
         }
       }
       next: Async* Result* Option* {
         neighbor(termId, Neighbor.Successor) {
           id
         }
       }
     }
   `)(({ data, parameters: { termId } }) => {
     // data: ReadonlyCell<{ next: Async<Result<Option<{ neighbor: { id: TermId } }>>>; previous: Async<Result<Option<{ neighbor: { id: TermId } }>>> }>
     return function StepperComponent({ onSelect }: SelectProps) {
       const { previous, next } = useCell(data); // was useCell(data.previous) and useCell(data.next)
       const stepTo = (neighbor: typeof previous) => {
         // The three checks stay.
         const { id } = neighbor.value.value.value.neighbor; // was neighbor.value.value.value
         return () => onSelect(id);
       };
       …
     };
   });
   ```

6. [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx), `Term.TimelineRow`. Before, it is `=> Cell* { Card, president { match fetch { … Ok => { match facts { … Ok => { birthplace, funFact } } } } } }`. The row waits for its president, and the facts load after that with a state of their own, so they are a block after an alias.

   ```tsx
   // President.facts: Cell<Async<Result<Facts>>>. Facts.birthplace and Facts.funFact: String.
   export const TimelineRow = iso(`
     field Term.TimelineRow => Cell* Async* Result* {
       Card
       president {
         fetch {
           facts: Async* Result* {
             facts {
               birthplace
               funFact
             }
           }
         }
       }
     }
   `)(({ data, self }) => {
     // data: ReadonlyCell<Async<Result<{ Card: …; president: { fetch: { facts: Async<Result<{ facts: { birthplace: string; funFact: string } }>> } } }>>>
     return function TimelineRowComponent({ onSelect }: SelectProps) {
       const row = useCell(data); // was const fetch = useCell(data.president.fetch)
       // The two checks are on `row.kind` and `row.value.kind`.
       const { Card, president } = row.value.value;
       const { facts } = president.fetch; // was fetch.value.value
       // It has the body of the function in <ReadCell cell={facts}>.
       const factList = () => {
         …
         const { birthplace, funFact } = facts.value.value.facts; // was facts.value.value
         …
       };
       return (
         <div className="timeline-row">
           <Card onSelect={onSelect} /> {/* was data.Card */}
           <div className="timeline-facts">{factList()}</div> {/* was the <ReadCell> */}
         </div>
       );
     };
   });
   ```

7. [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx), `President.RevealFunFact`. The literal stays. A call of `loadFacts` returns one cell, so `state.funFact`, `state.name` and `state.birthplace` do not exist, and one function `Facts` replaces `FunFact` and `Birthplace`.

   ```tsx
   // President.name: Name. President.funFact and President.birthplace: Cell<Async<Result<String>>>.
   export const RevealFunFact = iso(`
     field President.RevealFunFact => {
       loadFacts: fn() => Cell* Async(*await) Result(*catch) {
         name
         *catch *await funFact
         *catch *await birthplace
       }
     }
   `)(({ data, self }) => {
     // A call of `loadFacts` returns an ItemCleanupPair of a
     // ReadonlyCell<Async<Result<{ birthplace: string; funFact: string; name: Name }>>>.
     …
     <Facts facts={state} onTryAgain={load} /> // was <FunFact … /> and <Birthplace … />
     …
   });

   function Facts({
     facts,
     onTryAgain,
   }: {
     readonly facts: ReadonlyCell<
       Async<Result<{ readonly birthplace: string; readonly funFact: string; readonly name: Name }>>
     >;
     readonly onTryAgain: () => void;
   }) {
     const value = useCell(facts);
     if (value.kind === 'Async.Pending') {
       return <p className="fun-fact-pending">Loading…</p>;
     }
     if (value.value.kind === 'Result.Err') {
       return (
         <>
           <p>The facts did not load.</p>
           <button type="button" className="step" onClick={onTryAgain}>
             Try again
           </button>
         </>
       );
     }
     const { name, funFact, birthplace } = value.value.value;
     return (
       <>
         <p>{funFact}</p>
         <p>
           {name} was born in {birthplace}.
         </p>
       </>
     );
   }
   ```

8. [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx), `Root.GalleryPage`. Before, it is `=> Cell* { match term(termId) { … Some => { president { match fetch { … Ok => { tabTitle, ZoomablePortrait, RevealFunFact, BiographySection } } }, Nameplate } }, predecessor: match neighbor(termId, Neighbor.Predecessor) { … Some => { Card } }, successor: match neighbor(termId, Neighbor.Successor) { … Some => { Card } }, Stepper(termId) }`. The portrait in the middle and the two cards beside it each have a state of their own.

   ```tsx
   // Root.term(termId: TermId): Cell<Async<Result<Option<Term>>>>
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
       predecessor: Async* Result* Option* {
         neighbor(termId, Neighbor.Predecessor) {
           Card
         }
       }
       successor: Async* Result* Option* {
         neighbor(termId, Neighbor.Successor) {
           Card
         }
       }
       Stepper(termId)
     }
   `)(({ data, parameters: { termId } }) => {
     // data: ReadonlyCell<{
     //   hero: Async<Result<Option<{ term: { Nameplate: …; president: { fetch: { BiographySection: …; RevealFunFact: …; tabTitle: null; ZoomablePortrait: … } } } }>>>;
     //   predecessor: Async<Result<Option<{ neighbor: { Card: … } }>>>;
     //   successor: Async<Result<Option<{ neighbor: { Card: … } }>>>;
     //   Stepper: …;
     // }>
     return function GalleryPageComponent({ onSelect }: SelectProps) {
       // It was useCell(data.predecessor) and useCell(data.successor).
       const { hero, predecessor, successor, Stepper } = useCell(data);
       const neighborCard = (neighbor: typeof predecessor, noneNote: string) => {
         // The three checks stay.
         const { Card } = neighbor.value.value.value.neighbor; // was neighbor.value.value.value
         return <Card onSelect={onSelect} />;
       };
       // It replaces the two <ReadCell>, on `data.term` and on `president.fetch`.
       const heroContent = () => {
         // For `Async.Pending`, it returns <PendingFrame>Loading…</PendingFrame> in a <HeroPlaceholder>.
         // For `Result.Err`, it returns <EmptyFrame>The president did not load.</EmptyFrame> in one.
         // For `Option.None`, it returns <EmptyFrame>No such president.</EmptyFrame> in one.
         const { president, Nameplate } = hero.value.value.value.term;
         const { ZoomablePortrait, RevealFunFact, BiographySection } = president.fetch;
         // It returns the JSX with <Frame> and <div className="hero-text"> of before.
         …
       };
       …
       <figure className="hero">{heroContent()}</figure>
       …
       <Stepper onSelect={onSelect} /> // was data.Stepper
     };
   });
   ```

9. [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx), `Root.LineagePage`. Before, it is `=> Cell* { match term(termId) { … Some => { president { match fetch { … Ok => { tabTitle } } }, Lineage } } }`. The list shows before the president of the term is there, so `tabTitle` is in a block after an alias, which the component does not read.

   ```tsx
   export const LineagePage = iso(`
     field Root.LineagePage(termId: TermId) => Cell* Async* Result* Option* {
       term(termId) {
         title: Async* Result* {
           president {
             fetch {
               tabTitle
             }
           }
         }
         Lineage
       }
     }
   `)(({ data, parameters: { termId } }) => {
     // data: ReadonlyCell<Async<Result<Option<{ term: { Lineage: …; title: Async<Result<{ president: { fetch: { tabTitle: null } } }>> } }>>>>
     return function LineagePageComponent({ onSelect }: SelectProps) {
       const page = useCell(data); // new
       // It has the body of the function in <ReadCell cell={data.term}>, with `page` for its parameter.
       const lineage = () => {
         …
         const { Lineage } = page.value.value.value.term; // was term.value.value.value
         return <Lineage onSelect={onSelect} />;
       };
       …
       <ol className="lineage">{lineage()}</ol> // was the <ReadCell>
       …
     };
   });
   ```

10. [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx), `Root.MountRushmorePage`. Before, it is `=> Cell* { washington: match term(TermId(1)) { … Some => { Card } } … }`. The three other aliases are `jefferson` with `TermId(3)`, `roosevelt` with `TermId(26)` and `lincoln` with `TermId(16)`, and each gets the form of `washington`. The selections `silly`, `sillyPet` and `log` stay.

    ```tsx
    export const MountRushmorePage = iso(`
      field Root.MountRushmorePage => Cell* {
        washington: Async* Result* Option* {
          term(TermId(1)) {
            Card
          }
        }
        …
      }
    `)(({ data }) => {
      // data: ReadonlyCell<{ washington: Async<Result<Option<{ term: { Card: … } }>>>; …; sillyPet: { mood: { Hungry: { wants: string } | null }; … }; … }>
      return function MountRushmorePageComponent({ onSelect }: SelectProps) {
        const { washington, jefferson, roosevelt, lincoln, silly, sillyPet } = useCell(data); // was data
        const faces = [washington, jefferson, roosevelt, lincoln];
        // It has the body of the function in <ReadCell cell={face}>.
        const face = (term: (typeof faces)[number]) => {
          …
          const { Card } = term.value.value.value.term; // was term.value.value.value
          return <Card onSelect={onSelect} />;
        };
        …
        {faces.map((term, index) => (
          <li key={index} className="face">
            {face(term)} {/* was the <ReadCell> */}
          </li>
        ))}
        …
        {sillyPet.mood.Hungry?.wants} // The line `const mood = useCell(sillyPet.mood);` goes.
      };
    });
    ```

11. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx), `Root.TimelinePage`. Before, `firstPage` is `firstPage: match presidentsConnection(pageSize, Option.None) { Pending => {} Ready => match { Err => {} Ok => { edges { … } pageInfo { … } } } }`. `loadMoreTerms` stays as it is.

    ```tsx
    // Root.presidentsConnection(first: Number, after: Option<Cursor>): Cell<Async<Result<Connection<Term>>>>
    export const TimelinePage = iso(`
      field Root.TimelinePage(pageSize: Number) => Cell* {
        firstPage: Async* Result* {
          presidentsConnection(pageSize, Option.None) {
            edges {
              node {
                id
                TimelineRow
              }
            }
            pageInfo {
              hasNextPage
              endCursor
            }
          }
        }
        loadMoreTerms: fn(after: Option<Cursor>) => Cell* {
          match presidentsConnection(pageSize, after) {
            …
          }
        }
      }
    `)(({ data, parameters: { pageSize } }) => {
      // Page is { edges: ReadonlyArray<{ node: { id: TermId; TimelineRow: … } }>; pageInfo: { endCursor: Option<Cursor>; hasNextPage: boolean } }.
      // data: ReadonlyCell<{
      //   firstPage: Async<Result<{ presidentsConnection: Page }>>;
      //   loadMoreTerms: (after: Option<Cursor>) => ItemCleanupPair<ReadonlyCell<{ presidentsConnection: Async<Result<Page>> }>>;
      // }>
      function FirstPage({ onSelect }: SelectProps) {
        const { firstPage } = useCell(data); // was useCell(data.firstPage)
        // The two checks stay.
        return (
          <TermList
            firstPage={firstPage.value.value.presidentsConnection} // was firstPage.value.value
            onSelect={onSelect}
          />
        );
      }

      function TermList({ firstPage, onSelect }: TermListProps) {
        const { loadMoreTerms } = useCell(data); // was data
        const loadPage = useCallback(
          (_first: number, after: Option<Cursor>) => {
            const [page, cleanup] = loadMoreTerms(after);
            // It was [page.presidentsConnection, cleanup]. `mapCell` is the one of `@isograph/runtime`.
            return [mapCell(page, ({ presidentsConnection }) => presidentsConnection), cleanup] as const;
          },
          [loadMoreTerms],
        );
        …
      }
      …
    });
    ```

12. [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx), the top-level `fn` `loadFavorites`. Before, it is `fn(ids: Array<PresidentId>) => Cell* { match presidents(ids) { … Ok => { presidents { terms { match fetch { … Ok => { Card } } } } } } }`. The `match fetch` moves into the new component field `TermRef.FavoriteCard`, which `loadFavorites` selects below `terms`, as `TimelinePage` selects `TimelineRow` below `edges`. No selection below a list then has a layer.

    ```tsx
    // Root.presidents(ids: Array<PresidentId>): Cell<Async<Result<PresidentList>>>
    // PresidentList.presidents: Array<President>. President.terms: Array<TermRef>.
    const loadFavorites = iso(`
      // The list waits for one request, and each Card then requests its president.
      fn(ids: Array<PresidentId>) => Cell* Async* Result* {
        presidents(ids) {
          presidents {
            terms {
              FavoriteCard
            }
          }
        }
      }
    `);
    // A call returns an ItemCleanupPair of a
    // ReadonlyCell<Async<Result<{ presidents: { presidents: ReadonlyArray<{ terms: ReadonlyArray<{ FavoriteCard: … }> }> } }>>>.

    // in FavoritesPageComponent
    <ReadCell cell={data}> {/* was data.presidents */}
      {(list) => {
        // The two checks stay.
        const { presidents } = list.value.value.presidents; // was list.value.value
        …
        {presidents
          .flatMap(({ terms }) => terms)
          .map(({ FavoriteCard }, index) => (
            <li key={index}>
              <FavoriteCard onSelect={onSelect} /> {/* was the <ReadCell cell={fetch}> */}
            </li>
          ))}
      }}
    </ReadCell>
    ```

    ```tsx
    // demos/presidents/src/application/components/FavoriteCard.tsx, a new file
    import { useCell } from '@isograph/react';
    import { iso } from '../../__isograph/iso';
    import type { SelectProps } from '../component';
    import { EmptyFrame, PendingFrame } from './Frame';

    // TermRef.fetch: Cell<Async<Result<Term>>>
    export const FavoriteCard = iso(`
      field TermRef.FavoriteCard @description(
        "The card appears as soon as its term is there."
      ) => Cell* Async* Result* {
        fetch {
          Card
        }
      }
    `)(({ data }) => {
      // data: ReadonlyCell<Async<Result<{ fetch: { Card: … } }>>>
      return function FavoriteCardComponent({ onSelect }: SelectProps) {
        const term = useCell(data);
        if (term.kind === 'Async.Pending') {
          return <PendingFrame>Loading…</PendingFrame>;
        }
        if (term.value.kind === 'Result.Err') {
          return <EmptyFrame>The term did not load.</EmptyFrame>;
        }
        const { Card } = term.value.value.fetch;
        return <Card onSelect={onSelect} />;
      };
    });
    ```

13. These do not change, because none of their selections has a layer that a type in front removes: `NameplateControls`, `Portrait`, `ZoomablePortrait`, `ZoomControls`, `President.tabTitle`, `Term.yearsInOffice`, the four top-level `fn`s of [App.tsx](../../../demos/presidents/src/application/App.tsx), and each function of a field without a selection set.

[generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts) reads the cell of the page and the cell that `loadMoreTerms` returns.

```ts
const load = async <T>(read: () => Async<Result<T>>) => {
  await vi.runAllTimersAsync();
  const value = read();
  assert(value.kind === 'Async.Ready' && value.value.kind === 'Result.Ok');
  return value.value.value;
};
…
const first = (await load(() => page.getUnsafe().firstPage)).presidentsConnection;
expect(first.edges.map(({ node }) => node.id)).toEqual([1, 2]);

const [next, disposeNext] = page.getUnsafe().loadMoreTerms(first.pageInfo.endCursor);
onTestFinished(disposeNext);
const second = await load(() => next.getUnsafe().presidentsConnection);
expect(second.edges.map(({ node }) => node.id)).toEqual([3, 4]);
```

### The readers that keep a `match` or a layer

- `Nameplate` keeps `match termEnd` and the `match reason` in its arm. `TermEnd` and `DeathReason` are enums without a type argument, so they are no layers, and no type in front removes them.
- `loadMoreTerms` of `TimelinePage` keeps `Cell* { match presidentsConnection(pageSize, after) { … } }`. `useConnectionSpecPagination` takes a cell of the connection inside `Async` and `Result`, and `Async*` and `Result*` would put these layers around an object with the key `presidentsConnection`.
- `TimelinePage` keeps the `Option` of `PageInfo.endCursor`, which `useConnectionSpecPagination` takes as it is.
- `MountRushmorePage` keeps the `Option` of `SillyPet.birthday`. Its sentence leaves the year out for `None`, and `Option*` would make the whole page `None`.
- `PetDetails` keeps the `Async` of `favoritePhrase` with `*_`, and its `Option`, as its literal on `i2` does.
- `PresidentRef.fetch` and `TermRef.fetch` in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts) keep `=> { when Id { fetch } }`. Each function returns the cell of `fetch` as its own value.
- `NameplateControls`, `Portrait`, `ZoomablePortrait` and `ZoomControls` call `useCell` on `isFavorite` and `zoom`. These fields have the type `_`, and nothing acts on a `_`.

## Why

The owner decided that the demos use the types in front of a selection set everywhere. After this PR, the demos have each form at least once: starred types (`PetCard`), a type that introduces a name with its entries (`PetDetails`, `loadFacts`), a `*_` (`PetDetails`), a block after an alias (`HomePage`, `GalleryPage`), a block after the `=>` of a nested `fn` (`loadFacts`) and a block after the `=>` of a top-level `fn` (`loadFavorites`).

## Changes

1. The 13 literals, the 15 components, the new file `FavoriteCard.tsx` and the two tests of the lists above.
2. The generated files of both demos, and [graph.mmd](../../../demos/presidents/graph.mmd) and [graph.dot](../../../demos/presidents/graph.dot) from `./scripts/regenerate-demo-graphs.sh`.
3. [graphql.md](../../../docs-website/docs/plugins/graphql.md) and [introduction.md](../../../docs-website/docs/plugins/introduction.md). Each code block with the title `PetCard.tsx`, `HomePage.tsx` or `PetPage.tsx` of `demos/pets/src` shows the lines of that file after this PR. In `graphql.md`, the paragraph after `PetCard.tsx` describes `useCell(data)` and its two checks, and the paragraph after `PetPage.tsx` says that `Option*` removes the `Option` of `pet` and that the component checks `Option.None` on the value of the page.
4. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md). A selection of the president of a term is `president { fetch { … } }`. A selection set removes the layers with types in front, and a component reads one cell and checks each `kind` once. The items for Gallery, Mount Rushmore, Favorites and Timeline and the paragraphs for `RevealFunFact` and `Card` describe the literals above. Both facts of `RevealFunFact` appear together.

## Tests and demo

The PR is the demo change, and it adds no test. The pages show the same text as before, with two exceptions.

- The middle of the Gallery shows "The president did not load." when the request of the term fails, which was "The term did not load.".
- `RevealFunFact` shows one "Loading…" until both facts are there, and "The facts did not load." with one "Try again" if one request fails. It showed each fact with its own state.

The typecheck of both demos, the first test of `app.test.ts` and `generatedPlan.test.ts`, which fail after [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), pass again.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`. Every command passes.

```sh
cargo build --locked -p ts_graphql_react_isograph_cli -p isograph_test_plugin_cli
target/debug/isograph format --check --config demos/pets/isograph.config.json
target/debug/isograph format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), after which a type in front of a selection set removes its layers.
- [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), after which the braces after `pet(id)` under `Cell* Async* Result* Option*` are on `Pet`.
- [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md), for the type `Cell<SillyMood>` of `SillyPet.mood`.

## Approval

`AGENTS.md` asks for no PR and no approval for a change of a demo, of a test and of the docs, and this PR changes nothing else. [enum-block-prs.md](./enum-block-prs.md) lists it with the approval of the owner.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- A component with `Cell*` in front of its selection set renders again as a whole each time one removed cell holds a new value. Six components subscribed to one part by itself before.
  - `HomePage` renders again when one pet arrives, where one `Card` did.
  - `Lineage` renders its card again when its predecessor arrives, where the `ReadCell` of the predecessor did.
  - `TimelineRow` renders its card again when the facts arrive, where the `ReadCell` of the facts did.
  - `GalleryPage` renders again when the term or its president arrives, where the `ReadCell`s in the middle did.
  - `LineagePage` renders again when the term or its president arrives, where the `ReadCell` of the term did.
  - `MountRushmorePage` renders again when one term arrives, where the `ReadCell` of one face did.
- The block `hero` of `GalleryPage` has one `Result`, so a failure of `term` and a failure of `fetch` show one message.
- `loadFacts` gives one `Async<Result<…>>` for both facts, so the component shows both together and has one message.
- `loadPage` of `TimelinePage` takes the connection out of the object of the block with `mapCell`, because a block has a key for each selection.
- `ReadCell.tsx` stays, and `FavoritesPage.tsx` is its one user.
- `FavoriteCard` has no `log('constructing', …)`, because its `self` is an enum value.
- The names `TermRef.FavoriteCard`, `FavoriteCard.tsx`, the aliases `hero`, `earlier`, `title` and `facts`, and the names `page`, `pets`, `card`, `nameplate`, `row`, `predecessor`, `factList`, `heroContent`, `lineage`, `face` and `Facts` in the components are proposals.
