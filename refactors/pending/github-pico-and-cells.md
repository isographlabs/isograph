# Three ways to count unresolved conversations

The [GitHub demo](./github-demo.md) gives us a way to compare Cells alone, Pico alone and Pico behind a read-only cell. These TypeScript sketches explore what the same screen would do in each case. They use existing APIs and have not been run.

## One response changes two files

The reviewer opens a PR with three unresolved conversations. Two are in the parser and one is in the formatter. The inbox row and the review header both say `3 unresolved`. The reviewer chooses `Unresolved only`, opens the formatter and starts a reply.

One response reports that someone resolved the formatter conversation and opened another in the parser. The file counts go from `2 + 1` to `3 + 0`. The total stays at three. The formatter leaves the filtered list. Its open diff and the unsent reply stay in place. The optional explanation beside the count could show why the list changed while the total stayed the same.

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/subscribe.ts#L63-L123) reads a fragment again when a write touches a record the fragment visited. Its [PR view](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestDetail.tsx#L6-L16) reads general comments. This screen needs review threads. Each thread belongs to one group, including a group for threads without a current file. The counts below assume all pages have loaded. With partial data the label could say `3 unresolved in loaded threads`.

## Cells alone

One immutable snapshot per review lets the app publish both changes in one write. The snapshot contains one list of resolution flags per file. The review model shares the mapped cell between the inbox and header.

```tsx
import { createCell, mapCell } from '@isograph/runtime';
import { useCell } from '@isograph/react';

type Review = ReadonlyArray<ReadonlyArray<boolean>>;

function unresolved(flags: ReadonlyArray<boolean>) {
  return flags.reduce((total, resolved) => total + (resolved ? 0 : 1), 0);
}

const files = createCell<Review>([[false, false], [false]]);
const count = mapCell(files, (review) =>
  review.reduce((total, flags) => total + unresolved(flags), 0),
);

function updateReview() {
  files.set([[false, false, false], [true]]);
}

function ReviewCount() {
  return <span>{useCell(count)} unresolved</span>;
}
```

[`mapCell`](../../libs/isograph-runtime/src/cell.ts#L35-L54) caches its last input and output. The new snapshot makes it scan every thread once when observed. Both subscribers receive the value three. [`useCell`](../../libs/isograph-react/src/index.ts#L12-L25) gives React a snapshot that still equals the previous one. The notification and the decision to render are separate.

One cell per file would let rows subscribe independently. Two separate writes through [`collectCells`](../../libs/isograph-runtime/src/cell.ts#L78-L107) could expose a total of two if the formatter updates first. Copying each notification into a Pico source would preserve that intermediate result.

## Pico alone

A [Pico source](../../libs/pico-js/src/index.ts) can instead hold the flags for one file. Each file has a derived count. The list of files is itself a source, so adding or removing a file changes which counts the total reads. A row needs [only its own count](../../docs-website/docs/design-docs/pico.md#a-memo-returns-one-fact).

```ts
import {
  createDerivedNode, createSourceNode, endWriteBatch, readDerived,
  readDerivedOutsideComputation, readSource, releaseRetain,
  retainDerivedNode, startWriteBatch, writeSource,
} from '@isograph/pico';

function file(flags: ReadonlyArray<boolean>) {
  const resolved = createSourceNode(flags);
  const count = createDerivedNode((caller) => unresolved(readSource(caller, resolved)));
  return { resolved, count };
}

const parser = file([false, false]);
const formatter = file([false]);
const files = createSourceNode<ReadonlyArray<ReturnType<typeof file>>>([parser, formatter]);
const count = createDerivedNode((caller) =>
  readSource(caller, files).reduce(
    (sum, entry) => sum + readDerived(caller, entry.count),
    0,
  ),
);

function updateReview() {
  startWriteBatch();
  try {
    writeSource(formatter.resolved, [true]);
    writeSource(parser.resolved, [false, false, false]);
  } finally {
    endWriteBatch();
  }
}
```

The [batch](../../libs/pico-js/src/batch/batch.ts) commits the last write to each source together. The model validates the response beforehand because `finally` commits even after an exception. Both file counts change. Pico recomputes the retained total, compares it with the previous result using `===` and skips both total callbacks. Rebuilding an object such as `{ count: 3 }` would defeat that comparison.

A direct consumer can read a snapshot with `readDerivedOutsideComputation`. To keep observing, it [retains the node](../../libs/pico-js/src/retention/retain.ts#L17-L67) with a callback. The first read supplies the initial value. A React component could use these two operations directly.

```tsx
import { useSyncExternalStore } from 'react';

const snapshot = () => readDerivedOutsideComputation(count);

function subscribe(notify: () => void) {
  let active = true;
  const retain = retainDerivedNode(count, () => {
    queueMicrotask(() => {
      if (active) notify();
    });
  });
  return () => {
    active = false;
    releaseRetain(retain);
  };
}

function ReviewCount() {
  const total = useSyncExternalStore(subscribe, snapshot, snapshot);
  return <span>{total} unresolved</span>;
}
```

[Pico forbids writes, retains and releases in change callbacks](../../libs/pico-js/docs/contracts.md#contracts-for-correctness). A microtask lets the callback return before React can change subscriptions. This introduces a delay. If two writes finish before notification, both notifications can read the newest value. The snapshot itself is available immediately. The functions here belong to one review model, so switching PRs also switches the subscription.

## Pico behind a read-only cell

The same Pico graph and the same `subscribe` and `snapshot` functions can supply the [cell interface](../../libs/isograph-runtime/src/cell.ts#L3-L12). The component would keep using the existing Isograph hook. The model would own one adapter for the total.

```tsx
import type { ReadonlyCell } from '@isograph/runtime';
import { useCell } from '@isograph/react';

const total: ReadonlyCell<number> = {
  getUnsafe: snapshot,
  subscribe(onChange) {
    const cleanup = subscribe(() => onChange(snapshot()));
    return [snapshot(), cleanup];
  },
};

function ReviewCount() {
  return <span>{useCell(total)} unresolved</span>;
}
```

This adapter exposes the latest count. It cannot promise synchronous delivery of every write like [`createCell`](../../libs/isograph-runtime/src/cell.ts#L14-L32). A model that owns every write could instead collect changed subscriptions during the Pico callback and notify active listeners immediately after `endWriteBatch` or `writeSource` returns. A listener that triggers another write or unsubscribes another listener makes that ordering observable. A read-only adapter adds no second writable copy of the count.

## What the choice changes

- With the snapshot cell, one write replaces the review. With either Pico variant, changing a single thread scans the threads in its file and, if the file count changes, the counts of all files. Other files keep their cached counts. A computation of matching files can [stop reading counts](../../libs/pico-js/src/graph/recompute.ts#L42-L91) when the reviewer switches to `All files`. The total still depends on them.
- A cell stores a value, closures and a listener set. `set` copies the listeners. Pico tracks [nodes](../../libs/pico-js/src/graph/nodes.ts), [edges](../../libs/pico-js/src/graph/edges.ts) and retains. The combination adds an adapter. The sketches also vary how the data is split. A comparison of speed or memory would need equivalent data layouts and workloads. The code alone cannot establish that Cells are lighter.
- Each observer owns its cleanup. Closing the file tree leaves the header subscribed. After the last retain and dependent go away, Pico can [dispose the cached value and dependencies](../../libs/pico-js/docs/lifetimes.md#disposal-and-garbage-collection). The app still owns the model and lookup maps. A field with `@disposable` owns request cleanup. The [plan](../../libs/isograph-runtime/src/executionPlan.ts#L203-L241) owns the records it constructs. A draft can outlive every observer of the count.
- A late response can corrupt all three versions. Suppose a refresh starts, the reviewer resolves a thread, and the older refresh returns after the mutation succeeds. The PR head can stay the same throughout. A model could invalidate outstanding refreshes on a confirmed mutation and request a fresh snapshot. A response for another account, PR or comparison belongs to a different model. Neither dependency tracking nor a batch establishes freshness.
