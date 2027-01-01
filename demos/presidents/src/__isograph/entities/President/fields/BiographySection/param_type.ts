import type { ReadonlyCell } from '@isograph/runtime';
import type {
  President__Biography__opaque,
  President__Biography__read,
} from '../../../../entities/President/fields/Biography/output_type';
import type { Async, PresidentId, Result } from '../../../../types';

export type President__BiographySection__param = {
  readonly data: ReadonlyCell<{
    /** The code of the panel is loaded when the field is constructed. */
    readonly Biography: ReturnType<
      typeof President__Biography__read<
        Async<Result<President__Biography__opaque>>
      >
    >;
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
