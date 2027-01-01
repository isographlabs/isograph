import type {
  InfalliblePromise,
  ReadonlyCell,
  nominal,
} from '@isograph/runtime';
import type { Voice as Voice__entity } from './plugins/test/voice';

export type Async<T> =
  & ({
    readonly kind: 'Async.Pending';
    readonly value: InfalliblePromise<null>;
  } | {
    readonly kind: 'Async.Ready';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Async', (value: T) => T];
  };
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
export type Result<$2$T> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: null;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $2$T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $2$T) => $2$T];
  };
export type SillyFood = {
  /** What the pet wants. */
  readonly wants: string;
} & {
  readonly [nominal]: readonly ['SillyFood'];
};
export type SillyMood<$3$T> =
  & ({
    readonly kind: 'SillyMood.Happy';
    readonly value: null;
  } | {
    readonly kind: 'SillyMood.Hungry';
    readonly value: $3$T;
  })
  & {
    readonly [nominal]: readonly ['SillyMood', (value: $3$T) => $3$T];
  };
export type SillyName = string & {
  readonly [nominal]: readonly ['SillyName'];
};
export type SillyPair<$4$T> = {
  /** One of them. */
  readonly first: $4$T;
  /** The other one. */
  readonly second: $4$T;
} & {
  readonly [nominal]: readonly ['SillyPair', (value: $4$T) => $4$T];
};
export type SillyPet = {
  /** What the pet is called. */
  readonly name: SillyName;
  /** What the pet hides. */
  readonly toys: ReadonlyCell<SillyPair<string>>;
} & {
  readonly [nominal]: readonly ['SillyPet'];
};
export type SourcePosition = {
  readonly column: number;
  readonly line: number;
} & {
  readonly [nominal]: readonly ['SourcePosition'];
};
export type Voice = Voice__entity;
