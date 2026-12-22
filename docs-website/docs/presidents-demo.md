# Presidents demo

The [presidents demo](pathname:///demos/presidents/) is a React app that shows painted portraits of the U.S. presidents from George Washington to Richard Nixon. It runs on the Isograph runtime and on the files that the Isograph compiler generates from the app's iso literals. The [mental model](./design-docs/mental-model.md) defines the terms used on this page.

## What the demo shows

The demo has three views.

- The Gallery shows the selected president between his predecessor and successor. Select a smaller portrait, use Previous and Next, or press the left and right arrow keys to change presidents. The − and + buttons on the large portrait change the zoom in half steps from 1× to 3×. The × button restores the original size. Choose Favorite on the nameplate to add a medal to the portrait.
- Lineage lists the selected president and his predecessors back to Washington.
- Mount Rushmore shows the four presidents carved on the mountain. Selecting a face opens that president in the Gallery.

The log beside the page records navigation, requests, field construction and cleanup.

A simulated endpoint answers each request from an in-memory table after a random delay. The portraits are in the public domain, and [`CREDITS.md`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/CREDITS.md) lists their sources.

## Reading the source

The source is in [`demos/presidents/src`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src). Two folders correspond to the [layers](./design-docs/mental-model.md#layers). [`application`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src/application) defines pages and components with iso literals. Each component selects its own data. [`data-layer`](https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src/data-layer) defines the types, data fields and simulated endpoint. A file in `application` selects the fields of the data layer by name and imports nothing from that folder.

Read the files in this order.

1. [`application/App.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/App.tsx) is the entry. It names three [entrypoints](./design-docs/mental-model.md#entrypoint), one for each view. An entrypoint is a function that takes a record and then the field's arguments, constructs the field on the record with everything that the field selects, and returns the field's value with a cleanup. The app's state is a `Route`, a discriminated union of the three views, together with that route's entrypoint. The URL fragment identifies the route. Examples include `#/gallery/3`, `#/lineage/3` and `#/mount-rushmore`. An unknown route opens No. 3 in the Gallery. `pathOf` and `routeOf` convert between the two. `navigate` sets the fragment, and the `hashchange` listener constructs the entrypoint of the route at the new address, so a step, the back and forward buttons and a pasted link all load a route the same way. An effect runs the cleanup of the previous route's entrypoint once the next one replaces it. The three pages are fields on `Root`, whose record is null. The Gallery and the Lineage declare the argument `number`, so `App.tsx` calls their entrypoints with the number of the president on show after the record. Mount Rushmore declares no argument.
2. [`application/pages/GalleryPage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/GalleryPage.tsx) selects `president(number)`, `predecessor: neighbor(number, Neighbor.Predecessor)`, `successor: neighbor(number, Neighbor.Successor)` and `Stepper(number)`. The two calls to `neighbor` pass different variants of the `Neighbor` enum. The aliases give the component the properties `data.predecessor` and `data.successor`. None of the three records is needed to request another, so their three requests start together, and the page reads each inside a Suspense boundary of its own. Its function receives that data and returns the page's component. Inside `president(number)`, `as Some` selects `TabTitle`, `ZoomablePortrait` and `Nameplate` when the lookup succeeds. If the endpoint returns `None`, the `Some` property is `null`.
3. [`application/components/Portrait.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Portrait.tsx) selects `name`, `portraitUrl`, `portraitCredit` and `isFavorite`. The width only changes how the image renders, so [`Card.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Card.tsx) passes it as a prop in `<data.Portrait width={136} />`. Both the card and [`Nameplate.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Nameplate.tsx) select `term { yearsInOffice }`. The field `Term.yearsInOffice` formats a range such as `1789–1797` or a single year such as `1881` for Garfield. [`Stepper.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Stepper.tsx) is a field on `Root` that declares the argument `number`. It selects the same two neighbors as the Gallery under the aliases `previous` and `next`. The Stepper needs each neighbor’s number, while the Gallery needs the card. The two components share one request for each neighbor.
4. [`application/components/Lineage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/Lineage.tsx) is a component that selects itself on the predecessor's record. [`application/pages/LineagePage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/LineagePage.tsx) selects it once, on `president(number)`.
5. [`application/components/TabTitle.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/TabTitle.ts) is a field that is not a component. It sets the title of the browser tab and is declared `@disposable`, so it returns a cleanup that sets the title back.
6. [`application/pages/MountRushmorePage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/MountRushmorePage.tsx) selects `president` four times, each with a constant number under an alias. The selections are `washington: president(1)`, `jefferson: president(3)`, `roosevelt: president(26)` and `lincoln: president(16)`. Each selection is a step of its own and sends a request of its own, and the page reads each face inside a Suspense boundary of its own.
7. [`data-layer/entities.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/entities.ts) declares the demo’s iso types. Only `Root` needs a TypeScript backing type because its value is `null`. [`data-layer/fields.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/fields.ts) declares the fields that the application selects. [`data-layer/promisedRecord.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/promisedRecord.ts) states what a field declared with `to` returns, and [`data-layer/fakeEndpoint.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/fakeEndpoint.ts) is the endpoint.

The compiler writes the folder `__isograph`. No file in it is written by hand.

The declaration `struct President` describes the record that the endpoint returns. The compiler generates the TypeScript type from the five fields in that declaration. When a request succeeds and returns a record, `fetchPresident` applies `brand<President>` to the record inside the promise wrapper.

The declaration `struct Name(String)` gives a president's name a distinct type. The compiler generates a branded string type for `Name` in `__isograph/types.ts`. In `fields.ts`, `fetchPresident` applies `brand<Name>(body.name)` to the string from the endpoint. The value remains a string at runtime.

`Nameplate` selects `name { asString { uppercase } }`. The field `President.name` returns a `Name`. The field `Name.asString` returns the underlying `String`, so the component can select `String.uppercase`.

## How components share a value

Each mutable field returns a value that components read with `useValue` from `@isograph/react`. Calling `set` updates every component subscribed to that value.

- `Portrait` and [`NameplateControls`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/NameplateControls.tsx) share `President.isFavorite`. The Favorite button writes `'true'` or `'false'` to local storage. The medal appears on the large portrait and on cards, even after a reload. [`storage.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/storage.ts) creates one listener for changes in other tabs. The app removes it on unmount.
- [`ZoomablePortrait`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/components/ZoomablePortrait.tsx) selects `Portrait`, `zoom` and `ZoomControls`. Both components read `President.zoom`. When the controls change the zoom level, the portrait scales and the controls disable the buttons that have reached their limits. The field holds the zoom level in memory, so returning to the gallery creates a fresh value at 1×.

## What to look for in the log

- The Gallery constructs `isFavorite` and `zoom` once for the selected president. Toggling Favorite or changing the zoom redraws the subscribed components without constructing either field again.
- Opening the Gallery starts three requests at once for the president, his predecessor and his successor. The page and the Stepper both select the predecessor and the successor, and the log has one request for each. From one navigation until the last request of that navigation ends, no URL is requested twice.
- Stepping to another president while requests are in flight writes `destroying` for each field with a cleanup that the old entrypoint constructed, and `request cancelled` for each request that had not ended.
- The Lineage sends one request after another. Each predecessor is requested when the president after him has arrived, and the line ends when the endpoint answers null.
- Mount Rushmore starts four requests at once, `/presidents/1`, `/presidents/3`, `/presidents/26` and `/presidents/16`, and each face appears when its own request ends.
