# A confirmed deletion followed by a partial write

The store must apply confirmed writes in layer order, even when their responses arrive in the opposite order. If a write recreates a deleted record with only `size`, a reader must find `size` and no older fields. If the deletion rolls back, the same write changes only `size` on the original record.

## What a deletion means

The [upstream store](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/IsographEnvironment.ts#L146-L173) allows `null` at two levels above a field.

```ts
type StoreLayerData = {
  [index: TypeName]: {
    [index: DataId]: StoreRecord | null;
  } | null;
};
```

- `{ Pet: { '1': null } }` deletes one record. A [record lookup](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L30-L93) returns `null`. If a newer layer supplies a record, lookup of a missing field stops at the deletion.
- `{ Pet: null }` clears the entire set of records of type `Pet` when [merged into the base](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L191-L213). A lookup then returns `undefined` for each missing ID.

A GraphQL response such as `{ data: { pet: null } }` clears only the link on the query record. Other links to the pet still work. Upstream [normalizes network and optimistic responses](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L253-L322) and [applies local edits](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/startUpdate.ts#L192-L277) by writing fields. [Garbage collection](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/garbageCollection.ts#L97-L115) removes entries from the base.

None of those operations writes a null record or type map into a response layer. The example exercises the store functions directly. An app can modify [the environment's store data](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/IsographEnvironment.ts#L176-L194), but loading a base alone cannot produce a deletion in a later layer.

## Two writes to the same pet

The base holds these records.

```json
{
  "Query": { "__ROOT": {} },
  "Pet": { "1": { "size": 4, "color": "red" }, "2": { "size": 3 } },
  "Page": { "1": { "size": 8 } }
}
```

The example creates these layers from oldest to newest.

1. An unrelated optimistic write sets `Page/1.size` to `1`. It stays pending so the next two responses must wait before they can merge into the base.
2. A request may delete `Pet/1`. In the confirmation case the optimistic layer is empty and the response writes `{ Pet: { '1': null } }`. In the rollback case the optimistic layer contains that deletion and the request fails.
3. A later request writes `{ Pet: { '1': { size: 7 } } }` both optimistically and on confirmation.
4. A local update sets `Page/1.hasColor` to the result of `'color' in record` on the visible `Pet/1`. The store [runs the update again](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L344-L375) when an earlier layer changes.

The example calls [`subscribeToAnyChangesToRecord`](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L119-L131) for `Pet/1` just before the deletion request settles and unsubscribes just after. After both requests settle, the unrelated write rolls back and the store merges the remaining layers into the base. The following results reproduce in upstream and in the proposed `@isograph/store`.

### The response confirms the deletion

Before confirmation, the reader sees `{ size: 7, color: 'red' }`. At confirmation, the callback should run once and read `size === 7`, `color === undefined` and `hasColor === false`. Those values should persist.

- If the size response arrives first, the reader keeps seeing red and `hasColor` stays true.
- If the deletion response arrives first, the reader initially gets the expected values. When the size response arrives, red returns while `hasColor` is still false. When the unrelated write rolls back, the local update runs again and sets `hasColor` to true.

In both orders the subscriber receives no callback and the base ends with `{ size: 7, color: 'red' }`.

### The deletion rolls back

Before rollback, the reader sees only `{ size: 7 }`. In both orders, rollback correctly restores red and sets `hasColor` to true. The callback should run once and read those values. It never runs, so a component waiting for the callback can keep displaying the old result.

## What the merge loses

[The replacement code](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L423-L507) merges adjacent confirmed layers. If the size response arrives first, the store merges it into the replacement for the deletion. In the other order, the store merges the size response into its already confirmed parent.

Both merges replace `null` with an empty record and copy `size` into it. The resulting `{ size: 7 }` looks exactly like an edit to a record that always existed. A read can now obtain `color` from the older base. When the store finally copies `size` into the base, the old `color` survives there too. Applying the deletion to the base first and then writing `size` leaves only `{ size: 7 }`.

The store also merges the changed layers into two temporary objects to [find which IDs changed](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L521-L564). Both objects contain only `{ size: 7 }` for this pet. The comparison misses both the disappearance of `color` on confirmation and its return on rollback. Record notifications must account for changes to fields that a reader can obtain from older layers.

## When the response clears all pets

With `{ Pet: null }` in the confirmed response, the same size write should recreate only `Pet/1` with `{ size: 7 }`. The example also subscribes to `Pet/2`. The store should notify subscribers to both pet IDs. The subscriber to `Pet/2` should now find no record. The separate `Page/1` record survives and its `size` returns to `8` when the unrelated write rolls back.

In both response orders, the reader still finds red and the entire `Pet/2` record, and neither pet subscriber receives a callback. Here the problem starts even before the layers merge. The [lookup](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/optimisticProxy.ts#L34-L46) treats a null type map as an absent entry and continues to the parent layer. The later merge creates a map containing only the size write, so the base retains every other pet.
