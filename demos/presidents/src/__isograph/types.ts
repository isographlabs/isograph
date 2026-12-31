import type { nominal } from '@isograph/runtime';
import type { ResponseCache as ResponseCache__entity } from '../data-layer/fetchCache.ts';
import type { GraphQLFetch as GraphQLFetch__entity } from './plugins/graphql/fetch';
import type { GraphQLStore as GraphQLStore__entity } from './plugins/graphql/store';
import type { Voice as Voice__entity } from './plugins/test/voice';

export type Assassination = {
  /** The person who shot the president. */
  readonly assassin: Name;
} & {
  readonly [nominal]: readonly ['Assassination'];
};
export type Connection<T> = {
  /** The edges stay in the order of the list. */
  readonly edges: ReadonlyArray<Edge<T>>;
  readonly pageInfo: PageInfo;
} & {
  readonly [nominal]: readonly ['Connection', (value: T) => T];
};
export type Cursor = string & {
  readonly [nominal]: readonly ['Cursor'];
};
export type Death = {
  /** Garfield died on September 19, 1881. Arthur took office the next day. */
  readonly date: string;
  /** Garfield died from a gunshot wound more than two months after the shooting. */
  readonly reason: DeathReason;
  /** The vice president who took office. */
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
export type GraphQLFetch = GraphQLFetch__entity;
export type GraphQLStore = GraphQLStore__entity;
export type Medical = {
  /** Harding’s cause of death appears as “Likely a heart attack”. */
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
  /** The next page starts after this cursor. An empty page has none. */
  readonly endCursor: Option<Cursor>;
  /** False on the last page. */
  readonly hasNextPage: boolean;
  readonly hasPreviousPage: boolean;
  readonly startCursor: Option<Cursor>;
} & {
  readonly [nominal]: readonly ['PageInfo'];
};
export type President = {
  readonly id: PresidentId;
  /** The gallery and browser tab use the same name. */
  readonly name: Name;
  /** A full phrase, such as Painted by Gilbert Stuart in 1803. */
  readonly portraitCredit: string;
  /** The URL points to the WebP portrait bundled with the demo. */
  readonly portraitUrl: string;
  /** Cleveland has two, 22 and 24. Everyone else in the collection has one. */
  readonly terms: ReadonlyArray<TermRef>;
} & {
  readonly [nominal]: readonly ['President'];
};
export type PresidentId = number & {
  readonly [nominal]: readonly ['PresidentId'];
};
export type PresidentRef = {
  readonly kind: 'PresidentRef.Id';
  readonly value: PresidentId;
} | {
  readonly kind: 'PresidentRef.Record';
  readonly value: President;
};
export type Resignation = {
  /** The resignation took effect the day after Nixon announced it. */
  readonly effectiveDate: string;
  /** The National Archives hosts a scan of the signed letter. */
  readonly letterUrl: string;
} & {
  readonly [nominal]: readonly ['Resignation'];
};
export type ResponseCache = typeof ResponseCache__entity;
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
export type SillyFood = {
  readonly wants: string;
} & {
  readonly [nominal]: readonly ['SillyFood'];
};
export type SillyMood = {
  readonly kind: 'SillyMood.Happy';
  readonly value: null;
} | {
  readonly kind: 'SillyMood.Hungry';
  readonly value: SillyFood;
};
export type SillyPet = {
  readonly mood: SillyMood;
  readonly name: string;
} & {
  readonly [nominal]: readonly ['SillyPet'];
};
export type SourcePosition = {
  readonly column: number;
  readonly line: number;
} & {
  readonly [nominal]: readonly ['SourcePosition'];
};
export type Term = {
  readonly end: Year;
  /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
  readonly id: TermId;
  /** Cleveland held office as the 22nd and 24th president. */
  readonly president: PresidentRef;
  readonly start: Year;
  /** Winning reelection continues the same term in this collection. */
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
export type TermId = number & {
  readonly [nominal]: readonly ['TermId'];
};
export type TermRef = {
  readonly kind: 'TermRef.Id';
  readonly value: TermId;
} | {
  readonly kind: 'TermRef.Record';
  readonly value: Term;
};
export type VicePresident = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['VicePresident'];
};
export type Voice = Voice__entity;
export type Year = number & {
  readonly [nominal]: readonly ['Year'];
};
