import type { User as User__entity } from '../../../../HomePage';
import type { User__manager__constructed_field } from '../../../User/fields/manager/output_type';
import type { User__name__constructed_field } from '../../../User/fields/name/output_type';
import type { User__ManagerChain__output_type } from './output_type';

export type User__ManagerChain__param = {
  readonly data: {
    readonly manager: ReturnType<
      typeof User__manager__constructed_field.readerSelectionSet<unknown, {
        readonly ManagerChain: User__ManagerChain__output_type;
      }>
    >;
    readonly name: ReturnType<
      typeof User__name__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof User__entity;
};
