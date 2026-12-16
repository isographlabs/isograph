import type { Query as Query__entity } from '../../../../HomePage';
import type { President__PredecessorChain__output_type } from '../../../President/fields/PredecessorChain/output_type';
import type { Query__Header__output_type } from '../../../Query/fields/Header/output_type';
import type { Query__featuredPresident__constructed_field } from '../../../Query/fields/featuredPresident/output_type';

export type Query__ChainPage__param = {
  readonly data: {
    readonly Header: Query__Header__output_type;
    readonly featuredPresident: ReturnType<
      typeof Query__featuredPresident__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly PredecessorChain: President__PredecessorChain__output_type;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
