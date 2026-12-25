export type AnyNode = object;
export type AnyRetain = object;

/** The part of the public API that builds and reads a graph, without types. */
export type GraphApi = {
  readonly createSourceNode: (value: unknown) => AnyNode;
  readonly createDerivedNode: (
    reads: ReadonlyArray<AnyNode>,
    compute: (values: ReadonlyArray<unknown>, previous: unknown) => unknown,
  ) => AnyNode;
  readonly createJoinNode: (link: AnyNode) => AnyNode;
  readonly writeSource: (source: AnyNode, value: unknown) => void;
  readonly readDerivedNode: (node: AnyNode) => unknown;
};

export type Api = GraphApi & {
  readonly startWriteBatch: () => void;
  readonly endWriteBatch: () => void;
  readonly retainDerivedNode: (
    node: AnyNode,
    onChange?: (value: unknown) => void,
  ) => AnyRetain;
  readonly releaseRetain: (retain: AnyRetain) => void;
  readonly disposeNext: () => boolean;
  readonly disposeAll: () => void;
  readonly scheduler: { schedule: () => void };
};

/** The value of a node depends on the node itself. */
export class CycleError extends Error {}

/** Equality of content. The values are primitives and arrays of values. */
export function sameContent(left: unknown, right: unknown): boolean {
  if (Array.isArray(left) && Array.isArray(right)) {
    return (
      left.length === right.length &&
      left.every((item, index) => sameContent(item, right[index]))
    );
  }
  return left === right;
}

class ReferenceSource {
  value: unknown;

  constructor(value: unknown) {
    this.value = value;
  }
}

class ReferenceDerived {
  readonly evaluate: () => unknown;

  constructor(evaluate: () => unknown) {
    this.evaluate = evaluate;
  }
}

/**
 * The graph without marking, heights, edges or cleanup. A write forgets every
 * value, so each value is computed from the sources as they are.
 */
export function createReference(): GraphApi {
  const values = new Map<ReferenceDerived, unknown>();
  const running = new Set<ReferenceDerived>();

  const read = (node: AnyNode): unknown => {
    if (node instanceof ReferenceSource) {
      return node.value;
    }
    const derived = node as ReferenceDerived;
    if (values.has(derived)) {
      return values.get(derived);
    }
    if (running.has(derived)) {
      throw new CycleError();
    }
    running.add(derived);
    try {
      const value = derived.evaluate();
      values.set(derived, value);
      return value;
    } finally {
      running.delete(derived);
    }
  };

  return {
    createSourceNode: (value) => new ReferenceSource(value),
    createDerivedNode: (reads, compute) =>
      new ReferenceDerived(() => compute(reads.map(read), undefined)),
    createJoinNode: (link) =>
      new ReferenceDerived(() => read(read(link) as AnyNode)),
    writeSource: (source, value) => {
      (source as ReferenceSource).value = value;
      values.clear();
    },
    readDerivedNode: read,
  };
}
