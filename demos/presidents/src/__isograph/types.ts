import type { nominal } from '@isograph/runtime';
import type { Root as Root__entity } from '../data-layer/entities';

export type Assassination = {
  readonly assassin: Name;
} & {
  readonly [nominal]: readonly ['Assassination'];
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
  readonly kind: 'DeathReason.CerebralHemorrhage';
  readonly value: null;
} | {
  readonly kind: 'DeathReason.Gastroenteritis';
  readonly value: null;
} | {
  readonly kind: 'DeathReason.HeartAttack';
  readonly value: null;
} | {
  readonly kind: 'DeathReason.ReportedPneumonia';
  readonly value: null;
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
export type Resignation = {
  readonly effectiveDate: string;
  readonly letterUrl: string;
} & {
  readonly [nominal]: readonly ['Resignation'];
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
export type Root = typeof Root__entity;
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
