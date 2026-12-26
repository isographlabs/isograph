import type { nominal } from '@isograph/runtime';
import type { PresidentIds as PresidentIds__entity } from '../data-layer/fields.ts';

export type Assassination = {
  readonly assassin: Name;
} & {
  readonly [nominal]: readonly ['Assassination'];
};
export type Connection<T> = {
  readonly edges: ReadonlyArray<Edge<T>>;
  readonly pageInfo: PageInfo;
} & {
  readonly [nominal]: readonly ['Connection', (value: T) => T];
};
export type Cursor = string & {
  readonly [nominal]: readonly ['Cursor'];
};
export type Death = {
  readonly date: string;
  readonly reason: DeathReason;
  readonly successorName: Name;
} & {
  readonly [nominal]: readonly ['Death'];
};
export type DeathReason = {
  readonly kind: 'DeathReason.Assassination';
  readonly value: Assassination;
} | {
  readonly kind: 'DeathReason.Medical';
  readonly value: Medical;
};
export type Edge<$T> = {
  readonly cursor: Cursor;
  readonly node: $T;
} & {
  readonly [nominal]: readonly ['Edge', (value: $T) => $T];
};
export type Medical = {
  readonly reason: string;
} & {
  readonly [nominal]: readonly ['Medical'];
};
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
export type Option<$2$T> =
  & ({
    readonly kind: 'Option.None';
    readonly value: null;
  } | {
    readonly kind: 'Option.Some';
    readonly value: $2$T;
  })
  & {
    readonly [nominal]: readonly ['Option', (value: $2$T) => $2$T];
  };
export type PageInfo = {
  readonly endCursor: Option<Cursor>;
  readonly hasNextPage: boolean;
  readonly hasPreviousPage: boolean;
  readonly startCursor: Option<Cursor>;
} & {
  readonly [nominal]: readonly ['PageInfo'];
};
export type President = {
  readonly id: PresidentId;
  readonly name: Name;
  readonly portraitCredit: string;
  readonly portraitUrl: string;
} & {
  readonly [nominal]: readonly ['President'];
};
export type PresidentId = string & {
  readonly [nominal]: readonly ['PresidentId'];
};
export type PresidentIds = typeof PresidentIds__entity;
export type Resignation = {
  readonly effectiveDate: string;
  readonly letterUrl: string;
} & {
  readonly [nominal]: readonly ['Resignation'];
};
export type Result<$3$T, E> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: E;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $3$T;
  })
  & {
    readonly [nominal]: readonly [
      'Result',
      (value: $3$T) => $3$T,
      (value: E) => E,
    ];
  };
export type Term = {
  readonly end: Year;
  readonly number: TermNumber;
  readonly president: President;
  readonly start: Year;
  readonly termEnd: TermEnd;
} & {
  readonly [nominal]: readonly ['Term'];
};
export type TermEnd = {
  readonly kind: 'TermEnd.Completed';
  readonly value: null;
} | {
  readonly kind: 'TermEnd.DiedInOffice';
  readonly value: Death;
} | {
  readonly kind: 'TermEnd.Resigned';
  readonly value: Resignation;
};
export type TermNumber = number & {
  readonly [nominal]: readonly ['TermNumber'];
};
export type Year = number & {
  readonly [nominal]: readonly ['Year'];
};
