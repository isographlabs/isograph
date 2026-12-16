import type { Presidency as Presidency__entity } from '../../../../data-layer/entities';
import type { Presidency__president__constructed_field } from '../../../Presidency/fields/president/output_type';
import type { President__Lineage__output_type } from '../../../President/fields/Lineage/output_type';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';

export type Presidency__LineagePage__param = {
  readonly data: {
    readonly president: ReturnType<
      typeof Presidency__president__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly Lineage: President__Lineage__output_type;
          readonly TabTitle: President__TabTitle__output_type;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Presidency__entity;
};
