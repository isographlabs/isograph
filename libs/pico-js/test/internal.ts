import type {
  CallingNode,
  DerivedNode,
  MutableDerivedNode,
  MutableRetain,
  MutableSourceNode,
  Retain,
  SourceNode,
} from '../src/graph/nodes';

export function internal<TValue>(
  node: DerivedNode<TValue>,
): MutableDerivedNode<TValue>;
export function internal<TValue>(
  node: SourceNode<TValue>,
): MutableSourceNode<TValue>;
export function internal<TValue>(
  node: DerivedNode<unknown> | SourceNode<TValue>,
): MutableDerivedNode<unknown> | MutableSourceNode<TValue>;
export function internal<TValue>(retain: Retain<TValue>): MutableRetain<TValue>;
export function internal(callingNode: CallingNode): MutableDerivedNode<unknown>;
export function internal(node: unknown): unknown {
  return node;
}
