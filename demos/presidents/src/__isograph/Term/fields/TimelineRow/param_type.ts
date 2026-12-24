import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__birthplace__output_type } from '../../../President/fields/birthplace/output_type';
import type { President__funFact__output_type } from '../../../President/fields/funFact/output_type';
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
        readonly birthplace: President__birthplace__output_type;
        readonly funFact: President__funFact__output_type;
        readonly loadFunFact: () => ItemCleanupPair<
          President__funFact__output_type
        >;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: Term;
};
