import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';

export type President__predecessor__param = {
  readonly data: {
    readonly number: ReturnType<
      typeof President__number__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
