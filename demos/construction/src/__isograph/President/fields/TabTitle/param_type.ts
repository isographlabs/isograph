import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';

export type President__TabTitle__param = {
  readonly data: {
    readonly name: ReturnType<
      typeof President__name__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
