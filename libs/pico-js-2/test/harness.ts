import { at } from './at';
import {
  createReference,
  CycleError,
  sameContent,
  type AnyRetain,
  type Api,
} from './reference';
import {
  isTrack,
  nodeOf,
  World,
  type Graph,
  type PointerTarget,
  type Track,
} from './world';

export type NodeName = { readonly record: number; readonly selection: number };

export type Write =
  | {
      readonly kind: 'WriteScalar';
      readonly record: number;
      readonly scalar: number;
      readonly value: number;
    }
  | {
      readonly kind: 'WriteLink';
      readonly record: number;
      readonly link: number;
      readonly target: number | null;
    }
  | {
      readonly kind: 'WritePointer';
      readonly record: number;
      readonly target: PointerTarget;
    };

/** Releases the live retain at `retain` modulo their count. */
export type Release = { readonly kind: 'Release'; readonly retain: number };

export type Batch = {
  readonly kind: 'Batch';
  readonly items: ReadonlyArray<Write | Release | Batch>;
};

export type Operation =
  | Write
  | Release
  | Batch
  | { readonly kind: 'Read'; readonly node: NodeName }
  | {
      readonly kind: 'Retain';
      readonly node: NodeName;
      /** The nodes that `onChange` reads. `undefined` is no `onChange`. */
      readonly onChangeReads: ReadonlyArray<NodeName> | undefined;
    }
  | { readonly kind: 'DisposeNext' }
  | { readonly kind: 'DisposeAll' };

export type Case = {
  readonly graph: Graph;
  /** `EachOperation` empties the cleanup queue whenever Pico asks for it. */
  readonly cleanup: 'EachOperation' | 'OnRequest';
  readonly operations: ReadonlyArray<Operation>;
};

export type Leftover = {
  readonly sources: ReadonlyArray<object>;
  readonly derived: ReadonlyArray<WeakRef<object>>;
};

export type Outcome =
  | {
      readonly kind: 'Passed';
      readonly computations: number;
      readonly callbacks: number;
      readonly leftover: Leftover;
    }
  /** The sources made a cycle, and the engine threw. */
  | { readonly kind: 'CycleReported' }
  | {
      readonly kind: 'Failed';
      readonly operation: number;
      readonly message: string;
    };

type LiveRetain = {
  readonly track: Track;
  readonly retain: AnyRetain;
  readonly observes: boolean;
  lastValue: unknown;
  calls: number;
};

/** What the test knows about the cached value of a computation. */
type Cache = {
  kind: 'Empty' | 'Cached' | 'MayBeFreed';
  /** The changes of each read when the computation ran last. */
  seen: ReadonlyArray<number>;
};

const MAXIMUM_RUNS = 5_000;

/** The reference has no value, because the node depends on itself. */
const CYCLE = Symbol('cycle');

class Ended extends Error {
  readonly outcome: Outcome;

  constructor(outcome: Outcome) {
    super(outcome.kind);
    this.outcome = outcome;
  }
}

export function runCase(api: Api, testCase: Case): Outcome {
  return new Run(api, testCase).run();
}

/** Whether a node depends on itself after `writes`. */
export function hasCycle(graph: Graph, writes: ReadonlyArray<Write>): boolean {
  const world = new World(createReference(), graph);
  for (let record = 0; record < graph.recordCount; record += 1) {
    for (const selection of graph.selections.keys()) {
      world.node(record, selection);
    }
  }
  for (const operation of writes) {
    write(world, operation);
  }
  try {
    for (const track of world.tracks) {
      world.read(track);
    }
    return false;
  } catch (error) {
    if (error instanceof CycleError) {
      return true;
    }
    throw error;
  }
}

class Run {
  readonly #api: Api;
  readonly #case: Case;
  readonly #reference: World;
  readonly #world: World;
  readonly #caches = new Map<Track, Cache>();
  /** The latest known value of each join. */
  readonly #joinValues = new Map<Track, unknown>();
  /**
   * The target of each join when the join was last brought up to date. The API
   * does not say whether a write or the next read moves a join that has no
   * `onChange` above it.
   */
  readonly #targets = new Map<Track, Track>();
  readonly #live: Array<LiveRetain> = [];
  #failure: string | undefined;
  #operationIndex = 0;
  #phase: 'Outside' | 'BatchBody' | 'Operation' | 'Callback' = 'Outside';
  #operationKind: Operation['kind'] = 'Read';
  /** The nodes that a retain needed when the operation started. */
  #neededAtStart: ReadonlySet<Track> = new Set();
  /** The computations that ran in the operation, outside of callbacks. */
  #ran: Array<Track> = [];
  #computations = 0;
  #callbacks = 0;

  constructor(api: Api, testCase: Case) {
    this.#api = api;
    this.#case = testCase;
    this.#reference = new World(createReference(), testCase.graph);
    api.scheduler.schedule =
      testCase.cleanup === 'EachOperation'
        ? () => {
            api.disposeAll();
          }
        : doNothing;
    this.#world = new World(api, testCase.graph, {
      created: (track) => {
        if (track.kind === 'Computation') {
          this.#caches.set(track, { kind: 'Empty', seen: [] });
        }
      },
      runs: (track, values, previous) => {
        this.#runs(track, values, previous);
      },
      returned: (track, value) => {
        this.#returned(track, value);
      },
    });
  }

  run(): Outcome {
    try {
      for (const [index, operation] of this.#case.operations.entries()) {
        this.#operationIndex = index;
        this.#apply(operation);
      }
      this.#operationIndex = this.#case.operations.length;
      return this.#finish();
    } catch (error) {
      if (error instanceof Ended) {
        return error.outcome;
      }
      throw error;
    }
  }

  #fail(message: string): void {
    this.#failure ??= message;
  }

  #end(message: string): never {
    throw new Ended({
      kind: 'Failed',
      operation: this.#operationIndex,
      message,
    });
  }

  #expected(track: Track): unknown {
    try {
      return this.#reference.read(this.#reference.counterpart(track));
    } catch (error) {
      if (error instanceof CycleError) {
        return CYCLE;
      }
      throw error;
    }
  }

  /** The value that a reader of `track` receives. */
  #current(track: Track, visited: Set<Track> = new Set()): unknown {
    if (track.kind !== 'Join') {
      return track.value;
    }
    const target = this.#target(track, visited);
    return target === undefined || visited.has(target)
      ? undefined
      : this.#current(target, visited.add(target));
  }

  /** The node that the link of `join` holds, if the link was computed. */
  #target(join: Track, visited: Set<Track> = new Set()): Track | undefined {
    const target = this.#current(at(join.reads, 0), visited);
    return isTrack(target) ? target : undefined;
  }

  #noteJoins(tracks: ReadonlyArray<Track>): void {
    for (const track of tracks) {
      if (track.kind === 'Join') {
        const value = this.#current(track);
        if (
          !this.#joinValues.has(track) ||
          this.#joinValues.get(track) !== value
        ) {
          this.#joinValues.set(track, value);
          track.changes += 1;
        }
      }
    }
  }

  /** The nodes that `track` surely depends on now. */
  #dependencies(track: Track): ReadonlyArray<Track> {
    if (track.kind !== 'Join') {
      return track.reads;
    }
    const target = this.#targets.get(track);
    return target !== undefined && target === this.#target(track)
      ? [...track.reads, target]
      : track.reads;
  }

  /** `#dependencies`, and the old and new targets of a join that may move. */
  #possibleDependencies(track: Track): ReadonlyArray<Track> {
    if (track.kind !== 'Join') {
      return track.reads;
    }
    return [
      ...track.reads,
      this.#target(track),
      this.#targets.get(track),
    ].filter(isTrack);
  }

  #reachable(
    roots: Iterable<Track>,
    dependencies: (track: Track) => ReadonlyArray<Track>,
  ): Set<Track> {
    const found = new Set<Track>();
    const open = [...roots];
    for (let track = open.pop(); track !== undefined; track = open.pop()) {
      if (!found.has(track)) {
        found.add(track);
        open.push(...dependencies(track));
      }
    }
    return found;
  }

  #needed(): Set<Track> {
    return this.#reachable(
      this.#live.map((retain) => retain.track),
      (track) => this.#dependencies(track),
    );
  }

  /** The nodes that the operation has to bring up to date. */
  #broughtUpToDate(operation: Operation): Set<Track> {
    const roots = this.#live
      .filter((retain) => retain.observes)
      .map((retain) => retain.track);
    if (operation.kind === 'Read' || operation.kind === 'Retain') {
      roots.push(this.#track(operation.node));
    }
    return this.#reachable(roots, (track) =>
      track.kind === 'Join'
        ? [...track.reads, this.#target(track)].filter(isTrack)
        : track.reads,
    );
  }

  /** Records the targets of the joins that the operation brought up to date. */
  #noteTargets(operation: Operation): void {
    for (const track of this.#broughtUpToDate(operation)) {
      const target = track.kind === 'Join' ? this.#target(track) : undefined;
      if (target !== undefined) {
        this.#targets.set(track, target);
      }
    }
  }

  #runs(track: Track, values: ReadonlyArray<unknown>, previous: unknown): void {
    this.#computations += 1;
    if (this.#computations > MAXIMUM_RUNS) {
      throw new Error('the engine does not stop to compute');
    }
    if (this.#phase === 'BatchBody') {
      this.#fail(`${track.key} ran before the batch ended`);
    }
    if (this.#phase === 'Operation') {
      this.#ran.push(track);
    }
    const cache = this.#cache(track);
    track.reads.forEach((read, index) => {
      const expected = this.#expected(read);
      if (!sameContent(values[index], expected)) {
        this.#fail(
          `${track.key} received ${show(values[index])} for ${read.key}, ` +
            `and the value is ${show(expected)}`,
        );
      } else if (values[index] !== this.#current(read)) {
        this.#fail(`${track.key} received an old object for ${read.key}`);
      }
    });
    this.#noteJoins(track.reads);
    if (previous === undefined) {
      if (cache.kind === 'Cached' && !this.#mayBeFreedNow(track)) {
        this.#fail(`${track.key} lost its value although it was needed`);
      }
    } else if (cache.kind === 'Empty') {
      this.#fail(`${track.key} kept a value that cleanup had to free`);
    } else if (previous !== nodeOf(track.value)) {
      this.#fail(`${track.key} received a wrong previous value`);
    } else if (
      track.reads.every((read, index) => read.changes === cache.seen[index])
    ) {
      this.#fail(`${track.key} ran although none of its reads changed`);
    }
    cache.kind = 'Cached';
    cache.seen = track.reads.map((read) => read.changes);
  }

  #returned(track: Track, value: unknown): void {
    if (track.value !== value) {
      track.value = value;
      track.changes += 1;
    }
  }

  #cache(track: Track): Cache {
    const cache = this.#caches.get(track);
    if (cache === undefined) {
      throw new Error(`${track.key} is not a computation`);
    }
    return cache;
  }

  /** Whether the running operation may have freed `track` already. */
  #mayBeFreedNow(track: Track): boolean {
    return (
      this.#operationKind !== 'Read' &&
      this.#operationKind !== 'Retain' &&
      (!this.#neededAtStart.has(track) || !this.#needed().has(track))
    );
  }

  #isCyclic(): boolean {
    return this.#world.tracks.some(
      (track) => track.kind !== 'Source' && this.#expected(track) === CYCLE,
    );
  }

  #apply(operation: Operation): void {
    this.#operationKind = operation.kind;
    this.#neededAtStart = this.#needed();
    this.#ran = [];
    this.#prepare(operation);
    if (operation.kind !== 'Batch') {
      this.#writeReference(operation);
    }
    this.#guard(() => {
      this.#phase = 'Operation';
      this.#perform(operation);
    });
    this.#phase = 'Outside';
    if (this.#failure !== undefined) {
      this.#end(this.#failure);
    }
    if (this.#isCyclic()) {
      this.#checkCycleIsReported();
    }
    this.#noteJoins(this.#world.tracks);
    this.#noteTargets(operation);
    this.#checkRunsAreNeeded(operation);
    this.#checkRetains(operation);
    this.#forget(operation);
    if (this.#failure !== undefined) {
      this.#end(this.#failure);
    }
  }

  /** Runs `body`. An exception ends the case. */
  #guard(body: () => void): void {
    try {
      body();
    } catch (error) {
      if (error instanceof Ended) {
        throw error;
      }
      if (this.#failure === undefined && this.#isCyclic()) {
        throw new Ended({ kind: 'CycleReported' });
      }
      this.#end(this.#failure ?? `the engine threw ${String(error)}`);
    }
  }

  /** Creates the nodes that the operation names, before a batch starts. */
  #prepare(operation: Operation): void {
    switch (operation.kind) {
      case 'WritePointer':
        this.#world.target(operation.target);
        return;
      case 'Batch':
        operation.items.forEach((item) => {
          this.#prepare(item);
        });
        return;
      case 'Read':
        this.#track(operation.node);
        return;
      case 'Retain':
        this.#track(operation.node);
        operation.onChangeReads?.forEach((name) => this.#track(name));
        return;
      case 'WriteScalar':
      case 'WriteLink':
      case 'Release':
      case 'DisposeNext':
      case 'DisposeAll':
        return;
    }
  }

  #track(name: NodeName): Track {
    return this.#world.node(name.record, name.selection);
  }

  #writeReference(operation: Operation): void {
    if (
      operation.kind === 'WriteScalar' ||
      operation.kind === 'WriteLink' ||
      operation.kind === 'WritePointer'
    ) {
      write(this.#reference, operation);
    }
  }

  #perform(operation: Operation): void {
    switch (operation.kind) {
      case 'WriteScalar':
      case 'WriteLink':
      case 'WritePointer':
        write(this.#world, operation);
        return;
      case 'Release':
        this.#release(operation.retain);
        return;
      case 'Batch':
        this.#performBatch(operation, 'Outer');
        return;
      case 'Read':
        this.#read(this.#track(operation.node));
        return;
      case 'Retain':
        this.#retain(this.#track(operation.node), operation.onChangeReads);
        return;
      case 'DisposeNext':
        this.#api.disposeNext();
        return;
      case 'DisposeAll':
        this.#api.disposeAll();
        return;
    }
  }

  #performBatch(batch: Batch, position: 'Outer' | 'Nested'): void {
    this.#phase = 'BatchBody';
    this.#api.startWriteBatch();
    for (const item of batch.items) {
      if (item.kind === 'Batch') {
        this.#performBatch(item, 'Nested');
      } else {
        this.#writeReference(item);
        this.#perform(item);
      }
    }
    if (position === 'Outer') {
      this.#phase = 'Operation';
    }
    this.#api.endWriteBatch();
  }

  #release(index: number): void {
    if (this.#live.length > 0) {
      const [released] = this.#live.splice(index % this.#live.length, 1);
      if (released !== undefined) {
        this.#api.releaseRetain(released.retain);
      }
    }
  }

  #read(track: Track): void {
    const wasEmpty = this.#isEmpty(track);
    const value = this.#api.readDerivedNode(track.node);
    const expected = this.#expected(track);
    if (!sameContent(value, expected)) {
      this.#fail(
        `a read of ${track.key} returned ${show(value)}, ` +
          `and the value is ${show(expected)}`,
      );
    } else if (value !== this.#current(track)) {
      this.#fail(`a read of ${track.key} returned an old object`);
    }
    if (wasEmpty && this.#isEmpty(track)) {
      this.#fail(`${track.key} kept a value that cleanup had to free`);
    }
  }

  /** Whether a read of `track` has to run a computation. */
  #isEmpty(track: Track): boolean {
    const computation = track.kind === 'Join' ? at(track.reads, 0) : track;
    return this.#caches.get(computation)?.kind === 'Empty';
  }

  #retain(
    track: Track,
    onChangeReads: ReadonlyArray<NodeName> | undefined,
  ): void {
    let live: LiveRetain | undefined;
    const retain = this.#api.retainDerivedNode(
      track.node,
      onChangeReads === undefined
        ? undefined
        : (value) => {
            if (live === undefined) {
              this.#fail(`onChange of ${track.key} ran during the retain`);
            } else {
              this.#called(live, value, onChangeReads);
            }
          },
    );
    const lastValue = this.#current(track);
    const expected = this.#expected(track);
    if (!sameContent(lastValue, expected)) {
      this.#fail(`a retain did not bring ${track.key} up to date`);
    }
    live = {
      track,
      retain,
      observes: onChangeReads !== undefined,
      lastValue,
      calls: 0,
    };
    this.#live.push(live);
  }

  #called(
    mutableRetain: LiveRetain,
    value: unknown,
    reads: ReadonlyArray<NodeName>,
  ): void {
    const { track } = mutableRetain;
    this.#callbacks += 1;
    mutableRetain.calls += 1;
    if (this.#phase === 'BatchBody') {
      this.#fail(`onChange of ${track.key} ran before the batch ended`);
    }
    if (!this.#live.includes(mutableRetain)) {
      this.#fail(`onChange of ${track.key} ran after its release`);
    }
    const phase = this.#phase;
    this.#phase = 'Callback';
    if (!sameContent(value, this.#expected(track))) {
      this.#fail(`onChange of ${track.key} received ${show(value)}`);
    }
    for (const name of reads) {
      this.#read(this.#track(name));
    }
    this.#phase = phase;
  }

  #checkCycleIsReported(): void {
    for (const { track } of this.#live) {
      if (this.#expected(track) === CYCLE) {
        this.#guard(() => {
          const value = this.#api.readDerivedNode(track.node);
          this.#end(
            `${track.key} depends on itself, and a read returned ${show(value)}`,
          );
        });
      }
    }
    // Only nodes that no retain needs depend on themselves.
    throw new Ended({ kind: 'CycleReported' });
  }

  /**
   * Every computation that ran belongs to a node that the operation needs in
   * the state after it. A target that a join left in the operation does not.
   */
  #checkRunsAreNeeded(operation: Operation): void {
    const needed = this.#broughtUpToDate(operation);
    for (const track of this.#ran) {
      if (!needed.has(track)) {
        this.#fail(`${track.key} ran although nothing needs it`);
      }
    }
  }

  #checkRetains(operation: Operation): void {
    for (const live of this.#live) {
      const { track } = live;
      if (!live.observes) {
        continue;
      }
      const value = this.#current(track);
      const expected = this.#expected(track);
      if (!sameContent(value, expected)) {
        this.#fail(
          `${track.key} has an onChange and kept ${show(value)}, ` +
            `and the value is ${show(expected)}`,
        );
      }
      const wanted = value === live.lastValue ? 0 : 1;
      if (live.calls !== wanted) {
        this.#fail(
          `onChange of ${track.key} ran ${live.calls} times in ` +
            `${operation.kind} instead of ${wanted}`,
        );
      }
      live.lastValue = value;
      live.calls = 0;
    }
  }

  /** Records which cached values the operation freed or may have freed. */
  #forget(operation: Operation): void {
    const freesAll =
      operation.kind === 'DisposeAll' || this.#case.cleanup === 'EachOperation';
    const mayFree =
      freesAll || (operation.kind !== 'Read' && operation.kind !== 'Retain');
    if (!mayFree) {
      return;
    }
    const needed = this.#needed();
    const possiblyNeeded = this.#reachable(
      this.#live.map((retain) => retain.track),
      (track) => this.#possibleDependencies(track),
    );
    for (const [track, cache] of this.#caches) {
      if (needed.has(track) || cache.kind === 'Empty') {
        continue;
      }
      if (freesAll && !possiblyNeeded.has(track)) {
        cache.kind = 'Empty';
      } else {
        cache.kind = 'MayBeFreed';
      }
    }
  }

  /** Reads everything, releases everything, and checks that nothing is left. */
  #finish(): Outcome {
    const names = this.#world.tracks
      .filter((track) => track.kind !== 'Source')
      .map((track) => /^node (\d+)\.(\d+)$/.exec(track.key))
      .filter((match) => match != null)
      .map((match) => ({
        record: Number(match[1]),
        selection: Number(match[2]),
      }));
    for (const node of names) {
      this.#apply({ kind: 'Read', node });
    }
    while (this.#live.length > 0) {
      this.#apply({ kind: 'Release', retain: 0 });
    }
    while (this.#api.disposeNext()) {
      // The return value says whether the queue still holds a node.
    }
    const ran = this.#computations;
    const sources = this.#world.tracks.filter(
      (track) => track.kind === 'Source',
    );
    this.#guard(() => {
      for (const source of sources) {
        // A source that holds a node would keep that node reachable.
        this.#api.writeSource(source.node, undefined);
      }
    });
    if (this.#computations !== ran) {
      this.#end('a write ran a computation after every retain was released');
    }
    const derived = new Set<unknown>(
      this.#world.tracks
        .filter((track) => track.kind !== 'Source')
        .map((track) => track.node),
    );
    for (const source of sources) {
      if (reaches(source.node, derived)) {
        this.#end(`${source.key} still refers to a derived node`);
      }
    }
    this.#api.scheduler.schedule = doNothing;
    return {
      kind: 'Passed',
      computations: ran,
      callbacks: this.#callbacks,
      leftover: {
        sources: sources.map((source) => source.node),
        derived: [...derived].map((node) => new WeakRef(node as object)),
      },
    };
  }
}

function doNothing(): void {}

function write(world: World, operation: Write): void {
  switch (operation.kind) {
    case 'WriteScalar':
      world.write(
        world.scalar(operation.record, operation.scalar),
        operation.value,
      );
      return;
    case 'WriteLink':
      world.write(
        world.link(operation.record, operation.link),
        operation.target,
      );
      return;
    case 'WritePointer':
      world.write(
        world.pointer(operation.record),
        world.target(operation.target),
      );
      return;
  }
}

/** Whether the fields of `start` lead to one of `nodes`. */
function reaches(start: object, nodes: ReadonlySet<unknown>): boolean {
  const seen = new Set<object>();
  const open: Array<object> = [start];
  for (let object = open.pop(); object !== undefined; object = open.pop()) {
    if (nodes.has(object)) {
      return true;
    }
    if (!seen.has(object)) {
      seen.add(object);
      open.push(
        ...Object.values(object).filter(
          (value) => typeof value === 'object' && value != null,
        ),
      );
    }
  }
  return false;
}

function show(value: unknown): string {
  return value === CYCLE ? 'a cycle' : (JSON.stringify(value) ?? 'undefined');
}
