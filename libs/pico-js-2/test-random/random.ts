import { expect, test, vi } from 'vitest';
import { at } from '../test/at';
import { countReachable } from '../test/garbage';
import {
  runCase,
  type Batch,
  type Case,
  type Leftover,
  type NodeName,
  type Operation,
  type Outcome,
  type Release,
  type Write,
} from '../test/harness';
import type { Api } from '../test/reference';
import type { Graph, PointerTarget, Selection } from '../test/world';

/*
 * Random graphs of records, nested objects and joins, compared with a direct
 * evaluation. PICO_JS_RANDOM_SEEDS is the number of cases, and
 * PICO_JS_RANDOM_START is the first seed.
 */

const FIRST_SEED = Number(process.env['PICO_JS_RANDOM_START'] ?? 1);
const SEED_COUNT = Number(process.env['PICO_JS_RANDOM_SEEDS'] ?? 5_000);
/** The number of cases between two collections of garbage. */
const CASES_PER_COLLECTION = 500;
const MAXIMUM_REDUCTIONS = 2_000;

class Random {
  #state: number;

  constructor(seed: number) {
    this.#state = seed;
  }

  /** mulberry32, a number from 0 to 1. */
  next(): number {
    this.#state = (this.#state + 0x6d2b79f5) | 0;
    let t = this.#state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  }

  below(limit: number): number {
    return Math.floor(this.next() * limit);
  }

  between(least: number, most: number): number {
    return least + this.below(most - least + 1);
  }

  chance(probability: number): boolean {
    return this.next() < probability;
  }

  pick<TItem>(items: ReadonlyArray<TItem>): TItem {
    return at(items, this.below(items.length));
  }

  list<TItem>(length: number, item: () => TItem): Array<TItem> {
    return Array.from({ length }, item);
  }
}

function randomSelection(
  random: Random,
  index: number,
  selectionCount: number,
  scalarCount: number,
  linkCount: number,
): Selection {
  const scalar = (): number => random.below(scalarCount);
  const anySelection = (): number => random.below(selectionCount);
  const roll = random.next();
  if (index === 0 || roll < 0.5) {
    return {
      kind: 'Object',
      scalars: random.list(random.between(0, 2), scalar),
      links: random.list(random.between(index === 0 ? 0 : 1, 2), () => ({
        link: random.below(linkCount),
        selection: anySelection(),
        storage: random.chance(0.15) ? 'Fresh' : 'Stored',
      })),
      equalResult: random.chance(0.3) ? 'Previous' : 'New',
    };
  }
  if (roll < 0.58) {
    return { kind: 'Parity', scalars: random.list(2, scalar) };
  }
  if (roll < 0.66) {
    return {
      kind: 'Condition',
      scalar: scalar(),
      even: random.below(index),
      odd: random.below(index),
    };
  }
  if (roll < 0.76) {
    return {
      kind: 'ConditionJoin',
      scalar: scalar(),
      even: anySelection(),
      odd: anySelection(),
    };
  }
  if (roll < 0.88) {
    return {
      kind: 'Root',
      link: random.below(linkCount),
      otherwise: anySelection(),
    };
  }
  if (roll < 0.94) {
    return {
      kind: 'LinkedScalar',
      link: random.below(linkCount),
      scalar: scalar(),
    };
  }
  return random.chance(0.5)
    ? { kind: 'Pointer' }
    : { kind: 'LinkedPointer', link: random.below(linkCount) };
}

function randomGraph(random: Random): Graph {
  const scalarCount = random.between(1, 2);
  const linkCount = random.between(1, 2);
  const selectionCount = random.between(1, 5);
  let index = 0;
  return {
    recordCount: random.between(2, 5),
    scalarCount,
    linkCount,
    selections: random.list(selectionCount, () => {
      const selection = randomSelection(
        random,
        index,
        selectionCount,
        scalarCount,
        linkCount,
      );
      index += 1;
      return selection;
    }),
  };
}

function randomCase(seed: number): Case {
  const random = new Random(seed);
  const graph = randomGraph(random);
  const record = (): number => random.below(graph.recordCount);
  const node = (): NodeName => ({
    record: record(),
    selection: random.below(graph.selections.length),
  });
  // A link to a record with a greater index cannot make a cycle.
  const mayMakeCycles = random.chance(0.25);
  const write = (): Write => {
    const roll = random.next();
    if (roll < 0.4) {
      return {
        kind: 'WriteScalar',
        record: record(),
        scalar: random.below(graph.scalarCount),
        value: random.below(3),
      };
    }
    if (roll < 0.92) {
      const from = record();
      const candidates = Array.from(
        { length: graph.recordCount },
        (_, index) => index,
      ).filter((index) => mayMakeCycles || index > from);
      return {
        kind: 'WriteLink',
        record: from,
        link: random.below(graph.linkCount),
        target:
          candidates.length === 0 || random.chance(0.2)
            ? null
            : random.pick(candidates),
      };
    }
    const target: PointerTarget = random.chance(0.4)
      ? {
          kind: 'Scalar',
          record: record(),
          scalar: random.below(graph.scalarCount),
        }
      : { kind: 'Node', ...node() };
    return { kind: 'WritePointer', record: record(), target };
  };
  const release = (): Release => ({
    kind: 'Release',
    retain: random.below(8),
  });
  const batch = (depth: number): Batch => ({
    kind: 'Batch',
    items: random.list(random.between(1, 5), () => {
      const roll = random.next();
      return roll < 0.1 && depth < 2
        ? batch(depth + 1)
        : roll < 0.25
          ? release()
          : write();
    }),
  });
  const operation = (): Operation => {
    const roll = random.next();
    if (roll < 0.4) {
      return write();
    }
    if (roll < 0.55) {
      return batch(0);
    }
    if (roll < 0.68) {
      return { kind: 'Read', node: node() };
    }
    if (roll < 0.86) {
      return {
        kind: 'Retain',
        node: node(),
        onChangeReads: random.chance(0.35)
          ? undefined
          : random.list(random.chance(0.3) ? 1 : 0, node),
      };
    }
    if (roll < 0.95) {
      return release();
    }
    return { kind: random.chance(0.5) ? 'DisposeAll' : 'DisposeNext' };
  };
  const links = random.list(graph.recordCount, () => write());
  return {
    graph,
    cleanup: random.chance(0.5) ? 'EachOperation' : 'OnRequest',
    operations: [
      ...links,
      ...random.list(random.between(4, 24), () => operation()),
    ],
  };
}

function* smallerOperations(
  operations: ReadonlyArray<Operation>,
): Generator<ReadonlyArray<Operation>> {
  for (let size = operations.length; size >= 1; size = Math.floor(size / 2)) {
    for (let start = 0; start < operations.length; start += size) {
      yield [...operations.slice(0, start), ...operations.slice(start + size)];
    }
  }
  for (const [index, operation] of operations.entries()) {
    const replaced = (
      ...items: ReadonlyArray<Operation>
    ): ReadonlyArray<Operation> => [
      ...operations.slice(0, index),
      ...items,
      ...operations.slice(index + 1),
    ];
    if (operation.kind === 'Batch') {
      yield replaced(...operation.items);
      for (const item of operation.items.keys()) {
        yield replaced({
          kind: 'Batch',
          items: operation.items.filter((_, other) => other !== item),
        });
      }
    }
    if (operation.kind === 'Retain') {
      if ((operation.onChangeReads?.length ?? 0) > 0) {
        yield replaced({ ...operation, onChangeReads: [] });
      }
    }
    if (operation.kind === 'Release' && operation.retain > 0) {
      yield replaced({ kind: 'Release', retain: 0 });
    }
  }
}

function* smallerCases(testCase: Case): Generator<Case> {
  for (const operations of smallerOperations(testCase.operations)) {
    yield { ...testCase, operations };
  }
  const { graph } = testCase;
  for (const [index, selection] of graph.selections.entries()) {
    const replaced = (smaller: Selection): Case => ({
      ...testCase,
      graph: {
        ...graph,
        selections: graph.selections.map((other, position) =>
          position === index ? smaller : other,
        ),
      },
    });
    if (selection.kind !== 'Object') {
      yield replaced({
        kind: 'Object',
        scalars: [0],
        links: [],
        equalResult: 'New',
      });
      continue;
    }
    for (const position of selection.scalars.keys()) {
      yield replaced({
        ...selection,
        scalars: selection.scalars.filter((_, other) => other !== position),
      });
    }
    for (const position of selection.links.keys()) {
      yield replaced({
        ...selection,
        links: selection.links.filter((_, other) => other !== position),
      });
    }
    if (selection.links.some((link) => link.storage === 'Fresh')) {
      yield replaced({
        ...selection,
        links: selection.links.map((link) => ({ ...link, storage: 'Stored' })),
      });
    }
    if (selection.equalResult === 'Previous') {
      yield replaced({ ...selection, equalResult: 'New' });
    }
  }
}

/** A module of its own, because a throw leaves the engine in any state. */
async function loadEngine(): Promise<Api> {
  vi.resetModules();
  const engine: unknown = await import('../src/index');
  return engine as Api;
}

type Failure = { readonly testCase: Case; readonly message: string };

/** The smallest failing case that a removal of one part at a time finds. */
async function reduceFailure(failure: Failure): Promise<Failure> {
  let smallest = failure;
  let api = await loadEngine();
  let tries = 0;
  for (let found = true; found; ) {
    found = false;
    for (const testCase of smallerCases(smallest.testCase)) {
      tries += 1;
      if (tries > MAXIMUM_REDUCTIONS) {
        return smallest;
      }
      const outcome = runCase(api, testCase);
      if (outcome.kind !== 'Passed') {
        api = await loadEngine();
      }
      if (outcome.kind === 'Failed') {
        smallest = { testCase, message: outcome.message };
        found = true;
        break;
      }
    }
  }
  return smallest;
}

test('every value, callback and computation agrees with a direct evaluation', async () => {
  let api = await loadEngine();
  const counts: Record<Outcome['kind'], number> = {
    Passed: 0,
    CycleReported: 0,
    Failed: 0,
  };
  let computations = 0;
  let callbacks = 0;
  let leftovers: Array<Leftover> = [];
  for (let seed = FIRST_SEED; seed < FIRST_SEED + SEED_COUNT; seed += 1) {
    const testCase = randomCase(seed);
    const outcome = runCase(api, testCase);
    counts[outcome.kind] += 1;
    switch (outcome.kind) {
      case 'Passed':
        computations += outcome.computations;
        callbacks += outcome.callbacks;
        leftovers.push(outcome.leftover);
        break;
      case 'CycleReported':
        api = await loadEngine();
        break;
      case 'Failed': {
        const reduced = await reduceFailure({
          testCase,
          message: outcome.message,
        });
        expect.fail(
          `seed ${seed}: ${reduced.message}\n${JSON.stringify(reduced.testCase)}`,
        );
      }
    }
    if (leftovers.length === CASES_PER_COLLECTION) {
      expect(await countReachable(leftovers)).toBe(0);
      leftovers = [];
    }
  }
  expect(await countReachable(leftovers)).toBe(0);
  console.log(JSON.stringify({ ...counts, computations, callbacks }));
});
