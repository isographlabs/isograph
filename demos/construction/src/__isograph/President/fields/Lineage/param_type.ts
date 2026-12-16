import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__predecessor__constructed_field } from '../../../President/fields/predecessor/output_type';
import type { President__Lineage__output_type } from './output_type';

export type President__Lineage__param = {
  readonly data: {
    readonly Card: President__Card__output_type;
    readonly predecessor: ReturnType<
      typeof President__predecessor__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly Lineage: President__Lineage__output_type;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
