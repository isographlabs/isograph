# Construction demo

The [construction demo](pathname:///demos/presidents/) is a React app, "The Presidential Almanack", that shows painted portraits of the U.S. presidents from George Washington to Richard Nixon. It runs on the Isograph runtime and on the files that the Isograph compiler generates from the app's iso literals. The [mental model](./design-docs/mental-model.md) defines the terms used on this page.

## What the demo shows

The demo has three views, and one president is on show at a time.

- The Gallery shows the president on show between the president before him and the president after him. The Previous and Next buttons, the left and right arrow keys and the two smaller portraits step from one president to the next.
- The Lineage shows the president on show and, under him, every president before him that the collection holds.
- Mount Rushmore shows the four presidents carved on the mountain. Selecting a face puts that president on show in the Gallery.

The log beside the page lists what the runtime does as it happens: each navigation, the start of each request and its end or cancellation, and the construction and destruction of fields.

The demo sends nothing over the network. A function in the page answers each request from a table in memory after a random delay. The portraits are in the public domain, and [`CREDITS.md`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/CREDITS.md) lists their sources.

## Reading the source

The source is in [`demos/construction/src`](https://github.com/isographlabs/isograph/tree/i2/demos/construction/src). It has two folders, one for each [layer](./design-docs/mental-model.md#layers). [`application`](https://github.com/isographlabs/isograph/tree/i2/demos/construction/src/application) is what the author of an Isograph app writes: pages and components, each an iso literal with a selection set and a function that returns a React component. [`data-layer`](https://github.com/isographlabs/isograph/tree/i2/demos/construction/src/data-layer) is the layer below: the entities, the fields that read a value off a record, the fields that send a request, and the fake endpoint. A file in `application` selects the fields of the data layer by name and imports nothing from that folder.

Read the files in this order.

1. [`application/App.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/App.tsx) is the entry. It names three [entrypoints](./design-docs/mental-model.md#entrypoint), one for each view. An entrypoint is a function that takes a record and then the field's arguments, constructs the field on the record with everything that the field selects, and returns the field's value with a cleanup. The app's state is a `Route`, a discriminated union of the three views, together with that route's entrypoint: `navigate` constructs the entrypoint of the next route, and an effect runs the cleanup of the previous route's entrypoint once the next one replaces it. The three pages are fields on `Query`, whose record is null. The Gallery and the Lineage declare the argument `number`, so `App.tsx` calls their entrypoints with the number of the president on show after the record. Mount Rushmore declares no argument.
2. [`application/pages/GalleryPage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/pages/GalleryPage.tsx) is a page. Its selection set says what the page needs: `president(number)`, which passes the page's argument on, and under it some components and the cards of the predecessor and the successor. Its function receives that data and returns the page's component. The page selects each component by name and does not state what the component needs.
3. [`application/components/Portrait.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/Portrait.tsx) is the smallest component: three selections and an `<img>`. The component that its function returns takes `width` as a prop, because the width changes only how the portrait is rendered. [`Card.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/Card.tsx) selects `Portrait`, gets a component, and renders it as `<data.Portrait width={136} />`. [`Nameplate.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/Nameplate.tsx) writes a selection set under `name`. [`Stepper.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/Stepper.tsx) selects `predecessor` and `successor` under aliases. The Gallery page selects both as well, with other selection sets, and each is still requested once.
4. [`application/components/Lineage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/Lineage.tsx) is a component that selects itself on the predecessor's record. [`application/pages/LineagePage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/pages/LineagePage.tsx) selects it once, on `president(number)`.
5. [`application/components/TabTitle.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/components/TabTitle.ts) is a field that is not a component. It sets the title of the browser tab and is declared `@disposable`, so it returns a cleanup that sets the title back.
6. [`application/pages/MountRushmorePage.tsx`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/application/pages/MountRushmorePage.tsx) selects `president` four times, each with a constant number under an alias: `washington: president(1)`, `jefferson: president(3)`, `roosevelt: president(26)` and `lincoln: president(16)`. Each selection is a step of its own and sends a request of its own, and the page reads each face inside a Suspense boundary of its own.
7. [`data-layer/entities.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/data-layer/entities.ts) declares the entities and their backing types. [`data-layer/fields.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/data-layer/fields.ts) declares the fields that the application selects. [`data-layer/promisedRecord.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/data-layer/promisedRecord.ts) states what a field declared with `to` returns, and [`data-layer/fakeEndpoint.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/construction/src/data-layer/fakeEndpoint.ts) is the endpoint.

The compiler writes the folder `__isograph`. No file in it is written by hand.

## What to look for in the log

- Opening the Gallery sends three requests: the president, then his predecessor and his successor. The page and the Stepper both select the predecessor, and the log has one request for it. From one navigation until the last request of that navigation ends, no URL is requested twice.
- Stepping to another president while requests are in flight writes `destroying` for each field with a cleanup that the old entrypoint constructed, and `request cancelled` for each request that had not ended.
- The Lineage sends one request after another. Each predecessor is requested when the president after him has arrived, and the line ends when the endpoint answers null.
- Mount Rushmore starts four requests at once, `/presidents/1`, `/presidents/3`, `/presidents/26` and `/presidents/16`, and each face appears when its own request ends.
