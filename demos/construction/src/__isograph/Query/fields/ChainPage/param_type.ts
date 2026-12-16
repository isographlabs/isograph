import type { Query as Query__entity } from '../../../../HomePage';
import type { Query__Header__output_type } from '../../../Query/fields/Header/output_type';
import type { Query__user__constructed_field } from '../../../Query/fields/user/output_type';
import type { User__ManagerChain__output_type } from '../../../User/fields/ManagerChain/output_type';

export type Query__ChainPage__param = {
  readonly data: {
    readonly Header: Query__Header__output_type;
    readonly user: ReturnType<
      typeof Query__user__constructed_field.readerSelectionSet<unknown, {
        readonly ManagerChain: User__ManagerChain__output_type;
      }>
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
