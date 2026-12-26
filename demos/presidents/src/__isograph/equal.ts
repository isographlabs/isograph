import type { Equal } from '@isograph/runtime';
import type { Neighbor, Option } from './types';

export const equalNeighbor = (a: Neighbor, b: Neighbor): boolean =>
  a.kind === 'Neighbor.Predecessor' && b.kind === 'Neighbor.Predecessor' ||
  a.kind === 'Neighbor.Successor' && b.kind === 'Neighbor.Successor';
export const equalOption =
  <T>(equalT: Equal<T>) => (a: Option<T>, b: Option<T>): boolean =>
    a.kind === 'Option.None' && b.kind === 'Option.None' ||
    a.kind === 'Option.Some' && b.kind === 'Option.Some' &&
      equalT(a.value, b.value);
