import type {
  DerivedNode,
  GraphNode,
  Retain,
  SourceNode,
  ValuesOf,
} from './types';

export type AnyNode = MutableSourceNode | MutableDerivedNode;

export type MutableSourceNode = SourceNode<unknown> & {
  readonly kind: 'Source';
  value: unknown;
  firstDependent: Edge | undefined;
};

export type MutableDerivedNode = ComputedNode | JoinNode;

export type ComputedNode = DerivedNode<unknown> &
  DerivedNodeState & {
    readonly kind: 'Computed';
    /** One edge for each read, in the order of `reads`. */
    readonly edges: ReadonlyArray<Edge>;
    readonly compute: Compute;
  };

export type JoinNode = DerivedNode<unknown> &
  DerivedNodeState & {
    readonly kind: 'Join';
    /** The edge to the link, then the edge to the target of the last run. */
    readonly edges: Array<Edge>;
  };

type DerivedNodeState = {
  value: unknown;
  firstDependent: Edge | undefined;
  status: Status;
  /** Greater than the height of each linked dependency. A source has none. */
  height: number;
  /**
   * The retains with an `onChange`, plus the reads and the links that necessary
   * nodes have here. The node is necessary while this is positive.
   */
  necessaryCount: number;
  firstRetain: MutableRetain | undefined;
  /** The next node in the same list of the update queue. */
  nextQueued: MutableDerivedNode | undefined;
};

export type Status =
  /** The node holds no value, and its edges are in no list of dependents. */
  | 'Uncomputed'
  /** A dependency changed. */
  | 'Dirty'
  /** Something below a dependency changed. */
  | 'MaybeDirty'
  /** A join that is reading its link and its target. */
  | 'Following'
  | 'Clean';

export type Edge = {
  dependency: AnyNode;
  readonly dependent: MutableDerivedNode;
  previousDependent: Edge | undefined;
  nextDependent: Edge | undefined;
};

type Compute = (values: ReadonlyArray<unknown>, previous: unknown) => unknown;

export type MutableRetain = Retain<unknown> & {
  readonly node: MutableDerivedNode;
  readonly onChange: ((value: unknown) => void) | undefined;
  status: 'Held' | 'Released';
  previousRetain: MutableRetain | undefined;
  nextRetain: MutableRetain | undefined;
};

export function createSourceNode<TValue>(value: TValue): SourceNode<TValue> {
  const fields: Omit<MutableSourceNode, keyof SourceNode<unknown>> = {
    kind: 'Source',
    value,
    firstDependent: undefined,
  };
  return fields as MutableSourceNode as SourceNode<TValue>;
}

/**
 * Creates a node whose value is `compute(values, previous)`, where `values`
 * holds the values of `reads` in the same order, and `previous` is the value
 * that the node held before.
 *
 * Contract: `compute` is synchronous, does not throw, and depends on nothing
 * else. It may create nodes. It calls nothing else in Pico.
 */
export function createDerivedNode<
  TValue,
  const TReads extends ReadonlyArray<GraphNode<unknown>>,
>(
  reads: TReads,
  compute: (values: ValuesOf<TReads>, previous: TValue | undefined) => TValue,
): DerivedNode<TValue> {
  const edges: Array<Edge> = [];
  const fields: Omit<ComputedNode, keyof DerivedNode<unknown>> = {
    kind: 'Computed',
    value: undefined,
    firstDependent: undefined,
    status: 'Uncomputed',
    height: 0,
    necessaryCount: 0,
    firstRetain: undefined,
    nextQueued: undefined,
    edges,
    compute: compute as Compute,
  };
  const node = fields as ComputedNode;
  for (const read of reads) {
    edges.push(createEdge(read as AnyNode, node));
  }
  return node as DerivedNode<TValue>;
}

/**
 * Creates a node that has the value of the node that `link` holds. When `link`
 * holds another node, the join has the value of that node.
 */
export function createJoinNode<TValue>(
  link: GraphNode<GraphNode<TValue>>,
): DerivedNode<TValue> {
  const edges: Array<Edge> = [];
  const fields: Omit<JoinNode, keyof DerivedNode<unknown>> = {
    kind: 'Join',
    value: undefined,
    firstDependent: undefined,
    status: 'Uncomputed',
    height: 0,
    necessaryCount: 0,
    firstRetain: undefined,
    nextQueued: undefined,
    edges,
  };
  const node = fields as JoinNode;
  edges.push(createEdge(link as AnyNode, node));
  return node as DerivedNode<TValue>;
}

export function createEdge(
  dependency: AnyNode,
  dependent: MutableDerivedNode,
): Edge {
  return {
    dependency,
    dependent,
    previousDependent: undefined,
    nextDependent: undefined,
  };
}
