# Building the world's fastest signals library

A screen displays a thousand rows. Every row reads the same field: the current user's name. The server sends a new user record with a different email address. How much work should the thousand rows do? Zero. The harder question is how much work the *engine* has to do to find that out.

I built Pico for Isograph because that distinction matters in a normalized data store. One record can have many readers. An engine can avoid every unnecessary render and still spend most of an update walking the readers that it correctly decides to skip.

Opus 5.5, Astra, and Neon did most of the work on Pico. The agents wrote code, profiled it, tested competing implementations, and looked for counterexamples. I set the contracts and the criteria for keeping a change. One of my most productive requests was also the simplest: read the implementation again, look at what earlier experiments ruled out, and propose something the measurements could disprove.

## Where Pico wins

Pico’s clearest advantage is updating a shared record when most readers still see the same value. Its advantage shrinks when every reader needs the update. Alien is faster on the first read of a 50-level resolver chain, and Preact is about 11× faster when an update is followed by reads of just ten leaves out of 10,000.

I counted each completed workload once per reported statistic. A win or loss means the paired 95% interval excludes equal elapsed time. “Inconclusive” includes any interval that covers equality.

| Benchmark group | Cases | Pico vs. Alien (faster / inconclusive / slower) | Pico vs. Preact (faster / inconclusive / slower) |
|---|---:|---:|---:|
| Application model, cold or median event | 21 | 11 / 9 / 1 | 12 / 9 / 0 |
| Application model, p95 event | 18 | 9 / 8 / 1 | 12 / 6 / 0 |
| Shared-field reads, median event | 16 | 10 / 6 / 0 | 16 / 0 / 0 |
| Shared-field reads, p95 event | 16 | 6 / 10 / 0 | 10 / 6 / 0 |
| Upstream suite, stock API | 20 | 9 / 5 / 6 | 16 / 2 / 2 |
| Upstream suite, direct reads | 20 | 14 / 3 / 3 | 19 / 0 / 1 |
| Isograph graph suite, stock API | 59 | 33 / 4 / 22 | 28 / 4 / 27 |
| Isograph graph suite, direct reads | 59 | 43 / 6 / 10 | 39 / 3 / 17 |

The application cases model an Isograph store. The shared-field cases vary the update pattern and use 1, 10, 100, or 1,000 readers. The graph suites exercise each workload through the stock benchmark interface and with direct reads. Those rows repeat the same workloads under different calling conventions. All three engines overflowed the stack on the first recursive read at depth 1,000, so that case has no completed latency.

These examples put the counts in units of elapsed time. The percentages give each peer’s time relative to Pico. 🟢 means Pico was significantly faster, 🔴 means Pico was significantly slower, and an unmarked difference was inconclusive. The graph-suite rows use the stock interface and time the full workload.

| Measurement | Pico | Alien Signals (Δ) | Preact Signals Core (Δ) |
|---|---:|---:|---:|
| Mount the first screen, cold (ms) | 32.59 | 34.6 (+6.19%) 🟢 | 38.75 (+18.9%) 🟢 |
| Navigate to a screen with 30% unchanged records, p50 (ms) | 15.53 | 17.15 (+10.4%) 🟢 | 19.51 (+25.6%) 🟢 |
| Append 25 rows to a 50-row feed, p50 (µs) | 657.4 | 687.1 (+4.52%) 🟢 | 711.7 (+8.26%) 🟢 |
| Update a shared record when 2% of visible badges change, p50 (µs) | 164.5 | 247.4 (+50.4%) 🟢 | 265.5 (+61.4%) 🟢 |
| Apply or roll back an optimistic edit, p50 (µs) | 12.42 | 12.05 (-3.03%) | 14.63 (+17.8%) |
| Apply one live message, p50 (µs) | 10.42 | 9.919 (-4.84%) | 10.63 (+2%) |
| Update 500 timestamps whose displayed date stays the same, p50 (ms) | 1.587 | 1.803 (+13.6%) 🟢 | 1.924 (+21.2%) 🟢 |
| Sweep records after navigation, p50 (ms) | 43.71 | 51.09 (+16.9%) 🟢 | 58.79 (+34.5%) 🟢 |
| First read of a 50-level resolver chain (µs) | 405.4 | 389.7 (-3.88%) 🔴 | 397 (-2.09%) |
| Switch routes over cached records, p50 (µs) | 391.8 | 3413 (+771%) 🟢 | 507.9 (+29.6%) 🟢 |
| Shared field changes on every write, 1,000 readers, p50 (µs) | 191.7 | 211.5 (+10.3%) 🟢 | 226.8 (+18.3%) 🟢 |
| Rare field changes plus independent rerenders, 1,000 readers, p50 (µs) | 2.333 | 21.89 (+838%) 🟢 | 18.26 (+682%) 🟢 |
| Same workload, p95 (µs) | 14.67 | 65.79 (+348%) 🟢 | 48.64 (+232%) 🟢 |
| Create computations with varying numbers of inputs and readers (ms) | 28.78 | 53.9 (+87.3%) 🟢 | 46.02 (+59.9%) 🟢 |
| Update a 50-computation chain with one observer (ms) | 28 | 27.69 (-1.1%) | 27.81 (-0.699%) |
| Update four inputs in a 1,000-layer CellX graph (ms) | 4.682 | 4.069 (-13.1%) 🔴 | 6.616 (+41.3%) 🟢 |
| Read 10 of 10,000 leaves after a write (µs) | 775.1 | 813.4 (+4.94%) 🟢 | 69.67 (-91%) 🔴 |
| Read each unretained computation once after a write (ms) | 6.623 | 4.543 (-31.4%) 🔴 | 4.086 (-38.3%) 🔴 |

The independent-rerender case alternates replacing a 50-field record with rerendering one reader for a local reason. Only 5% of record writes change the shared field. Alien takes 9.4× Pico’s median event time and Preact takes 7.8×. When every write changes the field and all 1,000 readers must see the new value, the corresponding ratios are 1.10× and 1.18×.

I measured Pico `26644a430`, Alien Signals 3.2.1, and Preact Signals Core 1.14.5 under Node 24.12.0. The comparison includes the estimates, paired intervals, work counts, and scenario descriptions. [Full benchmark results](https://github.com/isographlabs/isograph/pull/1027#issuecomment-7286974637)

## What Isograph needs from a signals engine

Isograph stores server records and runs resolvers that derive values from them. The integration I have in mind gives each stored field a source node and each cached resolver result a derived node. A component keeps the resolver results it displays alive. When a network response changes a field, Pico can update the affected results and notify a component only if its result changed. Two routes that read the same record can reuse the same work. This is the proposed architecture for the JavaScript runtime. The navigation numbers above come from a benchmark that models that architecture. [Isograph runtime proposal](./pico-runtime.md)

Pico asks the caller for something in return. A computation runs synchronously, has no side effects, and passes its own `callingNode` to every tracked read. Callbacks can read current values but cannot write. An open write batch admits writes and excludes derived reads. Callers use immutable values and take responsibility for exceptions. With those contracts, every supported read must see current data, and each callback must run at most once per update when its value actually changes. [API contracts and guarantees](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/README.md#L412)

I tested the ergonomic alternative of keeping the current computation in a global. It saves an argument at each read, at the cost of saving and restoring the global as computations call one another. That version was 4.7% slower when a node reread 1,000 derived values and 1.4% to 8.2% slower in three of 22 app scenarios. The rest were within noise, including a three-node chain. The wrapper that also put reads behind a closure and dispatched between source and derived nodes cost more again. Those are two different experiments. [Global-current-node and wrapper measurements](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/README.md#L410)

## The thousand-reader case

Consider a shared projection whose value is still `"Ada"`. After a write, Pico remembers a boundary in its list of dependents. Readers beyond the boundary have already been marked. Another write that leaves the name unchanged can skip them. When one component reruns for its own reason and rereads the projection, Pico moves its edge ahead of the boundary. On the next write, it needs to revisit only that part of the list. The tricky case is an intervening read that makes a node current again. Skipping that reader incorrectly can deliver a stale value. The regression test checks both the returned values and the number of edges walked after one of 1,000 readers reruns. [Cutoff test](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/test/consistency.test.ts#L683)

Another workload favored a different policy. On a route switch, the old route releases its readers before the new route mounts. Eagerly destroying every cached result in the gap makes the next route recompute unchanged values. Pico’s default scheduler gives recently abandoned nodes two updates of grace. It can reuse their values if the next route reads them. This spends memory to save recomputation. The route-switch result measures that choice as well as the speed of individual graph operations. [Disposal policy](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/docs/disposing-nodes.md)

## How I used the benchmarks

I wanted both elapsed time and an explanation for it. The timed build measures the user operation. An instrumented build records how many computations, notifications, and renders it actually required. If two engines return different results, the timing comparison stops there. If they return the same result with different counts, the counts suggest which work to investigate. If the counts are identical and the timings differ, a profile is more informative than another graph-level theory.

The agents used existing propagation benchmarks, application workloads such as navigation and optimistic rollback, and small controls for individual hypotheses. For the comparative app runs, each engine got the same workload seed in a fresh process. Engine order rotated between blocks. A build, heavy outside CPU use, or machine sleep could invalidate a block, in which case the whole matched group ran again. A candidate that slowed a workload got a fresh confirmation at double the original run count. A repeatable loss kept the change out.

Correctness had a separate gate. The differential checker compared the engine with a reference model over 20,000 seeds. An exhaustive checker explored bounded graph operations in 16 shards. A fast implementation that returned a stale value on a supported graph was a failed experiment regardless of its timings. [Correctness argument](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/docs/correctness.md)

## Three experiments that changed my mind

**Keep hot property accesses monomorphic.** A source and a derived node have different object shapes. They both have dependents, which makes a single “link this edge” helper look natural. Separate helpers let each hot property access encounter one node shape. Pico still shares the edge representation. The useful distinction is at the property access site. It doesn’t follow that every JavaScript abstraction needs to disappear. [Edge implementation](https://github.com/isographlabs/isograph/blob/26644a430/libs/pico-js/src/edges.ts)

**Profile the empty case.** On one intermediate build a one-source, one-reader update took roughly 37 ns. The profile implicated the flush. It contained a `try/finally` and an unconditional `array.length = 0`. Removing the `try/finally` alone gave no improvement. Guarding the length assignment when the array was already empty brought the same benchmark down to roughly 22.5 ns. Without the two independent patches, it would have been easy to credit the wrong line.

**A smaller object can make the library slower.** One implementation saved 56 bytes on the first retain and improved the route-switch benchmark. At 100 retains it made churn about 5.4% slower. Replacing an effect by disposing the old one first got about 10.8% slower. Both losses reproduced in the larger confirmation. I kept the existing representation. A good result on the workload that motivated an optimization is only the start of its review.

## When the benchmark was wrong

At one point an experiment appeared to make route switching 38.6% slower. The profiles of the fast and slow processes showed essentially the same distribution of work. Even identical application functions had slowed together. The agents checked execution order. A seeded shuffle that looked random in the source kept putting the same implementation in the same position. With the order deliberately alternated, the apparent regression disappeared. I discarded the affected app comparisons and reran them with balanced order.

A separate audit found that the adapters were charging engines for different work. One Pico adapter performed disposal inside the timed event. Effect return values also had different meanings across adapters. The agents fixed the adapters, separated idle work from explicit per-event collection, recorded GC consistently, and reran the full published comparison. The old and corrected adapter results remain available as controls. For the proposed upstream cases, I also wanted the underlying work visible beside the time. [Benchmark proposal and implementation](https://github.com/rbalicki2/js-reactivity-benchmark/pull/1)

## Does it make applications faster?

For TanStack Router, the measurement I care about is the elapsed time for a navigation that commits the expected DOM. A faster isolated signal write cannot establish how much of that time a router saves. I’m testing that separately with the router’s own benchmarks.

<!-- Author’s notes for the draft. Replace the last paragraph with measured downstream results and link each fork PR before publication. Verify any “5% faster” claim against the exact workload and uncertainty. The archive’s 163 unique experiment commits appear in pico-js-artifacts/patches/MANIFEST.txt. Worked examples above are documented in RESULTS.md (S15a slow mode, bisect of losses, field-cost isolation), HANDOFF.md (retain slot confirmation), and the shipped docs/performance.md. -->
