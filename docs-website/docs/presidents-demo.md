# Presidents demo

The [presidents demo](pathname:///demos/presidents/) is a React app that shows painted portraits of the U.S. presidents from George Washington to Richard Nixon. It runs on the Isograph runtime and on the files that the Isograph compiler generates from the app's iso literals and standalone declarations. The [mental model](./design-docs/mental-model.md) defines the terms used on this page.

## What the demo shows

The demo has five views.

- The Gallery shows the selected president between his predecessor and successor. Select a smaller portrait, use Previous and Next, or press the left and right arrow keys to change presidents. The − and + buttons on the large portrait change the zoom in half steps from 1× to 3×. The × button restores the original size. Choose Favorite on the nameplate to add a medal to the portrait.
- Lineage lists the selected president and his predecessors back to Washington.
- Mount Rushmore shows the four presidents carved on the mountain. Selecting a face opens that president in the Gallery.
- Favorites lists the presidents you marked in the Gallery. Each card opens the president’s first term. Grover Cleveland appears once, even if you chose Favorite during his second term.
- All terms lists all 37 terms in order, ten per request. Scrolling near the end loads the next ten. One page request in ten fails and shows its error and Retry below the terms that already loaded. Cleveland appears twice, as the 22nd and the 24th president.

The log beside the page records navigation, requests, field construction and cleanup.

A simulated endpoint answers each request from an in-memory table after a random delay. The portraits are in the public domain, and [`CREDITS.md`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/CREDITS.md) lists their sources.

## Reading the source

The source is in [`demos/presidents/src`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src). Two folders correspond to the [layers](./design-docs/mental-model.md#layers). [`application`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src/application) defines pages and components with iso literals. Each component selects its own data. [`data-layer`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src/data-layer) defines the types, data fields and simulated endpoint. Components select data fields by name. The zoom controls import the list of allowed zoom levels from `fields.ts`.

[`App.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/App.tsx) maps each URL fragment to an [entrypoint](./design-docs/mental-model.md#entrypoint). The entrypoint constructs the page and returns a component and a cleanup. Each page is a field on `Root`. The demo defines the root record as `null` and passes it as the first argument to every entrypoint. Gallery and Lineage take a `TermNumber`, Favorites takes an array of president IDs, All terms takes a `PageSize`, and Mount Rushmore takes no further arguments. When the route changes, the app runs the previous page’s cleanup.

[`entities.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/entities.ts) declares `Root` with the TypeScript type `null`. [`entities.iso`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/entities.iso) defines `Term` as a continuous stretch in office. Cleveland has two terms, Nos. 22 and 24. Each term has a `TermNumber` and a `President` with an ID, name, portrait and credit. Both `start` and `end` have type `Year`, so passing a year to `term(termNumber)` is a type error. The compiler generates the TypeScript types in `__isograph/types.ts`. In [`fields.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/fields.ts), `termFromResponse` converts each row from the [simulated endpoint](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/fakeEndpoint.ts) to a `Term`. The function brands the name as `Name`, which remains a string at runtime.

- [Gallery](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/GalleryPage.tsx) at `#/gallery/3` selects `term(termNumber)`. The `as Some` selection returns `Nameplate` on the term and `TabTitle` and `ZoomablePortrait` on its president. If the endpoint has no term with that number, the `Some` property is `null`. [`TabTitle`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/TabTitle.ts) declares `@disposable` so it can restore the browser tab’s title when the user leaves.
- [Lineage](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/LineagePage.tsx) at `#/lineage/3` selects [`Term.Lineage`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Lineage.tsx) once. The component selects itself on each preceding term until the predecessor field returns `None`.
- [Mount Rushmore](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/MountRushmorePage.tsx) at `#/mount-rushmore` selects `term` four times under aliases such as `washington: term(TermNumber(1))`. A separate Suspense boundary lets each face appear as soon as its request finishes.
- [Favorites](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/FavoritesPage.tsx) at `#/favorites` selects `terms(ids) { number Card }`. Each time the page opens, `favoriteIds()` reads the stored IDs as an `Array<PresidentId>`. Each president’s ID stays the same if the display name changes. The endpoint returns the first term of each president in presidential order. The [`promisedRecords` wrapper](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/promisedRecord.ts) applies the selection to each term in a single response and combines the cleanups.
- [All terms](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/AllTermsPage.tsx) at `#/terms` selects `allTerms(pageSize) { number Card }`. The field returns [`paginated`](https://github.com/isographlabs/isograph/blob/i2/libs/isograph-react/src/paginated.ts) from `@isograph/react`, which makes one request at a time and keeps the results in memory. The component passes that list of requests to [`useConnectionSpecPagination`](https://github.com/isographlabs/isograph/blob/i2/libs/isograph-react/src/useConnectionSpecPagination.ts), which joins the terms from every request into one list. The hook returns `fetchMore` while the endpoint has more terms and `retry` after a failed request.

[`Card`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Card.tsx) and [`Nameplate`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Nameplate.tsx) both select `number` and `yearsInOffice` on `Term`. The card selects `president { Portrait name }` and passes the display width as a React prop in `<data.president.Portrait width={136} />`. The nameplate selects `president { name { asString { uppercase } } }` to display the name in capitals.

## How a term ended

The nameplate uses `match termEnd`. Each arm selects only the data it can display.

- Jefferson (No. 3) completed his term. The `Completed` arm needs no additional fields.
- Lincoln (No. 16) died in office. The `DiedInOffice` arm selects the date and Andrew Johnson’s name. Inside that arm, `match reason` selects [John Wilkes Booth’s name](https://www.nps.gov/foth/learn/historyculture/faq-the-assassination.htm) under `Assassination`. The four other causes carry no additional data. The [House history of presidential terms](https://history.house.gov/Institution/Presidents-Coinciding/Presidents-Coinciding/) lists the dates and successors.
- Nixon (No. 37) resigned. The `Resigned` arm selects the effective date and a link to his [letter in the National Archives](https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf).

The Stepper uses `as Some { number }` because it needs only a neighbor’s number. When the neighbor is absent, the button is disabled.

## How components share a cell

The fields below return cells that components read with `useCell` from `@isograph/react`. Calling `set` updates every component subscribed to that cell.

- [`Portrait`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Portrait.tsx) and [`NameplateControls`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/NameplateControls.tsx) share `President.isFavorite`. The Favorite button writes `'true'` or `'false'` to local storage. The medal appears on the large portrait and on cards, even after a reload. [`storage.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/storage.ts) creates one listener for changes in other tabs. The app removes it on unmount.
- [`ZoomablePortrait`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/ZoomablePortrait.tsx) selects `Portrait`, `zoom` and `ZoomControls`. Both components read `President.zoom`. When the controls change the zoom level, the portrait scales and the controls disable the buttons that have reached their limits. The field holds the zoom level in memory, so returning to the gallery creates a new cell at 1×.

## What to look for in the log

- The Gallery constructs `isFavorite` and `zoom` once for the selected president. Toggling Favorite or changing the zoom redraws the subscribed components without constructing either field again.
- Opening the Gallery starts three requests at once for the president, his predecessor and his successor. The page selects each neighbor’s card and [`Stepper`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Stepper.tsx) selects each neighbor’s number. The log shows one request per neighbor.
- Stepping to another president while requests are in flight writes `destroying` for each field with a cleanup that the old entrypoint constructed, and `request cancelled` for each request that had not ended.
- The Lineage sends one request after another. Each predecessor is requested when the president after him has arrived, and the line ends when the endpoint answers null.
- Mount Rushmore starts four requests at once, `/presidents/1`, `/presidents/3`, `/presidents/26` and `/presidents/16`, and each face appears when its own request ends.
- If you mark Jefferson and Cleveland as favorites, opening Favorites starts one request for both cards, `/presidents?id=Grover+Cleveland&id=Thomas+Jefferson`.
- All terms starts with `/presidents?first=10`. The next request is `/presidents?after=10&first=10`. Each page constructs fields only for its own terms.
