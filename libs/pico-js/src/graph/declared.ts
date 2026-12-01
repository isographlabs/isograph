import { DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY } from '../state';
import { linkSourceEdge, moveBeforeBeyondStop, type SourceEdge } from './edges';
import {
  createDerivedNode as createNode,
  type CallingNode,
  type DerivedNode,
  type MutableDerivedNode,
  type MutableSourceNode,
  type SourceDependency,
} from './nodes';
import { pull, readDerived, readSource } from './pull';

type Dependency = SourceDependency | DerivedNode<unknown>;
type Dependencies = ReadonlyArray<Dependency>;
type ValueOf<T> = T extends SourceDependency
  ? T['value']
  : T extends DerivedNode<infer TValue>
    ? TValue
    : never;

export type DependencyValues<T extends Dependencies> = {
  readonly [K in keyof T]: ValueOf<T[K]>;
};
export type ReadDeclared<T extends Dependencies> = <N extends T[number]>(
  node: N,
) => ValueOf<N>;

type Inputs<R extends Dependencies, M extends Dependencies> = {
  readonly reads?: R;
  readonly mayRead?: M;
};
type Compute<R extends Dependencies, M extends Dependencies, T> = (
  values: DependencyValues<R>,
  read: ReadDeclared<M>,
  previous: NoInfer<T> | undefined,
) => T;
type InlineCompute<T> = (node: CallingNode, previous: T | undefined) => T;

function isSource(node: Dependency): node is MutableSourceNode<unknown> {
  return 'dependentsStatus' in node;
}

function readInput(calling: CallingNode, dependency: Dependency): unknown {
  return isSource(dependency)
    ? readSource(calling, dependency)
    : readDerived(calling, dependency as DerivedNode<unknown>);
}

function collectSources(
  node: MutableDerivedNode<unknown>,
  sources: ReadonlyArray<MutableSourceNode<unknown>>,
): ReadonlyArray<unknown> {
  const values: unknown[] = [];
  let edge = node.firstSourceDependency;
  if (edge === undefined) {
    let last: SourceEdge | undefined;
    for (const source of sources) {
      const added: SourceEdge = {
        dependency: source,
        dependent: node,
        nextDependency: undefined,
        previousDependent: undefined,
        nextDependent: undefined,
      };
      linkSourceEdge(added);
      if (last === undefined) node.firstSourceDependency = added;
      else last.nextDependency = added;
      last = added;
      source.dependentsStatus = DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
      values.push(source.value);
    }
    node.lastSourceDependency = last;
  } else {
    // Fixed edges survive each recomputation. Disposal removes them all.
    do {
      const source = edge.dependency as MutableSourceNode<unknown>;
      source.dependentsStatus = DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
      values.push(source.value);
      node.lastSourceDependency = edge;
      edge = edge.nextDependency;
    } while (edge !== undefined);
  }
  return values;
}

export function createDerivedNode<T>(compute: InlineCompute<T>): DerivedNode<T>;
export function createDerivedNode<
  T,
  const R extends Dependencies = readonly [],
  const M extends Dependencies = readonly [],
>(inputs: Inputs<R, M>, compute: Compute<R, M, T>): DerivedNode<T>;
export function createDerivedNode<
  T,
  R extends Dependencies,
  M extends Dependencies,
>(
  ...args: [InlineCompute<T>] | [Inputs<R, M>, Compute<R, M, T>]
): DerivedNode<T> {
  if (args.length === 1) return createNode(args[0]);
  const [inputs, compute] = args;
  const reads: Dependencies = inputs.reads ?? [];
  const mayRead: Dependencies = inputs.mayRead ?? [];
  const single = reads.length === 1 ? reads[0] : undefined;
  let collect: (caller: MutableDerivedNode<unknown>) => ReadonlyArray<unknown>;
  if (single !== undefined && isSource(single)) {
    collect = (caller) => {
      if (caller.firstSourceDependency === undefined)
        return [readSource(caller, single)];
      single.dependentsStatus = DEPENDENTS_NOT_NECESSARILY_ALL_DIRTY;
      caller.lastSourceDependency = caller.firstSourceDependency;
      return [single.value];
    };
  } else if (single !== undefined) {
    const input = single as MutableDerivedNode<unknown>;
    collect = (caller) => {
      const edge = caller.firstDerivedDependency;
      if (edge === undefined) return [readDerived(caller, input)];
      const value = pull(input);
      if (input.beyondStop !== undefined) moveBeforeBeyondStop(edge);
      caller.lastDerivedDependency = edge;
      return [value];
    };
  } else if (mayRead.length === 0 && reads.every(isSource)) {
    collect = (caller) => collectSources(caller, reads);
  } else {
    collect = (caller) => reads.map((input) => readInput(caller, input));
  }
  const read: ReadDeclared<M> = (input) =>
    readInput(node as MutableDerivedNode<T>, input) as ValueOf<typeof input>;
  const node: DerivedNode<T> = createNode<T>((caller, previous) => {
    // The collector fills one slot for each declared input in tuple order.
    const values = collect(caller as MutableDerivedNode<unknown>);
    return compute(values as DependencyValues<R>, read, previous);
  });
  return node;
}
