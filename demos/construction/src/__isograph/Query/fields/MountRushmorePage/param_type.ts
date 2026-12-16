import type { Query as Query__entity } from '../../../../data-layer/entities';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { Query__mountRushmore__constructed_field } from '../../../Query/fields/mountRushmore/output_type';

export type Query__MountRushmorePage__param = {
  readonly data: {
    readonly mountRushmore: ReturnType<
      typeof Query__mountRushmore__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly Card: President__Card__output_type;
          readonly number: ReturnType<
            typeof President__number__constructed_field.noSelectionSet
          >;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
