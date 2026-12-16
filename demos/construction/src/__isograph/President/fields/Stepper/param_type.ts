import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { President__predecessor__constructed_field } from '../../../President/fields/predecessor/output_type';
import type { President__successor__constructed_field } from '../../../President/fields/successor/output_type';

export type President__Stepper__param = {
  readonly data: {
    readonly next: ReturnType<
      typeof President__successor__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly number: ReturnType<
            typeof President__number__constructed_field.noSelectionSet
          >;
        }
      >
    >;
    readonly previous: ReturnType<
      typeof President__predecessor__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly number: ReturnType<
            typeof President__number__constructed_field.noSelectionSet
          >;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
