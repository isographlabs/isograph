import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Biography__opaque } from '../../../../entities/President/fields/Biography/output_type';
import type { Async, PresidentId, Result } from '../../../../types';

export type President__BiographySection__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<{
        /** The code of the panel is loaded when the field is constructed. */
        readonly Biography: President__Biography__opaque;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: PresidentId;
};
