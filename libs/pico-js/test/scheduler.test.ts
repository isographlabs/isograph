import { UNCOMPUTED, CLEAN } from '../src/state';
// Node has no requestIdleCallback, so the default scheduler drains in setTimeout tasks.
import { afterEach, describe, expect, test, vi } from 'vitest';
import {
  createDerivedNode,
  createSourceNode,
  disposeAll,
  disposeIfUnneeded,
  disposeNext,
  endWriteBatch,
  readDerived,
  readDerivedOutsideComputation,
  readSource,
  releaseRetain,
  retainDerivedNode,
  scheduler,
  startWriteBatch,
  takeUnneeded,
  writeSource,
  type DerivedNode,
  type Retain,
} from '../src/index';
import { statusOf } from './status';
import { at } from './at';

const defaultSchedule = scheduler.schedule;

afterEach(() => {
  scheduler.schedule = defaultSchedule;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  disposeAll();
});

function nextMacrotask(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

/** One update: an outermost batch with no writes. */
function update(): void {
  startWriteBatch();
  endWriteBatch();
}

/** A release of `retain` puts `dependent` on the cleanup queue, and its disposal leaves each node of `dependencies` unneeded. */
function retainFanIn(count: number): {
  readonly retain: Retain<number>;
  readonly dependent: DerivedNode<number>;
  readonly dependencies: ReadonlyArray<DerivedNode<number>>;
} {
  const source = createSourceNode(1);
  const dependencies = Array.from({ length: count }, () =>
    createDerivedNode((callingNode) => readSource(callingNode, source)),
  );
  const dependent = createDerivedNode((callingNode) =>
    dependencies.reduce((sum, node) => sum + readDerived(callingNode, node), 0),
  );
  return { retain: retainDerivedNode(dependent), dependent, dependencies };
}

test('the default scheduler drains in the next task and disposes a released node at the first drain two updates after the release', async () => {
  const s1 = createSourceNode(1);
  const d1 = createDerivedNode((callingNode) => readSource(callingNode, s1));
  const r1 = retainDerivedNode(d1);
  readDerivedOutsideComputation(d1);
  releaseRetain(r1);
  await nextMacrotask();
  expect(statusOf(d1)).toBe(CLEAN);
  update();
  await nextMacrotask();
  expect(statusOf(d1)).toBe(CLEAN);
  update();
  await nextMacrotask();
  expect(statusOf(d1)).toBe(UNCOMPUTED);
  expect(disposeNext()).toBe(false);
});

test('a node retained again before it is two updates old is not disposed by the default scheduler', async () => {
  const d1 = createDerivedNode(() => 1);
  const r1 = retainDerivedNode(d1);
  releaseRetain(r1);
  await nextMacrotask();
  update();
  await nextMacrotask();
  retainDerivedNode(d1);
  update();
  await nextMacrotask();
  update();
  await nextMacrotask();
  expect(statusOf(d1)).toBe(CLEAN);
});

test('the default scheduler disposes, in the drain that disposes a node, the dependencies that this leaves unneeded', async () => {
  const { retain, dependent, dependencies } = retainFanIn(3);
  releaseRetain(retain);
  await nextMacrotask();
  update();
  await nextMacrotask();
  expect([dependent, ...dependencies].map((node) => statusOf(node))).toEqual([
    CLEAN,
    CLEAN,
    CLEAN,
    CLEAN,
  ]);
  update();
  await nextMacrotask();
  expect([dependent, ...dependencies].map((node) => statusOf(node))).toEqual([
    UNCOMPUTED,
    UNCOMPUTED,
    UNCOMPUTED,
    UNCOMPUTED,
  ]);
  expect(disposeNext()).toBe(false);
});

test('where requestIdleCallback exists, the default scheduler drains once per idle callback, requests none itself, and gets the next one from the next outermost operation', () => {
  const callbacks: Array<(deadline: IdleDeadline) => void> = [];
  vi.stubGlobal(
    'requestIdleCallback',
    (callback: (deadline: IdleDeadline) => void) => {
      callbacks.push(callback);
      return callbacks.length;
    },
  );
  const deadline: IdleDeadline = { didTimeout: false, timeRemaining: () => 50 };
  const { retain, dependent, dependencies } = retainFanIn(2);
  releaseRetain(retain);
  expect(callbacks.length).toBe(1);
  at(callbacks, 0)(deadline);
  expect(statusOf(dependent)).toBe(CLEAN);
  expect(callbacks.length).toBe(1);
  update();
  expect(callbacks.length).toBe(2);
  update();
  expect(callbacks.length).toBe(2);
  at(callbacks, 1)(deadline);
  expect([dependent, ...dependencies].map((node) => statusOf(node))).toEqual([
    UNCOMPUTED,
    UNCOMPUTED,
    UNCOMPUTED,
  ]);
  update();
  expect(callbacks.length).toBe(2);
});

/** `count` nodes, each retained once; releasing them queues each one. */
function retainedNodes(count: number): {
  readonly nodes: ReadonlyArray<DerivedNode<number>>;
  readonly retains: ReadonlyArray<Retain<number>>;
} {
  const nodes = Array.from({ length: count }, (_, index) =>
    createDerivedNode(() => index),
  );
  return { nodes, retains: nodes.map((node) => retainDerivedNode(node)) };
}

test('when the idle time runs out, the default scheduler requests one more idle callback per cut-off drain, and each disposes at least one old node', () => {
  const callbacks: Array<(deadline: IdleDeadline) => void> = [];
  vi.stubGlobal(
    'requestIdleCallback',
    (callback: (deadline: IdleDeadline) => void) => {
      callbacks.push(callback);
      return callbacks.length;
    },
  );
  const zero: IdleDeadline = { didTimeout: true, timeRemaining: () => 0 };
  const { nodes, retains } = retainedNodes(3);
  retains.forEach((retain) => releaseRetain(retain));
  expect(callbacks.length).toBe(1);
  at(callbacks, 0)(zero);
  expect(callbacks.length).toBe(1);
  update();
  update();
  expect(callbacks.length).toBe(2);
  at(callbacks, 1)(zero);
  expect(nodes.filter((node) => statusOf(node) === UNCOMPUTED).length).toBe(1);
  expect(callbacks.length).toBe(3);
  at(callbacks, 2)(zero);
  expect(callbacks.length).toBe(4);
  at(callbacks, 3)(zero);
  expect(nodes.every((node) => statusOf(node) === UNCOMPUTED)).toBe(true);
  expect(callbacks.length).toBe(4);
  update();
  expect(callbacks.length).toBe(4);
});

test('in the setTimeout fallback, the default scheduler disposes for 5 ms per task and schedules another task only when it ran out of time', async () => {
  const { nodes, retains } = retainedNodes(4);
  retains.forEach((retain) => releaseRetain(retain));
  await nextMacrotask();
  update();
  update();
  let now = 0;
  vi.spyOn(performance, 'now').mockImplementation(() => {
    now += 3;
    return now;
  });
  const disposed = (): number =>
    nodes.filter((node) => statusOf(node) === UNCOMPUTED).length;
  await nextMacrotask();
  expect(disposed()).toBe(2);
  await nextMacrotask();
  expect(disposed()).toBe(4);
  await nextMacrotask();
  expect(disposed()).toBe(4);
});

type SchedulerMode = 'requestIdleCallback' | 'setTimeout';

function installFakeScheduler(mode: SchedulerMode): {
  readonly pendingCount: () => number;
  readonly fireNext: (budget: number) => {
    readonly loopChecksPassed: number;
    readonly clockCalls: number;
  };
  readonly drainAll: () => void;
} {
  if (mode === 'requestIdleCallback') {
    const pending: Array<(deadline: IdleDeadline) => void> = [];
    vi.stubGlobal(
      'requestIdleCallback',
      (callback: (deadline: IdleDeadline) => void) => {
        pending.push(callback);
        return pending.length;
      },
    );
    const fireNext = (budget: number) => {
      const callback = pending.shift();
      if (callback === undefined) {
        throw new Error('no pending idle callback');
      }
      let remaining = budget;
      let loopChecksPassed = 0;
      let clockCalls = 0;
      callback({
        didTimeout: false,
        timeRemaining: () => {
          clockCalls += 1;
          if (remaining > 0) {
            remaining -= 1;
            loopChecksPassed += 1;
            return 1;
          }
          return 0;
        },
      });
      return { loopChecksPassed, clockCalls };
    };
    return {
      pendingCount: () => pending.length,
      fireNext,
      drainAll: () => {
        disposeAll();
        let guard = 0;
        while (pending.length > 0 && guard < 100) {
          guard += 1;
          fireNext(Infinity);
        }
      },
    };
  }
  const pending: Array<() => void> = [];
  vi.stubGlobal('requestIdleCallback', undefined);
  vi.stubGlobal('setTimeout', (callback: () => void) => {
    pending.push(callback);
    return pending.length;
  });
  let currentBudget = Infinity;
  let clockCalls = 0;
  let loopChecksPassed = 0;
  let inCallback = false;
  vi.spyOn(performance, 'now').mockImplementation(() => {
    clockCalls += 1;
    if (!inCallback) {
      return 0;
    }
    if (clockCalls === 1) {
      return 0;
    }
    if (currentBudget > 0) {
      currentBudget -= 1;
      loopChecksPassed += 1;
      return 1;
    }
    return 10;
  });
  const fireNext = (budget: number) => {
    const callback = pending.shift();
    if (callback === undefined) {
      throw new Error('no pending timeout callback');
    }
    currentBudget = budget;
    clockCalls = 0;
    loopChecksPassed = 0;
    inCallback = true;
    try {
      callback();
    } finally {
      inCallback = false;
    }
    return { loopChecksPassed, clockCalls };
  };
  return {
    pendingCount: () => pending.length,
    fireNext,
    drainAll: () => {
      disposeAll();
      let guard = 0;
      while (pending.length > 0 && guard < 100) {
        guard += 1;
        fireNext(Infinity);
      }
    },
  };
}

function retainChain(length: number): {
  readonly retain: Retain<number>;
  readonly nodes: ReadonlyArray<DerivedNode<number>>;
} {
  const source = createSourceNode(1);
  const nodes: Array<DerivedNode<number>> = [];
  for (let index = 0; index < length; index += 1) {
    const previous = index === 0 ? undefined : at(nodes, index - 1);
    nodes.push(
      createDerivedNode((callingNode) =>
        previous === undefined
          ? readSource(callingNode, source)
          : readDerived(callingNode, previous) + 1,
      ),
    );
  }
  const retain = retainDerivedNode(at(nodes, length - 1));
  return { retain, nodes };
}

function mulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

describe('default scheduler single-flight, empty-queue, and take/disposeIfUnneeded invariants', () => {
  for (const mode of ['requestIdleCallback', 'setTimeout'] as const) {
    test(`Mechanism 2 (${mode}): disposeAll while a default callback is in flight plus releasing another node keeps pending.length === 1`, () => {
      const fake = installFakeScheduler(mode);
      try {
        const nodeA = createDerivedNode(() => 1);
        const nodeB = createDerivedNode(() => 2);
        const retainA = retainDerivedNode(nodeA);
        const retainB = retainDerivedNode(nodeB);

        releaseRetain(retainA);
        expect(fake.pendingCount()).toBe(1);

        disposeAll();
        expect(statusOf(nodeA)).toBe(UNCOMPUTED);
        expect(fake.pendingCount()).toBe(1);

        releaseRetain(retainB);
        expect(fake.pendingCount()).toBe(1);

        // First drain stamps nodeB at age 0.
        fake.fireNext(Infinity);
        expect(statusOf(nodeB)).toBe(CLEAN);
        expect(fake.pendingCount()).toBe(0);

        // Two updates age nodeB to 2; the first arms a single callback.
        update();
        expect(fake.pendingCount()).toBe(1);
        update();
        expect(fake.pendingCount()).toBe(1);

        fake.fireNext(Infinity);
        expect(statusOf(nodeB)).toBe(UNCOMPUTED);
        expect(fake.pendingCount()).toBe(0);
        expect(disposeNext()).toBe(false);
      } finally {
        fake.drainAll();
      }
    });

    test(`Mechanism 2b (${mode}): cut-off continuation with interleaved outermost ops keeps pending.length === 1`, () => {
      const fake = installFakeScheduler(mode);
      const retainedExtras: Array<Retain<number>> = [];
      try {
        const { retain, nodes } = retainChain(6);
        releaseRetain(retain);
        expect(fake.pendingCount()).toBe(1);

        // Stamp the released chain head at age 0.
        fake.fireNext(Infinity);
        expect(fake.pendingCount()).toBe(0);

        // Age by 2 updates so the head is eligible for disposal.
        update();
        update();
        expect(fake.pendingCount()).toBe(1);

        for (let step = 0; step < 5; step += 1) {
          // Zero budget disposes exactly 1 node (head or next cascade link),
          // clears scheduleStatus, and schedules one continuation callback.
          fake.fireNext(0);
          expect(fake.pendingCount()).toBe(1);

          // Outermost ops between cut-off slices must not schedule a second loop.
          const extra = createDerivedNode(() => step);
          retainedExtras.push(retainDerivedNode(extra));
          update();
          expect(fake.pendingCount()).toBe(1);
        }

        // Final slice disposes the last node in the chain and stops.
        fake.fireNext(0);
        expect(fake.pendingCount()).toBe(0);
        expect(nodes.every((node) => statusOf(node) === UNCOMPUTED)).toBe(true);
        expect(disposeNext()).toBe(false);
      } finally {
        retainedExtras.forEach((extraRetain) => releaseRetain(extraRetain));
        fake.drainAll();
      }
    });

    test(`Mechanism 3 (${mode}): empty queue with zero budget does not reschedule`, () => {
      const fake = installFakeScheduler(mode);
      try {
        const node = createDerivedNode(() => 1);
        const retain = retainDerivedNode(node);
        releaseRetain(retain);
        expect(fake.pendingCount()).toBe(1);

        disposeAll();
        expect(statusOf(node)).toBe(UNCOMPUTED);

        const result = fake.fireNext(0);
        expect(fake.pendingCount()).toBe(0);
        if (mode === 'setTimeout') {
          expect(result.clockCalls).toBe(0);
        }
      } finally {
        fake.drainAll();
      }
    });

    test(`seeded random scheduler concurrency (${mode}, 200 seeds x 150 steps)`, () => {
      const fake = installFakeScheduler(mode);
      const budgets = [0, 1, 2, Infinity];
      try {
        for (let seed = 1; seed <= 200; seed += 1) {
          const random = mulberry32(seed);
          const integer = (bound: number): number =>
            Math.floor(random() * bound);

          const s0 = createSourceNode(0);
          const s1 = createSourceNode(0);
          const nodes: Array<DerivedNode<number>> = [];
          for (let index = 0; index < 8; index += 1) {
            const nodeIndex = index;
            nodes.push(
              createDerivedNode((callingNode) => {
                if (nodeIndex === 0) {
                  return readSource(callingNode, s0);
                }
                if (nodeIndex === 1) {
                  return readSource(callingNode, s1);
                }
                if (nodeIndex % 2 === 0) {
                  return (
                    readDerived(callingNode, at(nodes, nodeIndex - 1)) +
                    readSource(callingNode, s0)
                  );
                }
                return readSource(callingNode, s0) % 2 === 0
                  ? readDerived(callingNode, at(nodes, nodeIndex - 1))
                  : readDerived(callingNode, at(nodes, nodeIndex - 2));
              }),
            );
          }

          const held: Array<Retain<number>> = [];
          const taken: Array<DerivedNode<unknown>> = [];
          let queueDefinitelyEmpty = true;

          for (let step = 0; step < 150; step += 1) {
            const roll = random();
            if (roll < 0.18) {
              const target = at(nodes, integer(nodes.length));
              const withCallback = random() < 0.3;
              held.push(
                withCallback
                  ? retainDerivedNode(target, () => {})
                  : retainDerivedNode(target),
              );
              queueDefinitelyEmpty = false;
            } else if (roll < 0.36) {
              if (held.length > 0) {
                const idx = integer(held.length);
                const retain = at(held, idx);
                held.splice(idx, 1);
                releaseRetain(retain);
                queueDefinitelyEmpty = false;
              }
            } else if (roll < 0.48) {
              readDerivedOutsideComputation(at(nodes, integer(nodes.length)));
              queueDefinitelyEmpty = false;
            } else if (roll < 0.62) {
              const source = random() < 0.5 ? s0 : s1;
              if (random() < 0.5) {
                writeSource(source, integer(5));
              } else {
                startWriteBatch();
                const count = 1 + integer(3);
                for (let writeIdx = 0; writeIdx < count; writeIdx += 1) {
                  writeSource(random() < 0.5 ? s0 : s1, integer(5));
                }
                endWriteBatch();
              }
              queueDefinitelyEmpty = false;
            } else if (roll < 0.68) {
              disposeAll();
              queueDefinitelyEmpty = true;
            } else if (roll < 0.74) {
              const hasMore = disposeNext();
              if (!hasMore) {
                queueDefinitelyEmpty = true;
              }
            } else if (roll < 0.8) {
              taken.push(...takeUnneeded());
              queueDefinitelyEmpty = true;
            } else if (roll < 0.86) {
              if (taken.length > 0) {
                const idx = integer(taken.length);
                const node = at(taken, idx);
                taken.splice(idx, 1);
                if (disposeIfUnneeded(node)) {
                  queueDefinitelyEmpty = false;
                }
              }
            } else if (fake.pendingCount() > 0) {
              const budget = at(budgets, integer(budgets.length));
              const wasEmpty = queueDefinitelyEmpty;
              const result = fake.fireNext(budget);
              if (Number.isFinite(budget)) {
                expect(result.loopChecksPassed).toBeLessThanOrEqual(budget);
              }
              if (wasEmpty) {
                expect(fake.pendingCount()).toBe(0);
              }
            }
            expect(fake.pendingCount()).toBeLessThanOrEqual(1);
          }

          while (held.length > 0) {
            releaseRetain(held.pop()!);
            expect(fake.pendingCount()).toBeLessThanOrEqual(1);
          }
          while (taken.length > 0) {
            disposeIfUnneeded(taken.pop()!);
            expect(fake.pendingCount()).toBeLessThanOrEqual(1);
          }
          // Stamp all remaining queued entries, age them by 2 updates, and drain.
          if (fake.pendingCount() > 0) {
            fake.fireNext(Infinity);
          }
          update();
          update();
          let drainTicks = 0;
          while (fake.pendingCount() > 0) {
            drainTicks += 1;
            expect(drainTicks).toBeLessThanOrEqual(10);
            fake.fireNext(Infinity);
            expect(fake.pendingCount()).toBeLessThanOrEqual(1);
          }
          // One extra stamp+age cycle if any node was queued only during the last step.
          update();
          update();
          while (fake.pendingCount() > 0) {
            fake.fireNext(Infinity);
            expect(fake.pendingCount()).toBeLessThanOrEqual(1);
          }
          expect(disposeNext()).toBe(false);
          expect(nodes.every((node) => statusOf(node) === UNCOMPUTED)).toBe(
            true,
          );
        }
      } finally {
        fake.drainAll();
      }
    });
  }

  test('Mechanism 1: README custom disposeNext idle scheduler on a 6-node linear chain calls schedule once', () => {
    let scheduleCalls = 0;
    const pending: Array<(deadline: IdleDeadline) => void> = [];
    function disposeInIdleTime(deadline: IdleDeadline): void {
      while (deadline.timeRemaining() > 0) {
        if (!disposeNext()) {
          return;
        }
      }
      pending.push(disposeInIdleTime);
    }
    scheduler.schedule = () => {
      scheduleCalls += 1;
      pending.push(disposeInIdleTime);
    };

    const retainedExtras: Array<Retain<number>> = [];
    try {
      const { retain, nodes } = retainChain(6);
      releaseRetain(retain);
      expect(scheduleCalls).toBe(1);
      expect(pending.length).toBe(1);

      for (let step = 0; step < 5; step += 1) {
        let budget = 1;
        const callback = pending.shift()!;
        callback({
          didTimeout: false,
          timeRemaining: () => {
            if (budget > 0) {
              budget -= 1;
              return 1;
            }
            return 0;
          },
        });
        expect(pending.length).toBe(1);

        const extra = createDerivedNode(() => step);
        retainedExtras.push(retainDerivedNode(extra));
        expect(scheduleCalls).toBe(1);
        expect(pending.length).toBe(1);
      }

      const finalCallback = pending.shift()!;
      let finalBudget = 1;
      finalCallback({
        didTimeout: false,
        timeRemaining: () => {
          if (finalBudget > 0) {
            finalBudget -= 1;
            return 1;
          }
          return 0;
        },
      });
      expect(pending.length).toBe(0);
      expect(scheduleCalls).toBe(1);
      expect(nodes.every((node) => statusOf(node) === UNCOMPUTED)).toBe(true);
    } finally {
      retainedExtras.forEach((extraRetain) => releaseRetain(extraRetain));
      disposeAll();
    }
  });

  test('takeUnneeded clears pending schedule, and disposeIfUnneeded requests schedule only when moving queue from empty to non-empty', () => {
    let scheduleCalls = 0;
    scheduler.schedule = () => {
      scheduleCalls += 1;
    };

    // Release inside a batch so schedule is pending before takeUnneeded runs.
    const leaf = createDerivedNode(() => 1);
    const leafRetain = retainDerivedNode(leaf);
    startWriteBatch();
    releaseRetain(leafRetain);
    const takenLeaf = takeUnneeded();
    expect(takenLeaf).toEqual([leaf]);
    endWriteBatch();
    expect(scheduleCalls).toBe(0);

    // disposeIfUnneeded on a leaf leaves nothing queued -> no schedule requested.
    expect(disposeIfUnneeded(leaf)).toBe(true);
    update();
    expect(scheduleCalls).toBe(0);

    // disposeIfUnneeded on a parent whose disposal leaves its dependency unneeded
    // moves the cleanup queue from empty to non-empty -> requests schedule once.
    const dep = createDerivedNode(() => 10);
    const top = createDerivedNode((callingNode) =>
      readDerived(callingNode, dep),
    );
    const topRetain = retainDerivedNode(top);
    releaseRetain(topRetain);
    expect(scheduleCalls).toBe(1);
    const takenTop = takeUnneeded();
    expect(takenTop).toEqual([top]);
    expect(disposeIfUnneeded(top)).toBe(true);
    expect(statusOf(top)).toBe(UNCOMPUTED);
    expect(statusOf(dep)).toBe(CLEAN);
    // Outermost operation fires the requested schedule once.
    update();
    expect(scheduleCalls).toBe(2);
    update();
    expect(scheduleCalls).toBe(2);
  });
});
