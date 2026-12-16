import type { President as President__entity } from '../../../../HomePage';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';
import type { President__predecessor__constructed_field } from '../../../President/fields/predecessor/output_type';
import type { President__PredecessorChain__output_type } from './output_type';

export type President__PredecessorChain__param = {
  readonly data: {
    readonly name: ReturnType<
      typeof President__name__constructed_field.noSelectionSet
    >;
    readonly predecessor: ReturnType<
      typeof President__predecessor__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly PredecessorChain: President__PredecessorChain__output_type;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
