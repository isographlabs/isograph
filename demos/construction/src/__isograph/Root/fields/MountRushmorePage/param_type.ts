import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { Root__president__constructed_field } from '../../../Root/fields/president/output_type';

export type Root__MountRushmorePage__param = {
  readonly data: {
    readonly jefferson: ReturnType<
      typeof Root__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly lincoln: ReturnType<
      typeof Root__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly roosevelt: ReturnType<
      typeof Root__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
    readonly washington: ReturnType<
      typeof Root__president__constructed_field.readerSelectionSet<unknown, {
        readonly Card: President__Card__output_type;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: typeof Root__entity;
};
