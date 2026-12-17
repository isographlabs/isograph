import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { President__Lineage__output_type } from '../../../President/fields/Lineage/output_type';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';
import type { Root__president__constructed_field } from '../../../Root/fields/president/output_type';
import type { Root__LineagePage__parameters } from './parameters_type';

export type Root__LineagePage__param = {
  readonly data: {
    readonly president: ReturnType<
      typeof Root__president__constructed_field.readerSelectionSet<unknown, {
        readonly Lineage: President__Lineage__output_type;
        readonly TabTitle: President__TabTitle__output_type;
      }>
    >;
  };
  readonly parameters: Root__LineagePage__parameters;
  readonly self: typeof Root__entity;
};
