# Reference counted pointers

A reference-counted pointer lets several owners share one disposable item. The item is disposed when the last pointer to it has been disposed.

## API

```ts
function createReferenceCountedPointer<T>(
  pair: ItemCleanupPair<T>,
): ItemCleanupPair<ReferenceCountedPointer<T>>;

interface ReferenceCountedPointer<T> {
  isDisposed(): boolean;
  getItemIfNotDisposed(): T | null;
  cloneIfNotDisposed(): ItemCleanupPair<ReferenceCountedPointer<T>> | null;
}
```

- `createReferenceCountedPointer` takes an item with its cleanup and returns the first pointer to the item. The second element of the returned pair disposes that pointer. A second call of it throws an error.
- `cloneIfNotDisposed` returns another pointer to the same item, with a cleanup of its own. It returns `null` if the pointer on which it is called is disposed.
- `getItemIfNotDisposed` returns the item, or `null` if the pointer is disposed. The item can be used only as long as the pointer is not disposed.

To keep an item from one state of an application to the next, clone the pointer for the next state before you dispose the one of the previous state.
