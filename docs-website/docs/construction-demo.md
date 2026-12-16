# Construction demo

The [construction demo](pathname:///demos/construction/) is a React app with several tabs. It runs on the Isograph runtime and on the files that the Isograph compiler generates from the app's iso literals. Its source is in [`demos/construction/src`](https://github.com/isographlabs/isograph/tree/i2/demos/construction/src). The [mental model](./design-docs/mental-model.md) defines the terms used on this page.

Each tab is an [entrypoint](./design-docs/mental-model.md#entrypoint). When you select a tab, the app constructs that tab's entrypoint, and the runtime constructs the fields that the entrypoint selects. Some fields start a request for the record that they lead to, and the fields selected on that record are constructed when the request ends. When you select another tab, the app first calls the cleanup of the entrypoint of the tab you left. That cleanup destroys the entrypoint's fields and cancels each request that is still in flight.

The demo's log lists these events as they happen: each navigation, the start of each request and its end or cancellation, and the construction and destruction of fields.

The demo sends nothing over the network. A function in the page answers each request from a table in memory after a random delay.
