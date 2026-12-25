import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__neighbor__read } from '../../../../entities/Root/fields/neighbor/output_type';
import type { Term__number__read } from '../../../../entities/Term/fields/number/output_type';
import type { TermNumber } from '../../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__TermNumber = {
  readonly Some: {
    readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
  } | null;
};
export type Root__Stepper__param = {
  readonly data: ReadonlyCell<{
    readonly next: ReturnType<typeof Root__neighbor__read<Type0__TermNumber>>;
    readonly previous: ReturnType<
      typeof Root__neighbor__read<Type0__TermNumber>
    >;
  }>;
  readonly parameters: Root__Stepper__parameters;
  readonly self: null;
};
