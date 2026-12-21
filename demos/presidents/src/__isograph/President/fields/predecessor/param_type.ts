import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { President } from '../../../types';

export type President__predecessor__param = {
  readonly data: {
    readonly number: ReturnType<
      typeof President__number__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
