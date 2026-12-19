import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { Root__presidents__constructed_field } from '../../../Root/fields/presidents/output_type';
import type { Root__presidentsLink__parameters } from './parameters_type';

export type Root__presidentsLink__param = {
  readonly data: {
    readonly presidents: ReturnType<
      typeof Root__presidents__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Root__presidentsLink__parameters;
  readonly self: typeof Root__entity;
};
