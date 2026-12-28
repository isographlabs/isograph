import type { ReadonlyCell } from '@isograph/runtime';
import type { PresidentId__fetch__read } from '../../../../entities/PresidentId/fields/fetch/output_type';
import type { President, PresidentRef } from '../../../../types';

export type PresidentRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      readonly fetch: ReturnType<typeof PresidentId__fetch__read<President>>;
    } | null;
  }>;
  readonly parameters: readonly [];
  readonly self: PresidentRef;
};
