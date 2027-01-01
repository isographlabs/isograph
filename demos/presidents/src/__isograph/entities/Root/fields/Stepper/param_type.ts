import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__neighbor__read } from '../../../../entities/Root/fields/neighbor/output_type';
import type { TermId } from '../../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2__TermId = {
  readonly kind: 'Async.Ready';
  readonly value: {
    readonly kind: 'Result.Err';
    readonly value: Type0__Record;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: {
      readonly kind: 'Option.None';
      readonly value: Type0__Record;
    } | {
      readonly kind: 'Option.Some';
      readonly value: {
        /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
        readonly id: TermId;
      };
    };
  };
};
export type Root__Stepper__param = {
  readonly data: ReadonlyCell<{
    /** The demo returns None before Washington and after Nixon. */
    readonly next: ReturnType<
      typeof Root__neighbor__read<Type1 | Type2__TermId>
    >;
    /** The demo returns None before Washington and after Nixon. */
    readonly previous: ReturnType<
      typeof Root__neighbor__read<Type1 | Type2__TermId>
    >;
  }>;
  readonly parameters: Root__Stepper__parameters;
  readonly self: null;
};
