# Pico 2

Pico 2 is a variant of [Pico](../pico-js/README.md) in which every node declares what it reads when it is created. The package is private. It exists so that the two libraries can be compared.

```ts
const count = createSourceNode(2);
const price = createSourceNode(5);

const total = createDerivedNode(
  [count, price],
  ([count, price]) => count * price,
);

const retain = retainDerivedNode(total, (value) => console.log(value));
writeSource(count, 3); // logs 15
releaseRetain(retain);
```

There are three kinds of nodes:

- `createSourceNode(value)` holds a value that `writeSource` replaces.
- `createDerivedNode(reads, compute)` has the value that `compute` returns. `compute` receives the values of all `reads` in the same order, and then the previous value of the node.
- `createJoinNode(link)` follows a link. The value of `link` is a node, and the join has the value of that node.

A computation that needs one of two nodes lists both, or uses a join that selects the node.

These functions give the values to the program:

- `readDerivedNode(node)` returns the current value of a derived node or a join.
- `retainDerivedNode(node, onChange)` keeps the value cached. After a write that changed the value, Pico calls `onChange` with the new value. Without `onChange`, it only keeps the value cached.
- `releaseRetain(retain)` ends that.

No function reads a source. To read one, read a derived node that returns its value.

## Selection sets

Each object in the result of a query is a derived node of its own. A change in one object leaves the others as they are. In this example, `foo` and `currentUser` are source nodes, and `currentUser` holds a `User`.

```ts
type User = { name: SourceNode<string>; email: SourceNode<string> };

const userNodes = new Map<User, DerivedNode<{ name: string; email: string }>>();

function userNode(user: User) {
  let node = userNodes.get(user);
  if (node === undefined) {
    node = createDerivedNode([user.name, user.email], ([name, email]) => ({
      name,
      email,
    }));
    userNodes.set(user, node);
  }
  return node;
}

// query { foo, currentUser { name, email } }
const query = createDerivedNode(
  [
    foo,
    createJoinNode(
      createDerivedNode([currentUser], ([user]) => userNode(user)),
    ),
  ],
  ([foo, currentUser]) => ({ foo, currentUser }),
);
```

A write to `foo` computes `query` again. Its `currentUser` is the same object as before, and the computation of the user does not run. A write to `currentUser` moves the join to the node of the other user.

A link that can be empty selects a source that holds `null`:

```ts
const nobody = createSourceNode(null);
createDerivedNode([currentUser], ([user]) =>
  user === null ? nobody : userNode(user),
);
```

A list of links needs no other kind of node. The join follows a node that reads every element:

```ts
createJoinNode(
  createDerivedNode([friends], ([friends]) =>
    createDerivedNode(friends.map(userNode), (values) => values),
  ),
);
```

## When computations run

- A node is necessary if it has a retain with an `onChange` callback, if a necessary node lists it in its reads, or if it is the link of a necessary join. A write refreshes the necessary nodes before it returns, and then calls the callbacks of the nodes that changed.
- Every other node is lazy. It runs when something reads it and what it reads has changed.
- The target of a join is lazy too, unless it is necessary for another reason. The join reads its link first, and then only the node that the link holds now. If a batch removes a record and clears the link to it, the node of that record does not run.
- A write or a batch runs each computation at most once.
- Pico compares the values of derived nodes with `===`. If a derived node keeps its value, the nodes that read it do not run because of it. A computation that builds a new object with the same contents can return the previous value instead. `writeSource` does not compare. A write of the same value to a source runs the nodes that read the source, so only write a value that changed.
- `startWriteBatch()` and `endWriteBatch()` turn several writes into one update. Batches can be nested.

A node stays cached while something retains it or a cached node reads it. A lazy join reads its earlier target until something reads the join again, so a changed link alone does not free that target. Pico puts other cached nodes on a cleanup queue and calls `scheduler.schedule()`. By default, this calls `disposeAll()` when the program is idle. A freed node computes again when something reads it. After the cleanup, Pico holds no reference to the node, so the garbage collector can take it.

## How an update works

Each node has a height that is greater than the heights of the nodes that it reads. A write puts the necessary readers of the source on a queue. It marks each lazy reader as out of date, and goes on above the lazy reader until it reaches necessary nodes, which it also puts on the queue. The update takes the lowest node from the queue and brings it up to date. If the value of the node changed, the update does the same with the readers of that node.

If a necessary node keeps its value, the update does not visit the nodes above it. This does not hold for a lazy node. A write marks all lazy nodes above the source, also those above a node that is going to keep its value. When such a node is read, it checks what it reads, and does not run if nothing changed.

Only a join can start to read another node. It first brings the new target up to date, then moves its edge, and then raises itself and the nodes above it as far as needed. Heights of cached nodes never go down, so a join that alternates between two targets raises nodes only the first time.

If the target is at or above the height that the update has reached, a queued node below the target can still change. The update then marks every node above the queued nodes as possibly out of date, and the target checks what it reads. This costs a visit to each of the marked nodes, and happens at most once for each update.

## Cost compared with Pico

These are the workloads of the experiment in [#1029](https://github.com/isographlabs/isograph/pull/1029) and three more, on a busy machine. Only the direction of the large differences is reliable.

- 100 nodes with callbacks read a projection that changes in one of 20 writes. Pico 2 takes about 80% less time, because the 100 nodes are not visited when the projection keeps its value.
- A chain of 12 lazy nodes takes about twice the time. Pico 2 creates an array of values for each run, and the computation takes the array apart.
- To create, retain and release 100 nodes with callbacks takes two to four times the time.
- A node that reads 1 to 16 sources, a choice between two sources, and a join between two sources take between the same time and twice the time.
- The minified code is 5.8 kB, and the default build of Pico is 8.9 kB. Compressed, these are 2.1 kB and 3.4 kB.

## Contracts

These throw an error:

- A computation or a callback calls Pico. A computation can only create nodes. An `onChange` callback can also call `readDerivedNode`.
- Something is read or retained in a write batch.
- A retain is released twice, or a write batch is ended twice.
- A join depends on itself through the links that it follows.
- Any call after a computation threw, because the graph is only partly updated. This includes graphs that are unrelated to the one that threw. A cleanup that the default scheduler had already planned then throws from its timer, which Node reports as an uncaught exception. Catch errors in the computation and return them as values.
- Any call except `readDerivedNode` and a cleanup after a callback threw, also for unrelated graphs. Catch errors in the callback.

Pico does not check these:

- A computation is synchronous, and its result depends only on the values that it receives. A computation that reads `other.value` through a variable does not run again when it changes.
- A node that a computation creates may capture the values that the computation received. Do not store such a node in a place where it is found for other values.
- Values are not changed after they were given to Pico.
- `SourceNode<Dog>` can be assigned to a variable of the type `SourceNode<Animal>`. A write of another animal through that variable type checks, and nodes that read the source receive a value of the wrong type.
- A write batch ends before the program yields. The state of Pico is shared by everything that imports the module.

These limits apply:

- A chain of more than about 1,000 nodes can overflow the stack when it is read for the first time. A chain of more than about 4,000 cached nodes can also overflow it, on a retain with a callback, on a write below lazy nodes, and on the read after that write. An overflow counts as a computation that threw.
- A computation that receives a list with `n` nodes runs when one of them changes, so a change of one element costs time in proportion to `n`.
