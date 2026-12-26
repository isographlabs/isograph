import { expect, test, vi } from 'vitest';
import { countReachable } from '../test/garbage';
import {
  hasCycle,
  runCase,
  type Case,
  type Leftover,
  type Operation,
  type Outcome,
  type Write,
} from '../test/harness';
import type { Api } from '../test/reference';
import type { Graph, Selection } from '../test/world';

/*
 * Every graph of two records and up to PICO_EXHAUSTIVE_SELECTIONS selections,
 * with at most one link at the start. A retain holds the last selection of the
 * first record, and at most one more retain holds any node, each with and
 * without an `onChange`. Then come every two writes, one after the other and in
 * one batch. States with a cycle are left out.
 */

const MAXIMUM_SELECTIONS = Number(
  process.env['PICO_EXHAUSTIVE_SELECTIONS'] ?? 2,
);
const CASES_PER_COLLECTION = 20_000;
const RECORDS = [0, 1];

function* selections(index: number, count: number): Generator<Selection> {
  const all = Array.from({ length: count }, (_, other) => other);
  for (const scalars of [[], [0]]) {
    yield { kind: 'Object', scalars, links: [], equalResult: 'New' };
    for (const selection of all) {
      yield {
        kind: 'Object',
        scalars,
        links: [{ link: 0, selection, storage: 'Stored' }],
        equalResult: 'New',
      };
    }
  }
  for (const even of all) {
    for (const odd of all) {
      yield { kind: 'ConditionJoin', scalar: 0, even, odd };
      if (even < index && odd < index) {
        yield { kind: 'Condition', scalar: 0, even, odd };
      }
    }
    yield { kind: 'Root', link: 0, otherwise: even };
  }
  yield { kind: 'LinkedScalar', link: 0, scalar: 0 };
  yield { kind: 'Pointer' };
  yield { kind: 'LinkedPointer', link: 0 };
}

function* graphs(count: number): Generator<Graph> {
  const choose = function* (
    chosen: ReadonlyArray<Selection>,
  ): Generator<ReadonlyArray<Selection>> {
    if (chosen.length === count) {
      yield chosen;
      return;
    }
    for (const selection of selections(chosen.length, count)) {
      yield* choose([...chosen, selection]);
    }
  };
  for (const chosen of choose([])) {
    yield { recordCount: 2, scalarCount: 1, linkCount: 1, selections: chosen };
  }
}

/** The writes that a node of `graph` can notice. */
function writes(graph: Graph): ReadonlyArray<Write> {
  const nodes = RECORDS.flatMap((record) =>
    graph.selections.map((_, selection) => ({ record, selection })),
  );
  return [
    ...RECORDS.map(
      (record): Write => ({ kind: 'WriteScalar', record, scalar: 0, value: 1 }),
    ),
    ...RECORDS.flatMap((record) =>
      [null, 1 - record].map(
        (target): Write => ({ kind: 'WriteLink', record, link: 0, target }),
      ),
    ),
    ...(graph.selections.some(
      ({ kind }) => kind === 'Pointer' || kind === 'LinkedPointer',
    )
      ? [
          { kind: 'Scalar' as const, record: 1, scalar: 0 },
          ...nodes.map((node) => ({ kind: 'Node' as const, ...node })),
        ].map((target): Write => ({ kind: 'WritePointer', record: 0, target }))
      : []),
  ];
}

function* retains(graph: Graph): Generator<ReadonlyArray<Operation>> {
  const first = { record: 0, selection: graph.selections.length - 1 };
  for (const onChangeReads of [[], undefined]) {
    const retain: Operation = { kind: 'Retain', node: first, onChangeReads };
    yield [retain];
    for (const record of RECORDS) {
      for (const selection of graph.selections.keys()) {
        for (const other of [[], undefined]) {
          const node = { record, selection };
          yield [{ kind: 'Retain', node, onChangeReads: other }, retain];
        }
      }
    }
  }
}

function* cases(graph: Graph): Generator<Case> {
  const changes = writes(graph);
  const cycles = new Map<string, boolean>();
  const isCyclic = (done: ReadonlyArray<Write>): boolean => {
    const key = JSON.stringify(done);
    const known = cycles.get(key) ?? hasCycle(graph, done);
    cycles.set(key, known);
    return known;
  };
  const links = [
    [],
    ...RECORDS.map(
      (record): ReadonlyArray<Write> => [
        { kind: 'WriteLink', record, link: 0, target: 1 - record },
      ],
    ),
  ];
  for (const start of links) {
    if (isCyclic(start)) {
      continue;
    }
    for (const first of changes) {
      for (const second of changes) {
        if (first === second || isCyclic([...start, first, second])) {
          continue;
        }
        const updates: Array<ReadonlyArray<Operation>> = [
          [{ kind: 'Batch', items: [first, second] }],
        ];
        if (!isCyclic([...start, first])) {
          updates.push([first, second]);
        }
        for (const update of updates) {
          for (const retained of retains(graph)) {
            yield {
              graph,
              cleanup: 'OnRequest',
              operations: [...start, ...retained, ...update],
            };
          }
        }
      }
    }
  }
}

async function loadEngine(): Promise<Api> {
  vi.resetModules();
  const engine: unknown = await import('../src/index');
  return engine as Api;
}

test('every small graph agrees with a direct evaluation', async () => {
  let api = await loadEngine();
  let leftovers: Array<Leftover> = [];
  const failures = new Map<string, string>();
  const counts: Record<Outcome['kind'] | 'Graphs', number> = {
    Graphs: 0,
    Passed: 0,
    CycleReported: 0,
    Failed: 0,
  };
  for (let count = 1; count <= MAXIMUM_SELECTIONS; count += 1) {
    for (const graph of graphs(count)) {
      counts.Graphs += 1;
      for (const testCase of cases(graph)) {
        const outcome = runCase(api, testCase);
        counts[outcome.kind] += 1;
        if (outcome.kind === 'Passed') {
          leftovers.push(outcome.leftover);
          if (leftovers.length === CASES_PER_COLLECTION) {
            expect(await countReachable(leftovers)).toBe(0);
            leftovers = [];
          }
          continue;
        }
        api = await loadEngine();
        if (outcome.kind === 'Failed') {
          // The first case of each kind of failure is among the smallest.
          const kind = outcome.message.replace(/\d+|\[.*\]/g, '#');
          if (!failures.has(kind)) {
            failures.set(
              kind,
              `${outcome.message}\n${JSON.stringify(testCase)}`,
            );
          }
        }
      }
      if (failures.size > 0) {
        expect.fail([...failures.values()].join('\n\n'));
      }
    }
  }
  expect(await countReachable(leftovers)).toBe(0);
  console.log(JSON.stringify(counts));
});
