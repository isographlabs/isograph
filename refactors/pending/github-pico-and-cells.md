# Pico and Cells in a GitHub review

The [GitHub demo](./github-demo.md) could use Pico to compute which files still need answers and expose each result as a read-only cell. The inbox, the review header and the file tree could share the computation. A component would still call `useCell`. This is a proposal for after the GraphQL plugin work, based on reading the implementations. No comparison of their speed or memory use ran.

## A review that changes while it is open

The reviewer opens a PR with three unresolved conversations. Two are in the parser and one is in the formatter. The inbox row says `3 unresolved`. The review header shows the same count. The file tree shows `2` and `1`. The reviewer chooses `Unresolved only`, opens the formatter and starts a reply.

One response reports that someone resolved the formatter conversation and opened another in the parser. The parser count changes to three. The formatter count changes to zero. The total stays at three. A reviewer should never see an intermediate total of two. The filter removes the formatter from the list of matches. The open diff and reply stay in place, with a link to the next matching file. A resolved conversation can still contain an unsent reply.

The app can explain this interaction beside the unchanged count. The question `Why did the file list change but the total stay at 3?` opens the two field selections and the TypeScript that computes the total. An example can show the change from `2 + 1` to `3 + 0`. A claim about which components actually rendered needs a trace of the running app. The explanation switch can hide the example without changing any review data.

## What belongs together

- The source of a fact can be a response, a local edit or a preference. The app accepts or rejects an incoming revision before writing it. Batching does not tell the app whether an old response can overwrite a new one.
- The app can replace one immutable snapshot or update separate sources in a batch. Both can make a response visible at once. Replacing one snapshot makes every projection of that snapshot a candidate for recomputation. Separate sources require stable identities and a way to commit related writes together.
- The dependencies of a result can be fixed, chosen by a branch or drawn from a changing collection. The file count depends on the conversations in that file. The filter `All files` needs only file membership and order. `Unresolved only` also needs each file's count. A change to a reply's text affects neither result.
- The consumer can ask for a snapshot or subscribe to changes. A subscription can end independently of the request, the draft and the cached computation. A reviewer closing the file tree still needs the header. Closing the PR still leaves a draft to return to.

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/subscribe.ts#L63-L123) checks which fragment subscriptions visited records touched by a write and reads those fragments again. Its [PR view](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/demos/github-demo/src/isograph-components/PullRequestDetail.tsx#L6-L16) reads general comments. Counting unresolved review conversations requires separate thread data. In this proposal, changing a comment body leaves the resolution source alone.

## What the app would compute

The app would share a review model between views of the same account, repository, PR and comparison. The model would group threads by stable identity and keep their resolution state separate from their bodies. A file would hold a source for membership and a derived count. The PR would hold a source for its files. The [Pico rule for a memo](../../docs-website/docs/design-docs/pico.md#a-memo-returns-one-fact) applies here. Only a consumer that needs an aggregate reads the list. An individual row asks for its own count.

This sketch uses the [existing TypeScript Pico API](../../libs/pico-js/src/index.ts). It shows the case where all pages have arrived. The count covers unresolved threads, including outdated ones. The app groups threads without a current file under a separate entry so that each thread contributes once.

```ts
import {
  createDerivedNode, readDerived, readSource,
  type DerivedNode, type SourceNode,
} from '@isograph/pico';

type Thread = { readonly resolved: SourceNode<boolean> };
type FileReview = { readonly unresolved: DerivedNode<number> };

function unresolvedInFile(threads: SourceNode<ReadonlyArray<Thread>>) {
  return createDerivedNode((caller) =>
    readSource(caller, threads).reduce(
      (count, thread) => count + (readSource(caller, thread.resolved) ? 0 : 1),
      0,
    ),
  );
}

function unresolvedInReview(files: SourceNode<ReadonlyArray<FileReview>>) {
  return createDerivedNode((caller) =>
    readSource(caller, files).reduce(
      (count, file) => count + readDerived(caller, file.unresolved),
      0,
    ),
  );
}
```

The model creates each derived node once and shares its handle. Calling `unresolvedInReview` twice would create independent caches. A source for the ordered collection records membership even when the collection is empty. Reading a mutable JavaScript map inside the computation would miss new entries. Pico [updates dependencies on each run](../../libs/pico-js/src/graph/recompute.ts#L42-L91). When the reviewer clears the filter, the computation of matching files can stop reading the counts. The total still reads them.

The [write batch](../../libs/pico-js/src/batch/batch.ts) commits the resolution change and the new thread membership together. The app prepares and checks the complete update before opening the batch. It closes the batch synchronously in `finally`. Pico commits pending writes even after an exception. The file counts change. Pico recomputes the total, compares it with its last result using `===` and skips both total callbacks. Rebuilding an object such as `{ count: 3 }` would defeat the comparison.

When more pages remain, the UI can say `3 unresolved in loaded threads`. A failed page keeps the loaded conversations and offers retry. The app must know whether it has all pages before it says `All conversations resolved`. That fact belongs to pagination. Neither a cell nor Pico infers completeness from a zero count.

## How a component observes the result

[A read-only cell](../../libs/isograph-runtime/src/cell.ts#L3-L12) supplies a current value and an independent cleanup for each subscription. [`useCell`](../../libs/isograph-react/src/index.ts#L12-L25) gives React those operations. The proposed adapter would live with the demo's review model. Its first result would be the number of unresolved conversations.

```ts
function reviewCountCell(count: DerivedNode<number>): ReadonlyCell<number>;
```

- `getUnsafe()` calls [`readDerivedOutsideComputation(count)`](../../libs/pico-js/src/graph/read.ts#L128-L150). A render that never commits acquires no permanent retain. A number stays equal even if Pico disposes its cache and recomputes it. Returning a newly allocated object after disposal would need a separate check for stable snapshots.
- `subscribe(onChange)` calls [`retainDerivedNode`](../../libs/pico-js/src/retention/retain.ts#L17-L58), reads the current count and returns that count with a cleanup. Each subscriber owns its own retain. Cleanup removes any pending notification for that subscription and calls `releaseRetain` once.
- The Pico callback records which subscription needs notification. The app calls the cell listeners after `endWriteBatch` returns, reading the latest value for each still active subscription. The same rule applies after a standalone `writeSource`. This requires the review model to own all writes. [Pico forbids writes, retains and releases inside callbacks](../../libs/pico-js/docs/contracts.md#contracts-for-correctness). Passing arbitrary cell listeners straight to Pico could violate that contract when a listener replaces a subscription. A cell that only reports changes to the derived count also cannot promise a callback for every source write.
- The last release lets Pico [dispose the cached result and its edges](../../libs/pico-js/docs/lifetimes.md#disposal-and-garbage-collection). The app still owns its lookup maps. An account change discards that account's model and detaches its incoming updates. A field with `@disposable` owns the lifetime of a request or subscription. A [nested plan](../../libs/isograph-runtime/src/executionPlan.ts#L203-L241) still owns the resources it constructs. A pure Pico computation cannot take over that cleanup.

## Where to use Pico

For a preference such as `Explain Isograph`, a [stored cell](../../libs/isograph-runtime/src/storage.ts) already reads the browser's value and follows changes in other tabs. For a single source and a projection, [`mapCell`](../../libs/isograph-runtime/src/cell.ts#L35-L54) caches the last input and output. For a changing inner cell, `flatMapCell` switches subscriptions. The [block runtime](../../libs/isograph-runtime/src/removeLayers.ts#L80-L93) uses those operations internally. Multiple readers alone are no reason to switch. [The portrait and its controls](../../demos/presidents/src/application/components/ZoomablePortrait.tsx#L6-L42) already share one zoom cell.

For the review counts, one cell containing the whole immutable review would also prevent intermediate totals. That is the simplest alternative when the inbox and detail page never overlap or when the app only gets whole snapshots. With independently updated cells, [`collectCells`](../../libs/isograph-runtime/src/cell.ts#L78-L107) reads every input for each notification and subscribes to each input for each subscriber. Two separate writes can expose the intermediate total. Copying the cells into Pico one notification at a time preserves that problem. The owner of the response needs to know which writes belong together.

Pico keeps [nodes](../../libs/pico-js/src/graph/nodes.ts), [edges](../../libs/pico-js/src/graph/edges.ts) and retains. A cell created by `createCell` keeps a value, closures and a listener set, and copies the listeners on each write. A comparison of latency and memory use would need measurements on equivalent workloads. In the sketch, toggling one thread still scans the threads in its file and, if the file count changes, the counts of all files. Other files need no scan of their threads. Filtering and pagination can change the work substantially.

I would use Pico for the shared review calculations when the app owns those related writes and multiple screens consume the same derived facts. I would keep ordinary cells for isolated values and keep the existing Isograph field and React APIs. [Puchi](../../libs/puchi/README.md#sources-derived-values-and-subscriptions) offers callable readers over Pico with implicit tracking. It keeps the callback restrictions, so adopting it would still require the same decision about notification timing. Replacing every cell with a Pico source would also require a derived node to retain for callbacks and would change how equal writes behave. The [existing runtime proposal](./runtime/runtime-model.md#open) already asks how to avoid partial updates. A future decision about using Pico throughout the runtime should follow a working answer for that case, including callers that supply their own cells and callers that end a subscription during notification.
