import { UNCOMPUTED, CLEAN, SCAN_SEEN, NO_FLAGS } from '../src/state';
import { afterEach, beforeEach, describe, expect, test } from 'vitest';
import {
  createDerivedNode,
  createSourceNode,
  disposeAll,
  disposeIfUnneeded,
  disposeNext,
  disposeOlderThanUpdates,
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
} from '../src/index';
import { cutOff } from '../src/disposal/age-drain';
import { internal } from './internal';
import { statusOf } from './status';

let scheduleCalls = 0;

beforeEach(() => {
  scheduleCalls = 0;
  scheduler.schedule = () => {
    scheduleCalls += 1;
  };
});

afterEach(() => {
  disposeAll();
});

/** A computed node that nothing needs, with one cleanup queue entry from its top-level read. */
function queuedNode(value = 1): DerivedNode<number> {
  const node = createDerivedNode(() => value);
  readDerivedOutsideComputation(node);
  return node;
}

function statuses(nodes: ReadonlyArray<DerivedNode<unknown>>) {
  return nodes.map(statusOf);
}

describe('disposeOlderThanUpdates with one update before each drain', () => {
  test('an entry younger than minAge stays, and is disposed at the drain at which it is minAge updates old', () => {
    const d1 = queuedNode();
    expect(updateThenDrain(2)).toBe(1);
    const d2 = queuedNode();
    expect(updateThenDrain(2)).toBe(2);
    expect(statuses([d1, d2])).toEqual([CLEAN, CLEAN]);
    expect(updateThenDrain(2)).toBe(1);
    expect(statuses([d1, d2])).toEqual([UNCOMPUTED, CLEAN]);
    expect(updateThenDrain(2)).toBe(0);
    expect(statuses([d1, d2])).toEqual([UNCOMPUTED, UNCOMPUTED]);
  });

  test('minAge 1 disposes an entry at the second drain after it was queued', () => {
    const d1 = queuedNode();
    expect(updateThenDrain(1)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('minAge 0 disposes every unneeded node queued before the call, and in the same call the dependencies that this leaves unneeded', () => {
    const s1 = createSourceNode(1);
    const d1 = createDerivedNode((callingNode) => readSource(callingNode, s1));
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    expect(updateThenDrain(0)).toBe(0);
    expect(statuses([d1, d2])).toEqual([UNCOMPUTED, UNCOMPUTED]);
  });

  test('on an empty queue it disposes nothing and returns 0', () => {
    expect(updateThenDrain(0)).toBe(0);
    expect(updateThenDrain(1)).toBe(0);
    expect(updateThenDrain(4)).toBe(0);
    expect(disposeNext()).toBe(false);
  });

  test('a chain whose top is old enough is freed in one drain, whatever the age of its lower nodes', () => {
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    const d3 = createDerivedNode((callingNode) => readDerived(callingNode, d2));
    const d4 = createDerivedNode((callingNode) => readDerived(callingNode, d3));
    readDerivedOutsideComputation(d4);
    expect(updateThenDrain(1)).toBe(1);
    expect(statuses([d1, d2, d3, d4])).toEqual([CLEAN, CLEAN, CLEAN, CLEAN]);
    expect(updateThenDrain(1)).toBe(0);
    expect(statuses([d1, d2, d3, d4])).toEqual([
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
    ]);
  });

  test('the cascade keeps a dependency that another node still reads', () => {
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    const d3 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    retainDerivedNode(d3);
    readDerivedOutsideComputation(d2);
    updateThenDrain(1);
    expect(updateThenDrain(1)).toBe(0);
    expect(statuses([d1, d2, d3])).toEqual([CLEAN, UNCOMPUTED, CLEAN]);
  });

  test('a node that the cascade would reach but that is needed again before the drain is not freed, and its release queues it at age 0', () => {
    const d1 = createDerivedNode(() => 1);
    readDerivedOutsideComputation(d1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    updateThenDrain(1);
    const r1 = retainDerivedNode(d1);
    expect(updateThenDrain(1)).toBe(0);
    expect(statuses([d1, d2])).toEqual([CLEAN, UNCOMPUTED]);
    releaseRetain(r1);
    expect(updateThenDrain(1)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('a cascading drain that empties the queue requests no schedule call, and one that leaves young entries requests exactly one', () => {
    const s1 = createSourceNode(1);
    const reader = createDerivedNode((callingNode) =>
      readSource(callingNode, s1),
    );
    retainDerivedNode(reader);
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    updateThenDrain(1);
    update();
    scheduleCalls = 0;
    expect(disposeOlderThanUpdates(1)).toBe(0);
    expect(statuses([d1, d2])).toEqual([UNCOMPUTED, UNCOMPUTED]);
    readDerivedOutsideComputation(reader);
    update();
    expect(scheduleCalls).toBe(0);
    const d3 = createDerivedNode(() => 1);
    const d4 = createDerivedNode((callingNode) => readDerived(callingNode, d3));
    readDerivedOutsideComputation(d4);
    updateThenDrain(1);
    const young = queuedNode(5);
    update();
    scheduleCalls = 0;
    expect(disposeOlderThanUpdates(1)).toBe(1);
    expect(statuses([d3, d4, young])).toEqual([UNCOMPUTED, UNCOMPUTED, CLEAN]);
    readDerivedOutsideComputation(reader);
    readDerivedOutsideComputation(reader);
    expect(scheduleCalls).toBe(1);
  });

  test('of several entries of a node, the newest decides its age', () => {
    const d1 = queuedNode();
    updateThenDrain(2);
    updateThenDrain(2);
    readDerivedOutsideComputation(d1);
    expect(updateThenDrain(2)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(2)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('a node that is needed again and then released is not freed before its new entry is old enough', () => {
    const d1 = queuedNode();
    updateThenDrain(1);
    const r1 = retainDerivedNode(d1);
    releaseRetain(r1);
    expect(updateThenDrain(1)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('the entries of a node that is needed at the drain are dropped, and its release queues it again at age 0', () => {
    const d1 = queuedNode();
    updateThenDrain(1);
    const r1 = retainDerivedNode(d1);
    expect(updateThenDrain(1)).toBe(0);
    expect(statusOf(d1)).toBe(CLEAN);
    releaseRetain(r1);
    expect(updateThenDrain(1)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    expect(updateThenDrain(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('every node has the scan bit clear after a drain', () => {
    const nodes = [queuedNode(1), queuedNode(2), queuedNode(3)];
    readDerivedOutsideComputation(nodes[0] as DerivedNode<number>);
    const retained = retainDerivedNode(nodes[1] as DerivedNode<number>);
    const flagsClear = () =>
      nodes.every(
        (node) => (internal(node).traversalFlags & SCAN_SEEN) === NO_FLAGS,
      );
    updateThenDrain(1);
    expect(flagsClear()).toBe(true);
    releaseRetain(retained);
    updateThenDrain(1);
    expect(flagsClear()).toBe(true);
    updateThenDrain(1);
    expect(flagsClear()).toBe(true);
    expect(statuses(nodes)).toEqual([UNCOMPUTED, UNCOMPUTED, UNCOMPUTED]);
  });

  test('compaction keeps the order and the age of every kept entry when it drops entries between segments', () => {
    const a = queuedNode(1);
    const dropped = queuedNode(2);
    const retained = retainDerivedNode(dropped);
    expect(updateThenDrain(3)).toBe(1);
    const b = queuedNode(3);
    const duplicate = queuedNode(4);
    readDerivedOutsideComputation(duplicate);
    expect(updateThenDrain(3)).toBe(3);
    const c = queuedNode(5);
    expect(updateThenDrain(3)).toBe(4);
    expect(statuses([a, b, duplicate, c])).toEqual([
      CLEAN,
      CLEAN,
      CLEAN,
      CLEAN,
    ]);
    expect(updateThenDrain(3)).toBe(3);
    expect(statuses([a, b, duplicate, c])).toEqual([
      UNCOMPUTED,
      CLEAN,
      CLEAN,
      CLEAN,
    ]);
    expect(updateThenDrain(3)).toBe(1);
    expect(statuses([b, duplicate, c])).toEqual([
      UNCOMPUTED,
      UNCOMPUTED,
      CLEAN,
    ]);
    expect(updateThenDrain(3)).toBe(0);
    expect(statusOf(c)).toBe(UNCOMPUTED);
    expect(statusOf(dropped)).toBe(CLEAN);
    releaseRetain(retained);
  });

  test('after a disposeAll and new entries, no entry is judged older than it is', () => {
    const a = queuedNode(1);
    updateThenDrain(1);
    disposeAll();
    expect(statusOf(a)).toBe(UNCOMPUTED);
    const nodes = [queuedNode(2), queuedNode(3), queuedNode(4)];
    expect(updateThenDrain(1)).toBe(3);
    expect(statuses(nodes)).toEqual([CLEAN, CLEAN, CLEAN]);
    expect(updateThenDrain(1)).toBe(0);
    expect(statuses(nodes)).toEqual([UNCOMPUTED, UNCOMPUTED, UNCOMPUTED]);
  });

  test('after disposeNext calls that remove the entry at the last boundary, no entry is judged older than it is', () => {
    const a = queuedNode(1);
    const b = queuedNode(2);
    updateThenDrain(1);
    expect(disposeNext()).toBe(true);
    expect(disposeNext()).toBe(true);
    expect(statuses([a, b])).toEqual([CLEAN, UNCOMPUTED]);
    const c = queuedNode(3);
    const d = queuedNode(4);
    expect(updateThenDrain(1)).toBe(3);
    expect(statuses([a, c, d])).toEqual([CLEAN, CLEAN, CLEAN]);
    expect(updateThenDrain(1)).toBe(0);
    expect(statuses([a, c, d])).toEqual([UNCOMPUTED, UNCOMPUTED, UNCOMPUTED]);
  });

  test('disposeNext and disposeAll skip the entry that disposeOlderThanUpdates leaves at its boundary, and a drain that leaves entries or an enqueue onto an empty queue makes the next outermost operation call schedule', () => {
    const a = queuedNode(1);
    scheduleCalls = 0;
    updateThenDrain(1);
    queuedNode(2);
    expect(scheduleCalls).toBe(1);
    expect(disposeNext()).toBe(true);
    expect(disposeNext()).toBe(true);
    expect(disposeNext()).toBe(false);
    expect(statusOf(a)).toBe(UNCOMPUTED);
    queuedNode(3);
    expect(scheduleCalls).toBe(2);
    updateThenDrain(1);
    disposeAll();
    expect(disposeNext()).toBe(false);
    queuedNode(4);
    expect(scheduleCalls).toBe(3);
  });

  test('after a drain that leaves entries, an idle app gets no schedule call, and the next outermost operation gets exactly one', async () => {
    const s1 = createSourceNode(1);
    const reader = createDerivedNode((callingNode) =>
      readSource(callingNode, s1),
    );
    retainDerivedNode(reader);
    const d1 = queuedNode();
    scheduleCalls = 0;
    expect(disposeOlderThanUpdates(2)).toBe(1);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(scheduleCalls).toBe(0);
    readDerivedOutsideComputation(reader);
    expect(scheduleCalls).toBe(1);
    readDerivedOutsideComputation(reader);
    update();
    expect(scheduleCalls).toBe(1);
    expect(disposeOlderThanUpdates(2)).toBe(1);
    update();
    expect(scheduleCalls).toBe(2);
    expect(disposeOlderThanUpdates(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
    update();
    readDerivedOutsideComputation(reader);
    expect(scheduleCalls).toBe(2);
  });
});

describe('takeUnneeded and disposeIfUnneeded', () => {
  test('takeUnneeded empties the queue and returns the node of each entry once, oldest first, without needed or disposed nodes', () => {
    const a = queuedNode(1);
    const b = queuedNode(2);
    readDerivedOutsideComputation(a);
    const needed = queuedNode(3);
    retainDerivedNode(needed);
    const disposed = queuedNode(4);
    expect(disposeIfUnneeded(disposed)).toBe(true);
    expect(takeUnneeded()).toEqual([a, b, a]);
    expect(takeUnneeded()).toEqual([]);
    expect(disposeNext()).toBe(false);
    expect(statuses([a, b])).toEqual([CLEAN, CLEAN]);
  });

  test('takeUnneeded leaves the marker of disposeOlderThanUpdates behind, and the next drain treats every entry as age 0', () => {
    const a = queuedNode(1);
    updateThenDrain(1);
    expect(takeUnneeded()).toEqual([a]);
    const b = queuedNode(2);
    expect(updateThenDrain(1)).toBe(1);
    expect(statusOf(b)).toBe(CLEAN);
  });

  test('takeUnneeded on an empty queue returns an empty array, and a later release calls schedule', () => {
    expect(takeUnneeded()).toEqual([]);
    queuedNode(1);
    expect(scheduleCalls).toBe(1);
    takeUnneeded();
    queuedNode(2);
    expect(scheduleCalls).toBe(2);
  });

  test('disposeIfUnneeded disposes an unneeded node and queues the dependencies its disposal leaves unneeded', () => {
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    takeUnneeded();
    expect(disposeIfUnneeded(d2)).toBe(true);
    expect(statuses([d1, d2])).toEqual([CLEAN, UNCOMPUTED]);
    expect(takeUnneeded()).toEqual([d1]);
  });

  test('disposeIfUnneeded returns false for a needed node and for a disposed node, and changes neither', () => {
    const needed = createDerivedNode(() => 1);
    const r1 = retainDerivedNode(needed);
    expect(disposeIfUnneeded(needed)).toBe(false);
    expect(statusOf(needed)).toBe(CLEAN);
    releaseRetain(r1);
    expect(disposeIfUnneeded(needed)).toBe(true);
    expect(disposeIfUnneeded(needed)).toBe(false);
    expect(statusOf(needed)).toBe(UNCOMPUTED);
    const never = createDerivedNode(() => 1);
    expect(disposeIfUnneeded(never)).toBe(false);
  });

  test('a taken node that becomes needed and is released again is queued again', () => {
    const d1 = queuedNode();
    expect(takeUnneeded()).toEqual([d1]);
    const r1 = retainDerivedNode(d1);
    expect(disposeIfUnneeded(d1)).toBe(false);
    releaseRetain(r1);
    expect(takeUnneeded()).toEqual([d1]);
  });
});

/** One update: an outermost batch with no writes, whose `endWriteBatch` ends outermost. */
function update(): void {
  startWriteBatch();
  endWriteBatch();
}

/** One update, then one drain, so each drain is one update after the previous one. */
function updateThenDrain(minAge: number): number {
  update();
  return disposeOlderThanUpdates(minAge);
}

describe('disposeOlderThanUpdates', () => {
  test('an entry younger than minAge updates stays, and is disposed at the first drain at which it is minAge updates old', () => {
    const d1 = queuedNode();
    expect(disposeOlderThanUpdates(2)).toBe(1);
    update();
    expect(disposeOlderThanUpdates(2)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    update();
    expect(disposeOlderThanUpdates(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('drains without updates in between do not age an entry', () => {
    const d1 = queuedNode();
    for (let drain = 0; drain < 10; drain += 1) {
      expect(disposeOlderThanUpdates(1)).toBe(1);
    }
    expect(statusOf(d1)).toBe(CLEAN);
    update();
    expect(disposeOlderThanUpdates(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('an entry counts from the first drain after it was queued, so updates before that drain do not age it', () => {
    const d1 = queuedNode();
    update();
    update();
    expect(disposeOlderThanUpdates(2)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    update();
    update();
    expect(disposeOlderThanUpdates(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('of several entries of a node, the newest decides its age', () => {
    const d1 = queuedNode();
    disposeOlderThanUpdates(2);
    update();
    update();
    readDerivedOutsideComputation(d1);
    expect(disposeOlderThanUpdates(2)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    update();
    update();
    expect(disposeOlderThanUpdates(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('a node that is needed again and then released starts at age 0 again', () => {
    const d1 = queuedNode();
    disposeOlderThanUpdates(1);
    update();
    const r1 = retainDerivedNode(d1);
    releaseRetain(r1);
    expect(disposeOlderThanUpdates(1)).toBe(1);
    expect(statusOf(d1)).toBe(CLEAN);
    update();
    expect(disposeOlderThanUpdates(1)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('minAge 0 disposes every unneeded node queued before the call without an update, and minAge 1 needs one update', () => {
    const d1 = queuedNode();
    expect(disposeOlderThanUpdates(0)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
    const d2 = queuedNode();
    expect(disposeOlderThanUpdates(1)).toBe(1);
    expect(statusOf(d2)).toBe(CLEAN);
    update();
    expect(disposeOlderThanUpdates(1)).toBe(0);
    expect(statusOf(d2)).toBe(UNCOMPUTED);
  });

  test('on an empty queue it disposes nothing and returns 0', () => {
    expect(disposeOlderThanUpdates(0)).toBe(0);
    expect(disposeOlderThanUpdates(1)).toBe(0);
    update();
    expect(disposeOlderThanUpdates(3)).toBe(0);
  });

  test('a writeSource that marks a dependent and an outermost endWriteBatch count as updates; a write that marks nothing, a nested endWriteBatch, a release and a top-level read do not', () => {
    const s1 = createSourceNode(1);
    const reader = createDerivedNode((callingNode) =>
      readSource(callingNode, s1),
    );
    retainDerivedNode(reader);
    const unread = createSourceNode(1);
    const d1 = queuedNode();
    disposeOlderThanUpdates(2);
    writeSource(unread, 2);
    const r2 = retainDerivedNode(createDerivedNode(() => 3));
    releaseRetain(r2);
    readDerivedOutsideComputation(reader);
    expect(disposeOlderThanUpdates(2)).toBe(2);
    expect(statusOf(d1)).toBe(CLEAN);
    startWriteBatch();
    startWriteBatch();
    endWriteBatch();
    writeSource(s1, 2);
    endWriteBatch();
    expect(disposeOlderThanUpdates(2)).toBe(2);
    expect(statusOf(d1)).toBe(CLEAN);
    readDerivedOutsideComputation(reader);
    writeSource(s1, 3);
    expect(disposeOlderThanUpdates(2)).toBe(0);
    expect(statusOf(d1)).toBe(UNCOMPUTED);
  });

  test('after a disposeAll or a takeUnneeded, no entry is judged older than it is', () => {
    queuedNode(1);
    disposeOlderThanUpdates(1);
    update();
    disposeAll();
    const a = [queuedNode(2), queuedNode(3)];
    expect(disposeOlderThanUpdates(1)).toBe(2);
    expect(statuses(a)).toEqual([CLEAN, CLEAN]);
    update();
    takeUnneeded();
    const c = queuedNode(5);
    update();
    expect(disposeOlderThanUpdates(1)).toBe(1);
    expect(statusOf(c)).toBe(CLEAN);
  });

  test('every node has the scan bit clear after a drain', () => {
    const nodes = [queuedNode(1), queuedNode(2)];
    readDerivedOutsideComputation(nodes[0] as DerivedNode<number>);
    disposeOlderThanUpdates(1);
    update();
    disposeOlderThanUpdates(1);
    expect(
      nodes.every(
        (node) => (internal(node).traversalFlags & SCAN_SEEN) === NO_FLAGS,
      ),
    ).toBe(true);
    expect(statuses(nodes)).toEqual([UNCOMPUTED, UNCOMPUTED]);
  });
});

/** Whether the last drain skipped a disposal for its budget. */
function cutOffAfterDrain(): boolean {
  return cutOff;
}

/** An `IdleDeadline` that lets a drain make `count` disposals: the first needs no check, and each later one needs a check with time left. */
function deadlineAllowing(count: number): IdleDeadline {
  let checks = 0;
  return {
    didTimeout: false,
    timeRemaining: () => {
      checks += 1;
      return checks < count ? 1 : 0;
    },
  };
}

/** `count` unneeded nodes, each queued once, all at least one update old after `update()` and a drain. */
function oldNodes(count: number): ReadonlyArray<DerivedNode<number>> {
  const nodes = Array.from({ length: count }, (_, index) => queuedNode(index));
  disposeOlderThanUpdates(1);
  update();
  return nodes;
}

describe('disposeOlderThanUpdates with a budget', () => {
  test('a drain whose budget runs out after k disposals disposes the k oldest entries and keeps the rest old, so the next drain disposes them without an update', () => {
    const nodes = oldNodes(5);
    expect(disposeOlderThanUpdates(1, deadlineAllowing(2))).toBe(3);
    expect(statuses(nodes)).toEqual([
      UNCOMPUTED,
      UNCOMPUTED,
      CLEAN,
      CLEAN,
      CLEAN,
    ]);
    expect(disposeOlderThanUpdates(1)).toBe(0);
    expect(statuses(nodes)).toEqual([
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
    ]);
  });

  test('a drain cut off in its cascade leaves the rest of the chain with cascade status, which the next drain disposes whatever minAge is, unless a node is needed again', () => {
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    const d3 = createDerivedNode((callingNode) => readDerived(callingNode, d2));
    const d4 = createDerivedNode((callingNode) => readDerived(callingNode, d3));
    readDerivedOutsideComputation(d4);
    disposeOlderThanUpdates(1);
    update();
    expect(disposeOlderThanUpdates(1, deadlineAllowing(2))).toBe(1);
    expect(statuses([d1, d2, d3, d4])).toEqual([
      CLEAN,
      CLEAN,
      UNCOMPUTED,
      UNCOMPUTED,
    ]);
    expect(disposeOlderThanUpdates(8)).toBe(0);
    expect(statuses([d1, d2])).toEqual([UNCOMPUTED, UNCOMPUTED]);
    const e1 = createDerivedNode(() => 1);
    const e2 = createDerivedNode((callingNode) => readDerived(callingNode, e1));
    const e3 = createDerivedNode((callingNode) => readDerived(callingNode, e2));
    readDerivedOutsideComputation(e3);
    disposeOlderThanUpdates(1);
    update();
    expect(disposeOlderThanUpdates(1, deadlineAllowing(1))).toBe(1);
    expect(statuses([e1, e2, e3])).toEqual([CLEAN, CLEAN, UNCOMPUTED]);
    const r2 = retainDerivedNode(e2);
    expect(disposeOlderThanUpdates(8)).toBe(0);
    expect(statuses([e1, e2])).toEqual([CLEAN, CLEAN]);
    releaseRetain(r2);
    expect(disposeOlderThanUpdates(8)).toBe(1);
    expect(statusOf(e2)).toBe(CLEAN);
  });

  test('a budget that is already spent when the scan ends, or zero, still disposes exactly one old entry, with no cascade', () => {
    const nodes = oldNodes(3);
    expect(disposeOlderThanUpdates(1, performance.now() - 1000)).toBe(2);
    expect(statuses(nodes)).toEqual([UNCOMPUTED, CLEAN, CLEAN]);
    const zero: IdleDeadline = { didTimeout: true, timeRemaining: () => 0 };
    expect(disposeOlderThanUpdates(1, zero)).toBe(1);
    expect(statuses(nodes)).toEqual([UNCOMPUTED, UNCOMPUTED, CLEAN]);
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    disposeOlderThanUpdates(1);
    update();
    expect(statusOf(nodes[2] as DerivedNode<number>)).toBe(UNCOMPUTED);
    expect(disposeOlderThanUpdates(1, zero)).toBe(1);
    expect(statuses([d1, d2])).toEqual([CLEAN, UNCOMPUTED]);
  });

  test('a budget that covers the whole drain gives the result of a drain without a budget', () => {
    const d1 = createDerivedNode(() => 1);
    const d2 = createDerivedNode((callingNode) => readDerived(callingNode, d1));
    readDerivedOutsideComputation(d2);
    const nodes = oldNodes(3);
    const young = queuedNode(9);
    expect(disposeOlderThanUpdates(1, deadlineAllowing(100))).toBe(1);
    expect(statuses([...nodes, d1, d2, young])).toEqual([
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      UNCOMPUTED,
      CLEAN,
    ]);
    expect(cutOffAfterDrain()).toBe(false);
  });

  test('a drain cut off by its budget requests exactly one schedule call, at the next outermost operation, and none while idle', async () => {
    const s1 = createSourceNode(1);
    const reader = createDerivedNode((callingNode) =>
      readSource(callingNode, s1),
    );
    retainDerivedNode(reader);
    oldNodes(3);
    readDerivedOutsideComputation(reader);
    scheduleCalls = 0;
    expect(disposeOlderThanUpdates(1, deadlineAllowing(1))).toBe(2);
    expect(cutOffAfterDrain()).toBe(true);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(scheduleCalls).toBe(0);
    readDerivedOutsideComputation(reader);
    readDerivedOutsideComputation(reader);
    expect(scheduleCalls).toBe(1);
  });

  test('a sequence of zero-time deadlines empties the old entries in as many drains as there are old entries', () => {
    const nodes = oldNodes(6);
    const zero: IdleDeadline = { didTimeout: true, timeRemaining: () => 0 };
    let drains = 0;
    do {
      disposeOlderThanUpdates(1, zero);
      drains += 1;
    } while (cutOffAfterDrain() && drains <= nodes.length);
    expect(drains).toBe(nodes.length);
    expect(nodes.every((node) => statusOf(node) === UNCOMPUTED)).toBe(true);
  });
});
