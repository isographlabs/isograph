import type { nominal } from '@isograph/runtime';
import type { GraphQLFetch as GraphQLFetch__entity } from './plugins/graphql/fetch';
import type { GraphQLStore as GraphQLStore__entity } from './plugins/graphql/store';

export type Advertisement = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Advertisement'];
};
export type BlogPost = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlogPost'];
};
export type CheckIn = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CheckIn'];
};
export type Clinic = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Clinic'];
};
export type Comment = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Comment'];
};
export type GraphQLFetch = GraphQLFetch__entity;
export type GraphQLStore = GraphQLStore__entity;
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
export type Person = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Person'];
};
export type Pet = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Pet'];
};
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
export type SourcePosition = {
  readonly column: number;
  readonly line: number;
} & {
  readonly [nominal]: readonly ['SourcePosition'];
};
export type VetVisit = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['VetVisit'];
};
