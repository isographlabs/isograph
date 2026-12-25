import type { ReadonlyCell } from '@isograph/runtime';
import type { President__name__read } from '../../../../entities/President/fields/name/output_type';
import type { Name, President } from '../../../../types';

export type President__TabTitle__param = {
  readonly data: ReadonlyCell<{
    readonly name: ReturnType<typeof President__name__read<Name>>;
  }>;
  readonly parameters: readonly [];
  readonly self: President;
};
