import type { nominal } from '@isograph/runtime';
import type {
  President as President__entity,
  Root as Root__entity,
} from '../data-layer/entities';

export type Name = string & {
  readonly [nominal]: readonly ['Name'];
};
export type Neighbor = {
  readonly kind: 'Neighbor.Predecessor';
  readonly value: null;
} | {
  readonly kind: 'Neighbor.Successor';
  readonly value: null;
};
export type Never = {
  readonly kind: 'Never';
  readonly value: never;
};
export type Option<T> =
  & ({
    readonly kind: 'Option.None';
    readonly value: null;
  } | {
    readonly kind: 'Option.Some';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Option', (value: T) => T];
  };
export type President = typeof President__entity;
export type Result<$T, E> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: E;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $T) => $T, (value: E) => E];
  };
export type Root = typeof Root__entity;
export type Term = {
  readonly end: number;
  readonly start: number;
} & {
  readonly [nominal]: readonly ['Term'];
};
