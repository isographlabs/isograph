import type { nominal } from '@isograph/runtime';
import type { GraphQLFetch as GraphQLFetch__entity } from './plugins/graphql/fetch';
import type { GraphQLStore as GraphQLStore__entity } from './plugins/graphql/store';

export type Advertisement = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Advertisement'];
};
export type Async<T> =
  & ({
    readonly kind: 'Async.Pending';
    readonly value: null;
  } | {
    readonly kind: 'Async.Ready';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Async', (value: T) => T];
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
export type Option<$T> =
  & ({
    readonly kind: 'Option.None';
    readonly value: null;
  } | {
    readonly kind: 'Option.Some';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Option', (value: $T) => $T];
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
export type Result<$2$T, E> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: E;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $2$T;
  })
  & {
    readonly [nominal]: readonly [
      'Result',
      (value: $2$T) => $2$T,
      (value: E) => E,
    ];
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
