import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { Root__predecessor__constructed_field } from '../../../Root/fields/predecessor/output_type';
import type { Root__successor__constructed_field } from '../../../Root/fields/successor/output_type';
import type { Root__Stepper__parameters } from './parameters_type';

export type Root__Stepper__param = {
  readonly data: {
    readonly next: ReturnType<
      typeof Root__successor__constructed_field.readerSelectionSet<unknown, {
        readonly number: ReturnType<
          typeof President__number__constructed_field.noSelectionSet
        >;
      }>
    >;
    readonly previous: ReturnType<
      typeof Root__predecessor__constructed_field.readerSelectionSet<unknown, {
        readonly number: ReturnType<
          typeof President__number__constructed_field.noSelectionSet
        >;
      }>
    >;
  };
  readonly parameters: Root__Stepper__parameters;
  readonly self: typeof Root__entity;
};
