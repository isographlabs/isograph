---
slug: /advanced-usage
---

# Advanced usage

## Returning the previous value

A computation receives its previous result as its second argument. Returning that same value lets dependents reuse their cached results unless another dependency changed. This matters for operations such as `filter`, which allocate a new array even if all the elements stay the same.

```ts
const numbers = createSourceNode([1, 2, 3, 4]);

function isEven(n: number) {
  return n % 2 === 0;
}

function computeEvens(
  callingNode: CallingNode,
  previous: ReadonlyArray<number> | undefined,
): ReadonlyArray<number> {
  const next = readSource(callingNode, numbers).filter(isEven);
  if (
    previous?.length === next.length &&
    next.every(function matchesPrevious(n, i) {
      return n === previous[i];
    })
  ) {
    return previous;
  }
  return next;
}

const evens = createDerivedNode(computeEvens);
```

`filter` returns a new array every time, so without the check every update to `numbers` would give `evens` a new value. With it, updating `numbers` to `[1, 2, 5, 4]` leaves `evens` as the same `[2, 4]` array, and a node that reads only `evens` does not recompute.

## Changing dependencies

A computation records only the nodes it reads on its most recent run. In this example, `selected` initially depends on `useLeft` and `left`. After the switch, writes to `left` no longer invalidate it.

```ts
const useLeft = createSourceNode(true);
const left = createSourceNode(10);
const right = createSourceNode(20);

function computeSelected(callingNode: CallingNode) {
  return readSource(callingNode, useLeft)
    ? readSource(callingNode, left)
    : readSource(callingNode, right);
}

const selected = createDerivedNode(computeSelected);
const selection = retainDerivedNode(selected);
writeSource(useLeft, false);
readDerivedOutsideComputation(selected); // 20. computeSelected now reads useLeft and right.
writeSource(left, 11);
readDerivedOutsideComputation(selected); // 20. Pico reused the result of computeSelected.
releaseRetain(selection);
```

## Nodes with parameters

A computation receives only `callingNode` and `previous`. For a value that depends on a parameter, create one derived node per parameter value, and look each node up however suits your app. For example, with a map:

```ts
const number = createSourceNode(2);
const multipleNodes = new Map<number, DerivedNode<number>>();

function multipleOfNumber(factor: number): DerivedNode<number> {
  let node = multipleNodes.get(factor);
  if (node === undefined) {
    node = createDerivedNode(function computeMultiple(callingNode) {
      return readSource(callingNode, number) * factor;
    });
    multipleNodes.set(factor, node);
  }
  return node;
}
```

## Retaining nodes

A retain keeps a derived result cached while a caller needs it. A component typically retains on mount and releases on unmount. [Node lifetimes and SSR](./lifetimes.md) covers request-scoped state and cleanup.

## Reacting to changes

The flush runs in two phases. First, pico-js refreshes the affected nodes that have callbacks. Then it calls `onChange` once for each retain whose node changed value. Each callback can read the final value of any derived node. Outside a batch, the flush finishes before `writeSource` returns. Inside a batch, `endWriteBatch` runs the flush. Releasing a node’s last callback retain makes the node lazy again.

## Grouping updates

A batch publishes all of its writes together. A second write to the same source replaces the pending value. Change callbacks run before `endWriteBatch()` returns.

```ts
const number = createSourceNode(2);

function computeDoubled(callingNode: CallingNode) {
  return 2 * readSource(callingNode, number);
}
const doubled = createDerivedNode(computeDoubled);

startWriteBatch();
try {
  writeSource(number, 5);
  writeSource(number, 6);
} finally {
  endWriteBatch();
}
readDerivedOutsideComputation(doubled); // 12
```
