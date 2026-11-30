# Would you accept benchmarks for reader lifetimes, batched writes, and projection fan-out?

We’ve been using this suite to compare JavaScript reactivity libraries. Some operations we see during navigation and rendering were hard to isolate with the existing cases. We implemented eight workload families, with 37 configurations, in a fork. Would you be interested in an upstream PR for these workloads, or for a subset? [Implementation and verification](https://github.com/rbalicki2/js-reactivity-benchmark/pull/1).

1. **Hand a computed value from one reader to another.** One effect reads `cond ? x.read() : null` and the other reads `cond ? null : x.read()`. When `cond` flips, the first effect can stop reading `x` before the second starts. If the engine drops the cached value during that gap, the second effect recomputes `x` even though its inputs are unchanged. Variants replace the effect in either order or hide and then show the reader in separate batches. This measures the cost of losing the last reader briefly.
2. **Do old subscriptions make new writes slower?** Subscribe 100 effects to the same price, then unsubscribe all 100. Now change the price. None of those effects should run. We time that write after removing 0, 100, or 10,000 subscriptions. If it gets slower as that number grows, the old subscriptions still cost something. We also time creating and removing the subscriptions themselves.

3. **What does a one-time read cost on later writes?** Create 100 computed values that each read `x`. Read each once and keep them around, but never read them again. A separate effect displays `2 * x`. Now change `x`. Only the display needs an update. Does changing `x` take longer because those 100 values were once read?

4. **What happens when only the read order changes?** A computed list reads `a`, `b`, and `c`, then returns their values in that order. Flip a switch and it reads `c`, `b`, and `a` instead. The list must run again to produce the reversed result. Its three inputs are unchanged. How much does it cost to read the same inputs in a different order?

5. **Does the engine repeat work inside a batch?** An effect displays `2 * x`. In one batch, write `x = 1`, then `x = 2`, then `x = 3`. The effect should run once at the end and display 6. We repeat this with up to 10,000 writes to measure what each extra write costs, even when the effect still runs only once.

6. **What does the engine do between reads?** Read `double = 2 * x` once. There is no effect watching it. Write `x = 1`, `x = 2`, and `x = 3`, each in a separate batch. Only then read `double` again. The answer is 6. How much work did the engine do for the intermediate values 2 and 4, which nobody asked for?

7. **Does changing an email get more expensive as more rows display the name?** A shared computation reads `user.name`, and 1,000 rows display its result. Replace `{name: "Ada", email: "a@old"}` with `{name: "Ada", email: "a@new"}`. The shared computation still returns `"Ada"`, so every row can keep its displayed value. We time that update with 1, 10, 100, and 1,000 readers. We also measure what happens when the name itself changes.

8. **Does one row rereading the name change the cost of the next email update?** Start with the same 1,000 rows. Each row also reads its own selection state. Select row 7. That row reruns and reads `user.name` again. The other 999 rows have no reason to run. Now change only the email. Does the engine still skip the other 999 readers, or does row 7’s reread make the next write visit them all?

The elapsed times and counts answer different questions. Two implementations can deliver exactly the same values and run the same number of effects, yet take different amounts of time to propagate an update through the graph. We’d like to report both. The disposal variants need a way to stop an individual effect through the adapter.

We ran the cases in Node and Chrome with the suite’s 13 default adapters. Each produced 471 timings and 10 explicit capability skips. The proposal works with the frameworks already in the suite.

<!-- End of proposed GitHub issue. -->

<details>
<summary>Local reference: workload examples and additional harness proposals</summary>

## Cases

### 1. A computed briefly has no reader, then is read again

`derived` loses its last reader and gains a new one, with no change to `input`, so `derived` should not be recomputed. The three variants differ only in how the reader goes away.

Failure mode: an implementation that tears a computed down as soon as it has no reader throws away its value and recomputes it when the next reader reads it. Tearing down early frees memory, which is a reasonable choice, but no existing case measures what it costs.

```js
// a. The reader reruns and stops reading derived, in the same batch.
const input = framework.signal(1);
const inFirst = framework.signal(true);
const derived = framework.computed(() => input.read() * 2);
framework.effect(() => {
  if (inFirst.read()) derived.read();
});
framework.effect(() => {
  if (!inFirst.read()) derived.read();
});
framework.withBatch(() => inFirst.write(false));
// derived should not rerun.
```

```js
// b. The reader is disposed and a new one is created.
const input = framework.signal(1);
const derived = framework.computed(() => input.read() * 2);
const dispose = framework.effect(() => derived.read());
dispose();
framework.effect(() => derived.read());
// derived should not rerun.
```

```js
// c. The reader stops reading derived in one batch and reads it again in a later one.
const input = framework.signal(1);
const visible = framework.signal(true);
const derived = framework.computed(() => input.read() * 2);
framework.effect(() => {
  if (visible.read()) derived.read();
});
framework.withBatch(() => visible.write(false));
framework.withBatch(() => visible.write(true));
// derived should not rerun.
```

### 2. Disposed effects leave nothing behind

Effects reading `shared` are created and disposed, over and over, while `input` keeps changing. After an effect is disposed, a write should cost nothing for it, and its memory should be reclaimable.

Failure mode: an implementation that keeps disposed effects linked to `shared` walks every one of them on each later write, and that cost and the retained memory grow with the number of effects ever created.

```js
const input = framework.signal(0);
const shared = framework.computed(() => input.read() * 2);
for (let round = 0; round < rounds; round++) {
  const disposers = [];
  for (let i = 0; i < count; i++) disposers.push(framework.effect(() => shared.read()));
  for (const dispose of disposers) dispose();
  framework.withBatch(() => input.write(round));
}
// The cost of each write should not grow with round, and retained memory should not grow with rounds.
```

### 3. A computed read once with no effect

`unobserved` was read once and has no effect. Nobody will read it again, so it should not be recomputed when `input` changes.

Failure mode: an implementation that keeps `unobserved` linked to `input` walks to it on every write, even though it does not recompute it. With many such computeds, every write pays a walk over all of them.

```js
const input = framework.signal(0);
const observed = framework.computed(() => input.read() * 2);
const unobserved = framework.computed(() => input.read() * 2);
framework.effect(() => observed.read());
unobserved.read();

framework.withBatch(() => input.write(1));
// observed should rerun; unobserved should not.
```

### 4. A computed reads the same computeds in a different order

`list` reads `count` item computeds in the order stored in `order`, and the order is reversed. No item's input changed, so no item should be recomputed. Only `list` and its effect should run.

Failure mode: an implementation that rechecks each item a computed reads, instead of reusing what it read last time, does `count` checks on every reorder, even though nothing an item reads has changed.

```js
const items = [];
for (let i = 0; i < count; i++) items.push(framework.computed(() => i));
const order = framework.signal(items);
const list = framework.computed(() => order.read().map((item) => item.read()));
framework.effect(() => list.read());

framework.withBatch(() => order.write([...items].reverse()));
// items should not rerun.
```

### 5. One batch writes the same input many times

One batch writes `input` `count` times. Only the last value can be seen, so `derived` and its effect should run once.

Failure mode: an implementation that propagates on every write walks the graph `count` times, and one that runs effects per write runs the effect `count` times.

```js
const input = framework.signal(0);
const derived = framework.computed(() => input.read() * 2);
framework.effect(() => derived.read());

framework.withBatch(() => {
  for (let i = 1; i <= count; i++) input.write(i);
});
// derived and the effect should run once.
```

### 6. Many writes with no effect, then one read

`derived` has no effect. `input` is written `count` times, each write in its own batch, and then `derived` is read once. `derived` should run once, however many writes came before the read.

Failure mode: an implementation that does work per write for nodes nobody is watching pays that work `count` times for one read. Every write in the suite today is followed by an effect run or a read, so no case shows how a read's cost grows with the number of writes since the last read.

```js
const input = framework.signal(0);
const derived = framework.computed(() => input.read() * 2);
derived.read();

for (let i = 1; i <= count; i++) framework.withBatch(() => input.write(i));
derived.read();
// derived should run once.
```

### 7. A rarely changing projection read by many effects

`input` holds a large object and changes on every write, but `projection` reads one field that rarely changes. Many effects read `projection`. When `projection` recomputes to the same value, no effect should run, and the cost of a write should not grow with the number of effects.

Failure mode: an implementation that notifies every effect that reads `projection` on every write, and only afterwards finds that `projection` did not change, does work proportional to the number of effects on every write, even though no effect reruns.

```js
const input = framework.signal({ field: 0, other: 0 });
const projection = framework.computed(() => input.read().field);
for (let i = 0; i < count; i++) framework.effect(() => projection.read());

for (let i = 1; i <= writes; i++) {
  framework.withBatch(() => input.write({ field: 0, other: i }));
}
// projection should rerun once per write, no effect should rerun, and the cost of a write should not grow with count.
```

### 8. A rarely changing projection read by many effects that also rerun for other reasons

This is case 7, except that between writes to `input`, one effect reruns because of its own signal and reads `projection` again. `projection` does not change, so a write to `input` should cost the same as in case 7, however many effects have reread `projection` in between.

Failure mode: an implementation that remembers it has already notified the effects of `projection`, and forgets that once any effect rereads `projection`, notifies every effect again on the next write. The cost of a write then grows with the number of effects, as soon as any one of them reruns between writes.

```js
const input = framework.signal({ field: 0, other: 0 });
const projection = framework.computed(() => input.read().field);
const own = [];
for (let i = 0; i < count; i++) {
  own.push(framework.signal(0));
  framework.effect(() => {
    own[i].read();
    projection.read();
  });
}

for (let i = 1; i <= writes; i++) {
  framework.withBatch(() => own[i % count].write(i));
  framework.withBatch(() => input.write({ field: 0, other: i }));
}
// The cost of each write to input should not grow with count.
```

## Harness

- Report retained heap per node and after dropping everything.
- Run each library in its own process.
- Report the median and a high percentile, not only the minimum.
- Pass `--expose-gc` in the Node runner; the `gc()` calls currently do nothing.
- Report computation counts next to times.
- Report the first, unwarmed run.

Happy to open PRs for any of these. Case 1b and case 2 need `effect` to return its disposer.

</details>
