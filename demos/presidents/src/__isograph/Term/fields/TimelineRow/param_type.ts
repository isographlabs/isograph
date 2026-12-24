import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__facts__output_type } from '../../../President/fields/facts/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Term__number__read } from '../../../Term/fields/number/output_type';
import type { Term__president__read } from '../../../Term/fields/president/output_type';
import type { Term, TermNumber } from '../../../types';

export type Term__TimelineRow__param = {
  readonly data: {
    readonly Card: Term__Card__output_type;
    readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
    readonly president: ReturnType<
      typeof Term__president__read<{
        readonly facts: President__facts__output_type;
        readonly loadFacts: () => ItemCleanupPair<
          President__facts__output_type
        >;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: Term;
};
