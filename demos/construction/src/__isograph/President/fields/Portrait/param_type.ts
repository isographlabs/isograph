import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';
import type { President__portraitCredit__constructed_field } from '../../../President/fields/portraitCredit/output_type';
import type { President__portraitUrl__constructed_field } from '../../../President/fields/portraitUrl/output_type';

export type President__Portrait__param = {
  readonly data: {
    readonly name: ReturnType<
      typeof President__name__constructed_field.noSelectionSet
    >;
    readonly portraitCredit: ReturnType<
      typeof President__portraitCredit__constructed_field.noSelectionSet
    >;
    readonly portraitUrl: ReturnType<
      typeof President__portraitUrl__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
