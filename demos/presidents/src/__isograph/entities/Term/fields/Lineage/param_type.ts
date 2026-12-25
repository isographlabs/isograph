import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Term__predecessor__read } from '../../../../entities/Term/fields/predecessor/output_type';
import type { TermNumber } from '../../../../types';
import type { Term__Lineage__output_type } from './output_type';

export type Term__Lineage__param = {
  readonly data: ReadonlyCell<{
    readonly Card: Term__Card__output_type;
    readonly predecessor: ReturnType<
      typeof Term__predecessor__read<{
        readonly Some: {
          readonly Lineage: Term__Lineage__output_type;
        } | null;
      }>
    >;
  }>;
  readonly parameters: readonly [];
  readonly self: TermNumber;
};
