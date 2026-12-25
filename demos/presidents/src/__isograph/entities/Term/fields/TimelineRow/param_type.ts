import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { President__facts__output_type } from '../../../../entities/President/fields/facts/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Term__president__read } from '../../../../entities/Term/fields/president/output_type';
import type { Term } from '../../../../types';

export type Term__TimelineRow__param = {
  readonly data: ReadonlyCell<{
    readonly Card: Term__Card__output_type;
    readonly president: ReturnType<
      typeof Term__president__read<{
        readonly facts: President__facts__output_type;
        readonly loadFacts: (
          attempt: number,
        ) => ItemCleanupPair<President__facts__output_type>;
      }>
    >;
  }>;
  readonly parameters: readonly [];
  readonly self: Term;
};
