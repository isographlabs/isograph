import type { Query as Query__entity } from '../../../../data-layer/entities';
import type { President__Lineage__output_type } from '../../../President/fields/Lineage/output_type';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';
import type { Query__president__constructed_field } from '../../../Query/fields/president/output_type';
import type { Query__LineagePage__parameters } from './parameters_type';

export type Query__LineagePage__param = {
  readonly data: {
    readonly president: ReturnType<
      typeof Query__president__constructed_field.readerSelectionSet<unknown, {
        readonly Lineage: President__Lineage__output_type;
        readonly TabTitle: President__TabTitle__output_type;
      }>
    >;
  };
  readonly parameters: Query__LineagePage__parameters;
  readonly self: typeof Query__entity;
};
