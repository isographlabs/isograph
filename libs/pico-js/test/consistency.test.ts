import {
  DIRTY,
  MAYBE_DIRTY,
  CLEAN,
  MARKED_BEYOND,
  NO_FLAGS,
} from '../src/state';
import { afterEach, beforeEach, describe, expect, test } from 'vitest';
import { internal } from './internal';
import {
  createDerivedNode,
  createSourceNode,
  disposeAll,
  endWriteBatch,
  readDerived,
  readDerivedOutsideComputation,
  readSource,
  retainDerivedNode,
  releaseRetain,
  scheduler,
  startWriteBatch,
  writeSource,
  type CallingNode,
  type DerivedNode,
  type SourceNode,
} from '../src/index';
import type { Status } from '../src/graph/nodes';

beforeEach(() => {
  scheduler.schedule = disposeAll;
});

afterEach(disposeAll);

/** The reads a computation makes, through which it records what it saw. */
type Reads = {
  readonly source: (source: SourceNode<number>) => number;
  readonly derived: (node: DerivedNode<number>) => number;
};

/**
 * A graph whose computations are pure functions of what they read. Every
 * derived value a computation reads, and every top-level read, is compared
 * with the value computed from the current sources, and each mismatch is
 * recorded in `stale` with the node that saw it.
 */
function consistencyGraph() {
  const current = new Map<DerivedNode<number>, () => number>();
  const names = new Map<DerivedNode<number>, string>();
  const stale: Array<string> = [];
  const runs = new Map<string, number>();
  const currentValue = (node: DerivedNode<number>): number => {
    const reference = current.get(node);
    if (reference === undefined) {
      throw new Error('the node was not created by this graph');
    }
    return reference();
  };
  const node = (
    name: string,
    compute: (reads: Reads) => number,
  ): DerivedNode<number> => {
    const computation = (callingNode: CallingNode): number => {
      runs.set(name, (runs.get(name) ?? 0) + 1);
      return compute({
        source: (source) => readSource(callingNode, source),
        derived: (dependency) => {
          const value = readDerived(callingNode, dependency);
          const expected = currentValue(dependency);
          if (value !== expected) {
            stale.push(
              `${name} read ${names.get(dependency)} as ${value}, and its current value is ${expected}`,
            );
          }
          return value;
        },
      });
    };
    const created = createDerivedNode(computation);
    names.set(created, name);
    current.set(created, () =>
      compute({
        source: (source) => internal(source).value,
        derived: (dependency) => currentValue(dependency),
      }),
    );
    return created;
  };
  /** A top-level read, checked against the value from the current sources. */
  const read = (readNode: DerivedNode<number>, where: string): number => {
    const value = readDerivedOutsideComputation(readNode);
    const expected = currentValue(readNode);
    if (value !== expected) {
      stale.push(
        `${where}: ${names.get(readNode)} read as ${value}, and its current value is ${expected}`,
      );
    }
    return value;
  };
  return { node, read, stale, runs };
}

function write(source: SourceNode<number>, value: number): void {
  startWriteBatch();
  try {
    writeSource(source, value);
  } finally {
    endWriteBatch();
  }
}

describe('no computation and no top-level read sees a stale value', () => {
  for (const [label, d1Value] of [
    ['changes', (s1: number) => s1 * 10],
    ['keeps its value', (s1: number) => (s1 > 0 ? 1 : 0)],
  ] as const) {
    test(`d3 reads s1, then d2 over d1, which has a callback, then d1, and d1 ${label}`, () => {
      const { node, read, stale } = consistencyGraph();
      const s1 = createSourceNode(1);
      const d1 = node('d1', (reads) => d1Value(reads.source(s1)));
      const d2 = node('d2', (reads) => reads.derived(d1) + 1);
      // d3 reads s1 first, so its edge leads s1's dependents list and the
      // write queues it before d1.
      const d3 = node(
        'd3',
        (reads) =>
          reads.source(s1) * 1000 + reads.derived(d2) * 100 + reads.derived(d1),
      );
      retainDerivedNode(d3, () => {});
      retainDerivedNode(d1, () => {});
      read(d3, 'before the write');
      write(s1, 2);
      read(d3, 'after the write');
      read(d2, 'after the write');
      expect(stale).toEqual([]);
    });
  }

  for (const length of [2, 3, 10]) {
    test(`a chain of ${length} links with callbacks, each reading s1 and then the link below`, () => {
      const { node, read, stale } = consistencyGraph();
      const s1 = createSourceNode(1);
      let top = node('link 0', (reads) => reads.source(s1));
      const links = [top];
      for (let index = 1; index < length; index += 1) {
        const below = top;
        top = node(
          `link ${index}`,
          (reads) => reads.source(s1) + reads.derived(below),
        );
        links.push(top);
      }
      retainDerivedNode(top, () => {});
      links.forEach((link) => retainDerivedNode(link, () => {}));
      read(top, 'before the write');
      write(s1, 2);
      read(top, 'after the write');
      expect(stale).toEqual([]);
    });
  }

  test('a node with a callback that reads s1 and then two nodes with callbacks over s1', () => {
    const { node, read, stale } = consistencyGraph();
    const s1 = createSourceNode(0);
    const left = node('left', (reads) => reads.source(s1) + 1);
    const right = node('right', (reads) => reads.source(s1) + 2);
    const below = node(
      'below',
      (reads) =>
        reads.source(s1) +
        reads.derived(left) * 10 +
        reads.derived(right) * 100,
    );
    retainDerivedNode(below, () => {});
    retainDerivedNode(left, () => {});
    retainDerivedNode(right, () => {});
    write(s1, 1);
    read(below, 'after the write');
    expect(stale).toEqual([]);
  });

  test('a rejected second start preserves pending writes and the first end commits them together', () => {
    const left = createSourceNode<number | undefined>(1);
    const right = createSourceNode(2);
    const sum = createDerivedNode(
      (c) => (readSource(c, left) ?? 0) + readSource(c, right),
    );
    const seen: Array<number> = [];
    const handle = retainDerivedNode(sum, (value) => seen.push(value));
    startWriteBatch();
    writeSource(left, 3);
    expect(() => startWriteBatch()).toThrow('A write batch is already open');
    writeSource(right, 4);
    writeSource(left, undefined);
    expect([internal(left).value, internal(right).value, seen]).toEqual([
      1,
      2,
      [],
    ]);
    endWriteBatch();
    expect([
      left.value,
      right.value,
      readDerivedOutsideComputation(sum),
      seen,
    ]).toEqual([undefined, 4, 4, [4]]);
    endWriteBatch();
    writeSource(right, 5);
    expect(seen).toEqual([4, 5]);
    releaseRetain(handle);
  });

  test('an onChange that reads a lazy node over another node with a callback of the same flush', () => {
    const { node, read, stale } = consistencyGraph();
    const s1 = createSourceNode(1);
    const first = node('first', (reads) => reads.source(s1) * 2);
    const second = node('second', (reads) => reads.source(s1) * 3);
    const overSecond = node('overSecond', (reads) => reads.derived(second));
    retainDerivedNode(overSecond);
    retainDerivedNode(second, () => {});
    read(overSecond, 'before the write');
    retainDerivedNode(first, () => {
      read(overSecond, 'in the onChange of first');
      read(second, 'in the onChange of first');
    });
    write(s1, 2);
    expect(stale).toEqual([]);
  });

  for (const target of [
    'the node on the flush queue',
    'a lazy node over the node on the flush queue',
  ] as const) {
    test(`a refresh whose branch switch newly reads ${target}`, () => {
      const { node, read, stale } = consistencyGraph();
      const s0 = createSourceNode(0);
      const s1 = createSourceNode(5);
      const queued = node('queued', (reads) => reads.source(s0) * 10);
      const over = node('over', (reads) => reads.derived(queued) + 1);
      // switcher reads s0 first, so the write puts it on the flush queue before
      // queued.
      const switcher = node('switcher', (reads) =>
        reads.source(s0) % 2 === 0
          ? reads.source(s1)
          : target === 'the node on the flush queue'
            ? reads.derived(queued)
            : reads.derived(over),
      );
      retainDerivedNode(switcher, () => {});
      retainDerivedNode(queued, () => {});
      read(over, 'before the write');
      write(s0, 1);
      read(switcher, 'after the write');
      expect(stale).toEqual([]);
    });
  }

  test('a node with a callback whose branch switch newly reads a node with a callback that is higher and on the flush queue', () => {
    const { node, read, stale } = consistencyGraph();
    const s0 = createSourceNode(0);
    const s1 = createSourceNode(3);
    const base = node('base', (reads) => reads.source(s0) + 1);
    const middle = node('middle', (reads) => reads.derived(base) * 2);
    const deep = node('deep', (reads) => reads.derived(middle) + 7);
    const below = node('below', (reads) => reads.derived(deep) * 3);
    // The switching node reads s0 first and only sources until the switch.
    const switching = node('switching', (reads) =>
      reads.source(s0) === 0 ? reads.source(s1) : reads.derived(below),
    );
    retainDerivedNode(switching, () => {});
    retainDerivedNode(deep, () => {});
    read(below, 'before the write');
    write(s0, 1);
    read(switching, 'after the write');
    read(below, 'after the write');
    expect(stale).toEqual([]);
  });

  test('a branch switch that links a reader to a node above it, so the next write through the reused edges reads nothing stale', () => {
    const { node, read, stale } = consistencyGraph();
    const s0 = createSourceNode(0);
    const s1 = createSourceNode(1);
    const queued = node('queued', (reads) => reads.source(s1) * 10);
    const over = node('over', (reads) => reads.derived(queued) + 1);
    // switcher reads only sources until the switch.
    const switcher = node('switcher', (reads) =>
      reads.source(s0) % 2 === 0 ? 0 : reads.derived(over),
    );
    const lazyOverSwitcher = node(
      'lazyOverSwitcher',
      (reads) => reads.derived(switcher) + 2,
    );
    // top reads s1 first, so the second write queues it directly.
    const top = node(
      'top',
      (reads) => reads.source(s1) + reads.derived(lazyOverSwitcher) * 100,
    );
    retainDerivedNode(queued, () => {});
    retainDerivedNode(switcher, () => {});
    retainDerivedNode(top, () => {});
    read(top, 'before the writes');
    // The switch links switcher to over, which is above it.
    write(s0, 1);
    read(top, 'after the switch');
    // The write puts queued and top on the flush queue, and queued's refresh
    // puts switcher there through the reused edges.
    write(s1, 2);
    read(top, 'after the second write');
    expect(stale).toEqual([]);
  });

  // `projection` keeps its value on each cutoff write. `beforeProjection`
  // reads `t` first, so a batch that writes `t` and then `s` queues it before
  // `projection`, and its refresh reads the lazy `reader` before the refresh
  // of `projection`.
  function projectionGraph() {
    const graph = consistencyGraph();
    const { node } = graph;
    const s = createSourceNode(0);
    const t = createSourceNode(0);
    const projection = node('projection', (reads) =>
      Math.floor(reads.source(s) / 100),
    );
    const changes: Array<string> = [];
    retainDerivedNode(projection, (value) =>
      changes.push(`projection ${value}`),
    );
    const subscribers = [1, 2, 3].map((index) => {
      const subscriber = node(
        `subscriber ${index}`,
        (reads) => reads.derived(projection) * 10 + index,
      );
      retainDerivedNode(subscriber, (value) =>
        changes.push(`subscriber ${index} ${value}`),
      );
      return subscriber;
    });
    const cutoffWrites = (from: number) => {
      for (let value = from; value < from + 20; value += 1) {
        write(s, value);
      }
    };
    const changeAfterT = (beforeProjection: DerivedNode<number>) => {
      startWriteBatch();
      writeSource(t, 1);
      writeSource(s, 100);
      endWriteBatch();
      graph.read(beforeProjection, 'after the change');
    };
    return {
      ...graph,
      s,
      t,
      projection,
      subscribers,
      changes,
      cutoffWrites,
      changeAfterT,
    };
  }

  test('a projection with a callback whose lazy reader a read makes CLEAN between cutoff writes', () => {
    const {
      node,
      read,
      stale,
      t,
      projection,
      subscribers,
      changes,
      cutoffWrites,
      changeAfterT,
    } = projectionGraph();
    const reader = node('reader', (reads) => reads.derived(projection) + 7);
    const beforeProjection = node(
      'beforeProjection',
      (reads) => reads.source(t) + reads.derived(reader) * 1000,
    );
    // The retain without an onChange keeps the lazy reader linked to
    // projection across the top-level reads.
    retainDerivedNode(reader);
    cutoffWrites(1);
    read(reader, 'after the first cutoff writes');
    retainDerivedNode(beforeProjection, (value) =>
      changes.push(`beforeProjection ${value}`),
    );
    cutoffWrites(21);
    expect(changes).toEqual([]);
    changeAfterT(beforeProjection);
    read(reader, 'after the change');
    subscribers.forEach((subscriber) => read(subscriber, 'after the change'));
    expect(stale).toEqual([]);
    // The refresh of beforeProjection refreshes projection at once, so the
    // change of projection comes first.
    expect(changes).toEqual([
      'projection 1',
      'beforeProjection 8001',
      'subscriber 3 13',
      'subscriber 2 12',
      'subscriber 1 11',
    ]);
  });

  test('a subscriber that links to a projection with a callback after cutoff writes', () => {
    const {
      node,
      read,
      stale,
      t,
      projection,
      subscribers,
      changes,
      cutoffWrites,
      changeAfterT,
    } = projectionGraph();
    const late = node('late', (reads) => reads.derived(projection) + 5);
    // beforeProjection reads only `t` until the change, so it does not link
    // `late` up front.
    const beforeProjection = node('beforeProjection', (reads) =>
      reads.source(t) === 0 ? 0 : 1 + reads.derived(late) * 1000,
    );
    retainDerivedNode(beforeProjection, (value) =>
      changes.push(`beforeProjection ${value}`),
    );
    cutoffWrites(1);
    retainDerivedNode(late, (value) => changes.push(`late ${value}`));
    read(late, 'after the link');
    cutoffWrites(21);
    expect(changes).toEqual([]);
    changeAfterT(beforeProjection);
    read(late, 'after the change');
    subscribers.forEach((subscriber) => read(subscriber, 'after the change'));
    expect(stale).toEqual([]);
    // The refresh of beforeProjection refreshes late, and the refresh of late
    // refreshes projection, at once.
    expect(changes).toEqual([
      'projection 1',
      'late 6',
      'beforeProjection 6001',
      'subscriber 3 13',
      'subscriber 2 12',
      'subscriber 1 11',
    ]);
  });

  test('a reader of two nodes with callbacks at different depths', () => {
    const { node, read, stale } = consistencyGraph();
    const s1 = createSourceNode(1);
    const shallow = node('shallow', (reads) => reads.source(s1) + 1);
    const mid = node('mid', (reads) => reads.source(s1) * 2);
    const lazyOverMid = node('lazyOverMid', (reads) => reads.derived(mid) + 3);
    const deep = node('deep', (reads) => reads.derived(lazyOverMid) * 5);
    const reader = node(
      'reader',
      (reads) =>
        reads.source(s1) +
        reads.derived(deep) * 100 +
        reads.derived(shallow) * 10000,
    );
    retainDerivedNode(reader, () => {});
    retainDerivedNode(shallow, () => {});
    retainDerivedNode(mid, () => {});
    retainDerivedNode(deep, () => {});
    write(s1, 2);
    read(reader, 'after the write');
    write(s1, 3);
    read(reader, 'after the second write');
    expect(stale).toEqual([]);
  });
});

describe('onChange', () => {
  test('onChange does not run when the node ends the flush with its previous value', () => {
    const s1 = createSourceNode(0);
    const d1 = createDerivedNode((callingNode) => readSource(callingNode, s1));
    const d2 = createDerivedNode(
      (callingNode) =>
        (readSource(callingNode, s1) + readDerived(callingNode, d1)) % 2,
    );
    let calls = 0;
    retainDerivedNode(d2, () => {
      calls += 1;
    });
    retainDerivedNode(d1, () => {});
    write(s1, 1);
    expect(readDerivedOutsideComputation(d2)).toBe(0);
    expect(calls).toBe(0);
  });
});

function countCleanWrites(node: DerivedNode<unknown>): () => number {
  const mutable = internal(node);
  let current = mutable.status;
  let writes = 0;
  Object.defineProperty(mutable, 'status', {
    configurable: true,
    enumerable: true,
    get: () => current,
    set: (next: Status) => {
      if (next === CLEAN) {
        writes += 1;
      }
      current = next;
    },
  });
  return () => writes;
}

describe('verify ascent on dynamic topology inversion', () => {
  test('minimal 8-node dynamic topology inversion sets each path node CLEAN once without replaying ascent', () => {
    const { node, read, stale, runs } = consistencyGraph();
    const s = createSourceNode(0);
    const B: DerivedNode<number> = node('B', (reads) =>
      reads.source(s) === 0 ? reads.derived(A) : 1,
    );
    const dep = node('dep', (reads) =>
      reads.source(s) === 0 ? 1 : reads.derived(B),
    );
    const A: DerivedNode<number> = node('A', (reads) => reads.derived(dep));
    const mid = node('mid', (reads) => reads.derived(A));
    const top = node('top', (reads) => reads.derived(mid));
    const dummyTop = node('dummyTop', (reads) => reads.derived(top));
    const root = node('root', (reads) => reads.derived(top));

    retainDerivedNode(root);
    retainDerivedNode(dummyTop);
    retainDerivedNode(B);
    expect(read(root, 'initial')).toBe(1);
    expect(read(B, 'initial')).toBe(1);

    const aCleanWrites = countCleanWrites(A);
    const midCleanWrites = countCleanWrites(mid);
    const topCleanWrites = countCleanWrites(top);

    writeSource(s, 1);
    expect(read(root, 'after inversion')).toBe(1);
    expect(read(dummyTop, 'after inversion')).toBe(1);
    expect(read(B, 'after inversion')).toBe(1);
    expect(stale).toEqual([]);
    expect(runs.get('dep')).toBe(2);
    expect(runs.get('B')).toBe(2);
    expect(runs.get('A')).toBe(1);
    expect(runs.get('mid')).toBe(1);
    expect(runs.get('top')).toBe(1);
    expect(runs.get('dummyTop')).toBe(1);
    expect(runs.get('root')).toBe(1);
    expect(aCleanWrites()).toBe(1);
    expect(midCleanWrites()).toBe(1);
    expect(topCleanWrites()).toBe(1);
  });

  test('a chain of M = 10 nodes losing a second dependent during verify does not replay quadratically', () => {
    const { node, read, stale, runs } = consistencyGraph();
    const s = createSourceNode(0);
    const chain: Array<DerivedNode<number>> = [];
    const B: DerivedNode<number> = node('B', (reads) => {
      if (reads.source(s) !== 0) {
        return 1;
      }
      let sum = 0;
      for (const link of chain) {
        sum += reads.derived(link);
      }
      return sum;
    });
    const dep = node('dep', (reads) =>
      reads.source(s) === 0 ? 1 : reads.derived(B),
    );
    const M = 10;
    for (let index = 0; index < M; index += 1) {
      const below = index === 0 ? dep : chain[index - 1]!;
      chain.push(node(`chain_${index}`, (reads) => reads.derived(below)));
    }
    const top = node('top', (reads) => reads.derived(chain[M - 1]!));
    const dummyTop = node('dummyTop', (reads) => reads.derived(top));
    const root = node('root', (reads) => reads.derived(top));

    retainDerivedNode(root);
    retainDerivedNode(dummyTop);
    retainDerivedNode(B);
    expect(read(root, 'initial')).toBe(1);
    expect(read(B, 'initial')).toBe(M);

    const chainCleanWrites = chain.map((link) => countCleanWrites(link));
    const topCleanWrites = countCleanWrites(top);

    writeSource(s, 1);
    expect(read(root, 'after inversion')).toBe(1);
    expect(stale).toEqual([]);
    for (let index = 0; index < M; index += 1) {
      expect(runs.get(`chain_${index}`)).toBe(1);
    }
    expect(runs.get('top')).toBe(1);
    expect(runs.get('root')).toBe(1);
    const perLink = chainCleanWrites.map((get) => get());
    expect(perLink).toEqual(Array.from({ length: M }, () => 1));
    expect(perLink.reduce((total, count) => total + count, 0)).toBe(M);
    expect(topCleanWrites()).toBe(1);
  });

  test('value-changing inversion with cutoff at mid leaves top and root un-recomputed with single CLEAN writes', () => {
    const { node, read, stale, runs } = consistencyGraph();
    const s = createSourceNode(0);
    const B: DerivedNode<number> = node('B', (reads) =>
      reads.source(s) === 0 ? reads.derived(A) : 2,
    );
    const dep = node('dep', (reads) =>
      reads.source(s) === 0 ? 1 : reads.derived(B),
    );
    const A: DerivedNode<number> = node('A', (reads) => reads.derived(dep));
    const mid = node('mid', (reads) => (reads.derived(A) > 0 ? 10 : 0));
    const top = node('top', (reads) => reads.derived(mid));
    const dummyTop = node('dummyTop', (reads) => reads.derived(top));
    const root = node('root', (reads) => reads.derived(top));

    retainDerivedNode(root);
    retainDerivedNode(dummyTop);
    retainDerivedNode(B);
    expect(read(root, 'initial')).toBe(10);

    const midCleanWrites = countCleanWrites(mid);
    const topCleanWrites = countCleanWrites(top);
    const rootCleanWrites = countCleanWrites(root);

    writeSource(s, 1);
    expect(read(root, 'after cutoff')).toBe(10);
    expect(read(A, 'after cutoff')).toBe(2);
    expect(read(dep, 'after cutoff')).toBe(2);
    expect(read(B, 'after cutoff')).toBe(2);
    expect(stale).toEqual([]);
    expect(runs.get('dep')).toBe(2);
    expect(runs.get('B')).toBe(2);
    expect(runs.get('A')).toBe(2);
    expect(runs.get('mid')).toBe(2);
    expect(runs.get('top')).toBe(1);
    expect(runs.get('root')).toBe(1);
    expect(midCleanWrites()).toBe(1);
    expect(topCleanWrites()).toBe(1);
    expect(rootCleanWrites()).toBe(1);
  });

  test('value-changing inversion propagating through top and root updates every node once', () => {
    const { node, read, stale, runs } = consistencyGraph();
    const s = createSourceNode(0);
    const B: DerivedNode<number> = node('B', (reads) =>
      reads.source(s) === 0 ? reads.derived(A) : 2,
    );
    const dep = node('dep', (reads) =>
      reads.source(s) === 0 ? 1 : reads.derived(B),
    );
    const A: DerivedNode<number> = node('A', (reads) => reads.derived(dep) + 1);
    const mid = node('mid', (reads) => reads.derived(A) + 1);
    const top = node('top', (reads) => reads.derived(mid) + 1);
    const dummyTop = node('dummyTop', (reads) => reads.derived(top));
    const root = node('root', (reads) => reads.derived(top) + 1);

    retainDerivedNode(root);
    retainDerivedNode(dummyTop);
    retainDerivedNode(B);
    expect(read(root, 'initial')).toBe(5);
    expect(read(B, 'initial')).toBe(2);

    const midCleanWrites = countCleanWrites(mid);
    const topCleanWrites = countCleanWrites(top);
    const rootCleanWrites = countCleanWrites(root);

    writeSource(s, 1);
    expect(read(root, 'after propagation')).toBe(6);
    expect(read(top, 'after propagation')).toBe(5);
    expect(read(mid, 'after propagation')).toBe(4);
    expect(read(A, 'after propagation')).toBe(3);
    expect(read(dep, 'after propagation')).toBe(2);
    expect(read(B, 'after propagation')).toBe(2);
    expect(stale).toEqual([]);
    expect(runs.get('dep')).toBe(2);
    expect(runs.get('B')).toBe(2);
    expect(runs.get('A')).toBe(2);
    expect(runs.get('mid')).toBe(2);
    expect(runs.get('top')).toBe(2);
    expect(runs.get('root')).toBe(2);
    expect(midCleanWrites()).toBe(1);
    expect(topCleanWrites()).toBe(1);
    expect(rootCleanWrites()).toBe(1);
  });
});

function prefixLengthBeforeMarkedEdges(node: DerivedNode<unknown>): number {
  const internalNode = internal(node);
  let edge = internalNode.firstDependent;
  const stop = internalNode.firstKnownMarkedDependentEdge;
  let count = 0;
  while (edge !== stop) {
    if (edge === undefined) {
      throw new Error(
        'firstKnownMarkedDependentEdge is not reachable from firstDependent',
      );
    }
    count += 1;
    edge = edge.nextDependentEdge;
  }
  return count;
}

describe('firstKnownMarkedDependentEdge O(k) projection cutoff and soundness', () => {
  test('S16r and S16v shapes walk O(1) edges on cutoff writes after 1 of 1,000 subscribers reruns or verifies', () => {
    const { node, read, stale } = consistencyGraph();
    const s = createSourceNode(0);
    const t = createSourceNode(0);
    const projection = node('projection', (reads) =>
      Math.floor(reads.source(s) / 1000),
    );
    retainDerivedNode(projection, () => {});

    const subscriberCount = 1000;
    let notified = 0;
    const subscribers: Array<DerivedNode<number>> = [];
    for (let index = 0; index < subscriberCount; index += 1) {
      const sub =
        index === 0
          ? node(
              'sub_0',
              (reads) => reads.derived(projection) + reads.source(t),
            )
          : node(`sub_${index}`, (reads) => reads.derived(projection) + index);
      retainDerivedNode(sub, () => {
        notified += 1;
      });
      subscribers.push(sub);
    }

    // Initial cutoff write walks all 1,000 subscribers and sets firstKnownMarkedDependentEdge = firstDependent.
    writeSource(s, 1);
    expect(prefixLengthBeforeMarkedEdges(projection)).toBe(0);
    expect(notified).toBe(0);

    // S16r: 1 subscriber reruns because of another source; only its edge moves before firstKnownMarkedDependentEdge.
    writeSource(t, 1);
    expect(notified).toBe(1);
    expect(prefixLengthBeforeMarkedEdges(projection)).toBe(1);
    expect(internal(projection).firstDependent?.dependent).toBe(subscribers[0]);

    writeSource(s, 2);
    expect(prefixLengthBeforeMarkedEdges(projection)).toBe(0);
    expect(internal(subscribers[0]!).status).toBe(MAYBE_DIRTY);
    expect(
      (internal(subscribers[0]!).traversalFlags & MARKED_BEYOND) !== NO_FLAGS,
    ).toBe(true);

    // S16v: 1 subscriber verifies CLEAN via a top-level read; only its edge moves before firstKnownMarkedDependentEdge.
    expect(read(subscribers[500]!, 'S16v verify')).toBe(500);
    expect(internal(subscribers[500]!).status).toBe(CLEAN);
    expect(prefixLengthBeforeMarkedEdges(projection)).toBe(1);
    expect(internal(projection).firstDependent?.dependent).toBe(
      subscribers[500],
    );

    writeSource(s, 3);
    expect(prefixLengthBeforeMarkedEdges(projection)).toBe(0);
    expect(internal(subscribers[500]!).status).toBe(MAYBE_DIRTY);
    expect(
      (internal(subscribers[500]!).traversalFlags & MARKED_BEYOND) !== NO_FLAGS,
    ).toBe(true);

    // Value-changing write updates all 1,000 subscribers cleanly.
    notified = 0;
    writeSource(s, 1000);
    expect(notified).toBe(subscriberCount);
    expect(read(subscribers[0]!, 'after change')).toBe(2);
    expect(read(subscribers[500]!, 'after change')).toBe(501);
    expect(read(subscribers[999]!, 'after change')).toBe(1000);
    expect(stale).toEqual([]);
  });

  test('head-edge firstKnownMarkedDependentEdge advances when the single subscriber verifies or reruns, and an interleaved DIRTY subscriber does not hide a CLEAN subscriber behind it', () => {
    // Case A: single subscriber (edge === firstDependent === firstKnownMarkedDependentEdge, previousDependentEdge === undefined).
    {
      const { node, read, stale } = consistencyGraph();
      const s = createSourceNode(0);
      const t = createSourceNode(0);
      const projection = node('projection', (reads) =>
        Math.floor(reads.source(s) / 100),
      );
      const single = node(
        'single',
        (reads) => reads.derived(projection) * 10 + reads.source(t),
      );
      const changes: Array<number> = [];
      retainDerivedNode(projection, () => {});
      retainDerivedNode(single, (value) => changes.push(value));

      writeSource(s, 1);
      expect(internal(projection).firstKnownMarkedDependentEdge).toBe(
        internal(projection).firstDependent,
      );
      expect(internal(single).status).toBe(MAYBE_DIRTY);

      // Verify head edge: firstKnownMarkedDependentEdge must advance to undefined.
      expect(read(single, 'verify head')).toBe(0);
      expect(internal(single).status).toBe(CLEAN);
      expect(internal(projection).firstKnownMarkedDependentEdge).toBe(
        undefined,
      );

      writeSource(s, 2);
      expect(internal(single).status).toBe(MAYBE_DIRTY);
      expect(internal(projection).firstKnownMarkedDependentEdge).toBe(
        internal(projection).firstDependent,
      );

      // Rerun head edge via t: firstKnownMarkedDependentEdge must advance to undefined.
      writeSource(t, 1);
      expect(internal(single).status).toBe(CLEAN);
      expect(internal(projection).firstKnownMarkedDependentEdge).toBe(
        undefined,
      );

      writeSource(s, 3);
      expect(internal(single).status).toBe(MAYBE_DIRTY);

      writeSource(s, 100);
      expect(read(single, 'after change')).toBe(11);
      expect(changes).toEqual([1, 11]);
      expect(stale).toEqual([]);
    }

    // Case B: S1 moves before firstKnownMarkedDependentEdge, then S2 moves ahead of S1 and becomes
    // DIRTY before the next cutoff write; the beyond walk must continue past
    // DIRTY S2 to mark CLEAN S1.
    {
      const { node, read, stale } = consistencyGraph();
      const s = createSourceNode(0);
      const t2 = createSourceNode(0);
      const projection = node('projection', (reads) =>
        Math.floor(reads.source(s) / 100),
      );
      const s1 = node('s1', (reads) => reads.derived(projection) * 10 + 1);
      const s2 = node(
        's2',
        (reads) => reads.derived(projection) * 10 + reads.source(t2),
      );
      const s3 = node('s3', (reads) => reads.derived(projection) * 10 + 3);
      const s1Changes: Array<number> = [];
      retainDerivedNode(projection, () => {});
      retainDerivedNode(s1, (value) => s1Changes.push(value));
      retainDerivedNode(s2, () => {});
      retainDerivedNode(s3, () => {});

      // Cutoff write places all 3 at/after firstKnownMarkedDependentEdge.
      writeSource(s, 1);
      expect(prefixLengthBeforeMarkedEdges(projection)).toBe(0);

      // S1 verifies CLEAN -> moves to head (before firstKnownMarkedDependentEdge).
      expect(read(s1, 'verify s1')).toBe(1);
      expect(internal(s1).status).toBe(CLEAN);
      // S2 reruns -> moves to head (ahead of S1, both before firstKnownMarkedDependentEdge).
      writeSource(t2, 2);
      expect(internal(s2).status).toBe(CLEAN);
      expect(prefixLengthBeforeMarkedEdges(projection)).toBe(2);

      // Batch writes t2 (marking S2 DIRTY while S1 is CLEAN behind S2) and s
      // (cutoff write). The beyond walk must pass DIRTY S2 and mark S1!
      startWriteBatch();
      writeSource(t2, 3);
      writeSource(s, 2);
      endWriteBatch();
      // Flushing the batch recomputes S2 (moving S2's edge before firstKnownMarkedDependentEdge)
      // while leaving S1 MAYBE_DIRTY with MARKED_BEYOND behind firstKnownMarkedDependentEdge.
      expect(internal(s2).status).toBe(CLEAN);
      expect(internal(s1).status).toBe(MAYBE_DIRTY);
      expect((internal(s1).traversalFlags & MARKED_BEYOND) !== NO_FLAGS).toBe(
        true,
      );
      expect(prefixLengthBeforeMarkedEdges(projection)).toBe(1);

      // Value-changing write must still notify S1 with no stale read.
      writeSource(s, 100);
      expect(s1Changes).toEqual([11]);
      expect(read(s1, 'after change')).toBe(11);
      expect(stale).toEqual([]);
    }
  });
});
