import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__predecessor__read } from '../../../President/fields/predecessor/output_type';
import type { President } from '../../../types';
import type { President__Lineage__output_type } from './output_type';

export type President__Lineage__param = {
  readonly data: {
    readonly Card: President__Card__output_type;
    readonly predecessor: ReturnType<
      typeof President__predecessor__read<{
        readonly Some: {
          readonly Lineage: President__Lineage__output_type;
        } | null;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
