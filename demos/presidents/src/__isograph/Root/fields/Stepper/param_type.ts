import type { Option__asSome$President__read } from '../../../Option/fields/asSome$President/output_type';
import type { President__number__no_selection_set } from '../../../President/fields/number/output_type';
import type { Root__neighbor__read } from '../../../Root/fields/neighbor/output_type';
import type { Root } from '../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__President = {
  readonly asSome: ReturnType<
    typeof Option__asSome$President__read<{
      readonly number: ReturnType<typeof President__number__no_selection_set>;
    }>
  >;
};
export type Root__Stepper__param = {
  readonly data: {
    readonly next: ReturnType<typeof Root__neighbor__read<Type0__President>>;
    readonly previous: ReturnType<
      typeof Root__neighbor__read<Type0__President>
    >;
  };
  readonly parameters: Root__Stepper__parameters;
  readonly self: Root;
};
