import type { ReadonlyCell } from '@isograph/runtime';
import type { PresidentId__fetch__read } from '../../../../entities/PresidentId/fields/fetch/output_type';
import type { President, PresidentRef } from '../../../../types';

export type PresidentRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      /** One request returns the president and his terms. */
      readonly fetch: ReturnType<typeof PresidentId__fetch__read<President>>;
    } | null;
  }>;
  readonly parameters: {};
  readonly self: PresidentRef;
};
