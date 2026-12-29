import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Term__predecessor__read } from '../../../../entities/Term/fields/predecessor/output_type';
import type { TermId } from '../../../../types';
import type { Term__Lineage__output_type } from './output_type';

export type Term__Lineage__param = {
  readonly data: ReadonlyCell<{
    /** Selecting the portrait opens that president’s gallery. */
    readonly Card: Term__Card__output_type;
    /** Washington has no predecessor, so the lookup returns None. */
    readonly predecessor: ReturnType<
      typeof Term__predecessor__read<{
        readonly Some: {
          /** Each card loads its predecessor, one at a time, back to Washington. */
          readonly Lineage: Term__Lineage__output_type;
        } | null;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: TermId;
};
