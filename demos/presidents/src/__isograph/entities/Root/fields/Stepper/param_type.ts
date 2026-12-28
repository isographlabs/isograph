import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__neighbor__read } from '../../../../entities/Root/fields/neighbor/output_type';
import type { TermId } from '../../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__TermId = {
  readonly Some: {
    readonly id: TermId;
  } | null;
};
export type Root__Stepper__param = {
  readonly data: ReadonlyCell<{
    readonly next: ReturnType<typeof Root__neighbor__read<Type0__TermId>>;
    readonly previous: ReturnType<typeof Root__neighbor__read<Type0__TermId>>;
  }>;
  readonly parameters: Root__Stepper__parameters;
  readonly self: null;
};
