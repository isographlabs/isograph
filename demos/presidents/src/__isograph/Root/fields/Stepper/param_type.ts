import type { Root__neighbor__read } from '../../../Root/fields/neighbor/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Root } from '../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__Term = {
  readonly Some: {
    readonly number: ReturnType<typeof Term__number__no_selection_set>;
  } | null;
};
export type Root__Stepper__param = {
  readonly data: {
    readonly next: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
    readonly previous: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
  };
  readonly parameters: Root__Stepper__parameters;
  readonly self: Root;
};
