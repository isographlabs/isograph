# Would you accept benchmarks for reader lifetimes, batched writes, and projection fan-out?

I’ve been using this suite to compare JavaScript reactivity libraries. Some operations I see during navigation and rendering were hard to isolate with the existing cases. I implemented eight workload families, with 37 configurations, in a fork. Would you be interested in an upstream PR for these workloads, or for a subset? [Implementation and verification](https://github.com/rbalicki2/js-reactivity-benchmark/pull/1).

1. Two effects read `cond ? x.read() : null` and `cond ? null : x.read()`. Flipping `cond` changes which effect reads `x`. If the inputs to `x` are unchanged, the second effect should reuse the cached result.
2. After 100 effects unsubscribe from `x`, a write to `x` should cost the same as if those effects had never subscribed.
3. A write to `x` feeds one active reader and 100 computations that were read once and have no subscribers. The work per write should be independent of the number of unused computations.
4. A list changes its read order from `[a, b, c]` to `[c, b, a]`. Recomputing the list should require zero recomputations of the unchanged items.
5. Changing a value 100 times in one batch should do the same propagation work as changing it once.
6. An unsubscribed computation returns `2 * x`. After 100 writes to `x` in separate batches, one read should require one recomputation.
7. A shared computation selects `user.name` from a user record. Replacing the record with one that changes only the email should require one name check, regardless of how many effects read the name.
8. One of 1,000 effects rereads the shared name computation when its local input changes. A subsequent email-only update should still skip the other 999 readers.

The benchmarks measure elapsed time and separately count how often computations and effects run.

I ran the cases in Node and Chrome with the suite’s 13 default adapters. Each produced 471 timings and 10 explicit capability skips. The proposal works with the frameworks already in the suite.

<details>
<summary>Alien Signals and Preact Signals results for all 37 configurations</summary>

I ran Alien Signals 3.1.2 and Preact Signals 2.8.0 (Signals Core 1.13.0) in Node 24 and Chrome. Times are microseconds per benchmark operation, calculated from the fastest of five timed samples. Each operation performs the entire named workload. For example, one `repeatedBatchWrites 100` operation includes all 100 writes.

The last two columns count calls during a separate correctness run of four operations per configuration, or 40 for the projection cases. These counts matched between Node and Chrome. In the projection rows, “rare” means the selected field changes on 5% of record writes, “always” means 100%, and “stable” means 0%. “+ local” alternates a record write with a local update to one reader.

| Case | Configuration | Node Alien (µs) | Node Preact (µs) | Chrome Alien (µs) | Chrome Preact (µs) | Alien calls | Preact calls |
|---:|---|---:|---:|---:|---:|---|---|
| 1 | `moveBetweenEffects` | 0.0560 | 0.0858 | 0.0625 | 0.1150 | reader=8, derived=2 | reader=8, derived=0 |
| 1 | `replaceEffect dispose first` | 0.0602 | 0.0578 | 0.07812 | 0.06562 | reader=4, derived=4 | reader=4, derived=0 |
| 1 | `replaceEffect create first` | 0.0264 | 0.0478 | 0.05000 | 0.03928 | reader=4, derived=0 | reader=4, derived=0 |
| 1 | `hideAndShow` | 0.10 | 0.12 | 0.1273 | 0.1429 | reader=8, derived=4 | reader=8, derived=0 |
| 2 | `effectChurn write after dispose 100` | 5.00 | 5.00 | 4.750 | 5.909 | reader=400, shared=4 | reader=400, shared=4 |
| 2 | `effectChurn write before dispose 100` | 6.50 | 7.50 | 8.636 | 9.286 | reader=800, shared=8 | reader=800, shared=5 |
| 2 | `effectChurn write after dispose 10000` | 460.0 | 525.0 | 500 | 516.7 | reader=40000, shared=4 | reader=40000, shared=4 |
| 2 | `effectChurn write before dispose 10000` | 710.0 | 785.0 | 650.0 | 650.0 | reader=80000, shared=8 | reader=80000, shared=5 |
| 2 | `writesAfterChurn 0` | 0.00724 | 0.0190 | 0.009375 | 0.02604 | no callbacks | no callbacks |
| 2 | `writesAfterChurn 100` | 0.0234 | 0.0222 | 0.02589 | 0.02054 | reader=0, shared=0 | reader=0, shared=0 |
| 2 | `writesAfterChurn 10000` | 0.0242 | 0.0159 | 0.03000 | 0.01786 | reader=0, shared=0 | reader=0, shared=0 |
| 3 | `unobservedComputed 1` | 0.0437 | 0.065 | 0.05000 | 0.04750 | reader=4, observed=4, unobserved=0 | reader=4, observed=4, unobserved=0 |
| 3 | `unobservedComputed 100` | 0.3590 | 0.07550 | 0.5000 | 0.07810 | reader=4, observed=4, unobserved=0 | reader=4, observed=4, unobserved=0 |
| 3 | `unobservedComputed 10000` | 90.00 | 0.05950 | 79.55 | 0.08825 | reader=4, observed=4, unobserved=0 | reader=4, observed=4, unobserved=0 |
| 4 | `reorder 2` | 0.0649 | 0.0916 | 0.1000 | 0.1364 | reader=4, list=4, item=0 | reader=4, list=4, item=0 |
| 4 | `reorder 100` | 1.565 | 1.575 | 2.031 | 1.750 | reader=4, list=4, item=0 | reader=4, list=4, item=0 |
| 4 | `reorder 10000` | 217.5 | 170.0 | 250 | 150.0 | reader=4, list=4, item=0 | reader=4, list=4, item=0 |
| 5 | `repeatedBatchWrites 100` | 0.8900 | 0.6575 | 0.7812 | 0.9766 | reader=4, derived=4 | reader=4, derived=4 |
| 5 | `repeatedBatchWrites 10000` | 110.0 | 70.00 | 108.3 | 85.71 | reader=4, derived=4 | reader=4, derived=4 |
| 6 | `writesThenRead 100` | 1.102 | 1.542 | 1.786 | 1.667 | derived=4 | derived=4 |
| 6 | `writesThenRead 10000` | 155.0 | 120.0 | 183.3 | 143.8 | derived=4 | derived=4 |
| 7 | `projectedField rare 1` | 0.1775 | 0.2025 | 0.2120 | 0.2120 | reader=2, projection=40 | reader=2, projection=40 |
| 7 | `projectedField rare 10` | 0.3600 | 0.3050 | 0.5273 | 0.4167 | reader=20, projection=40 | reader=20, projection=40 |
| 7 | `projectedField rare 100` | 1.25 | 1.074 | 2.045 | 1.125 | reader=200, projection=40 | reader=200, projection=40 |
| 7 | `projectedField rare 1000` | 11.38 | 9.125 | 16.25 | 10.83 | reader=2000, projection=40 | reader=2000, projection=40 |
| 7 | `projectedField always 1` | 0.1325 | 0.1350 | 0.1918 | 0.1871 | reader=40, projection=40 | reader=40, projection=40 |
| 7 | `projectedField always 10` | 0.4212 | 0.4025 | 0.6250 | 0.4297 | reader=400, projection=40 | reader=400, projection=40 |
| 7 | `projectedField always 100` | 2.375 | 2.25 | 3.068 | 2.679 | reader=4000, projection=40 | reader=4000, projection=40 |
| 7 | `projectedField always 1000` | 25.12 | 22.75 | 31.25 | 20.00 | reader=40000, projection=40 | reader=40000, projection=40 |
| 8 | `projectedField rare + local 1` | 0.1231 | 0.1350 | 0.1491 | 0.1674 | reader=21, projection=20 | reader=21, projection=20 |
| 8 | `projectedField rare + local 10` | 0.2288 | 0.1850 | 0.3516 | 0.2864 | reader=30, projection=20 | reader=30, projection=20 |
| 8 | `projectedField rare + local 100` | 0.8650 | 0.7062 | 1.250 | 0.8333 | reader=120, projection=20 | reader=120, projection=20 |
| 8 | `projectedField rare + local 1000` | 8.875 | 6.875 | 10.42 | 7.188 | reader=1020, projection=20 | reader=1020, projection=20 |
| 8 | `projectedField stable + local 1` | 0.1350 | 0.1425 | 0.1797 | 0.1484 | reader=20, projection=20 | reader=20, projection=20 |
| 8 | `projectedField stable + local 10` | 0.2300 | 0.2188 | 0.2678 | 0.2567 | reader=20, projection=20 | reader=20, projection=20 |
| 8 | `projectedField stable + local 100` | 0.9075 | 1.048 | 1.094 | 0.8333 | reader=20, projection=20 | reader=20, projection=20 |
| 8 | `projectedField stable + local 1000` | 7.25 | 7.125 | 9.583 | 6.562 | reader=20, projection=20 | reader=20, projection=20 |

</details>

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
