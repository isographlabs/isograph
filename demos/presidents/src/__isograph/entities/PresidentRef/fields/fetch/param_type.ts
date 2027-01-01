import type { ReadonlyCell } from '@isograph/runtime';
import type { PresidentId__fetch__read } from '../../../../entities/PresidentId/fields/fetch/output_type';
import type { Async, President, PresidentRef, Result } from '../../../../types';

export type PresidentRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      /** One request returns the president and his terms. */
      readonly fetch: ReturnType<
        typeof PresidentId__fetch__read<Async<Result<President>>>
      >;
    } | null;
  }>;
  readonly parameters: {};
  readonly self: PresidentRef;
};
