import type { Query as Query__entity } from '../../../../data-layer/entities';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { Query__president__constructed_field } from '../../../Query/fields/president/output_type';

export type Query__MountRushmorePage__param = {
  readonly data: {
    readonly jefferson: ReturnType<
      typeof Query__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly lincoln: ReturnType<
      typeof Query__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly roosevelt: ReturnType<
      typeof Query__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly washington: ReturnType<
      typeof Query__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: typeof Query__entity;
};
