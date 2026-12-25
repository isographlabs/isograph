# FAQ

## Can I install this version from npm?

No. [The quickstart](./quickstart.md) explains what is on npm and how to run the version that these pages describe.

## Does Isograph send requests?

No. The function of a field sends the request, with `fetch` or with any other library. Isograph calls the function, passes its result to the components that selected the field, and runs its cleanup.

## Does Isograph need GraphQL?

No. The compiler reads no GraphQL schema and generates no queries. A field can send a GraphQL query itself, like any other request.

## Where do I add an access token to a request?

Add it in your own code that sends the request, for example in the function `request` from [Fetching data](./external-data-sources.md#a-request).

## Does Isograph cache responses?

No. The store from `createNoopStore()` keeps nothing, and it is the only store in `@isograph/runtime`. If two pages need the same response, the function that sends the request can keep it. [`fetchCache.ts`](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/data-layer/fetchCache.ts) in the presidents demo does this.

Inside one call of a `fn` literal, a field that several components select with the same arguments on the same record is constructed once.

## Can I create the environment in module scope?

Yes. The environment holds only the store, and the store from `createNoopStore()` keeps no data. The presidents demo creates its environment in a module. If your own fields keep responses in module scope, a server that renders pages shares these responses between its users.

## Can I use Isograph without TypeScript?

Yes. The compiler reads `.js`, `.jsx`, `.mjs` and `.cjs` files if `source_files` matches them, and the Babel plugin replaces the `iso` calls in them. The generated files are TypeScript, so the bundler has to accept `.ts` files. An `entity` literal needs a TypeScript file.

## Can I use Isograph without Babel?

A build has to replace the `iso` calls, because the `iso` function throws an error. [The SWC plugin](./how-isograph-works/babel-plugin.md#the-swc-plugin) does this in a build that uses SWC.

## Can I use Isograph without React?

The runtime does not depend on React. The value of a field can be anything, for example a number or a function. `@isograph/react` has the hooks for React.

## Why does a component need `useCell`?

The function of a field receives its data in a cell, which is an object that holds a value. `useCell(data)` reads the value and subscribes the component to later values. At present the value in the cell `data` never changes, but the value in a cell that a field returns can change, as in [Local updates](./local-updates.md). During construction there is no component, and the function reads `data.getUnsafe()`.

## How do I pass props to a component?

The component that a field returns is a normal React component. Its props are the parameters of the inner function, and the parent passes them when it renders the component. `PetCard` in [the introduction](./index.md#fields) takes the prop `onSelect`.

## Should I commit the generated files?

Both ways work. If you commit them, a reviewer can read what changed, and a check in CI can compare them with the output of `isograph compile`. If you do not commit them, run `isograph compile` before `tsc` and before the build.
