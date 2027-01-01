import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../types';
import { cellOf, type Input } from './cellOf';
import { constructLatest } from './constructLatest';
import { mapAsyncResult } from './mapAsyncResult';
import { mapCell } from './mapCell';
import type { Convert } from './store';

/** The function of each field that is not a list of objects. */
export const readField =
  <T>(type: string, field: string, convert: Convert<T>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: Async<Result<T>>) => ItemCleanupPair<C>,
    ) =>
      constructLatest(cellOf(type, field, input), (value) =>
        construct(mapAsyncResult(value, convert)),
      ),
    readerSelectionSet: <C, U>(
      constructed: ReadonlyCell<C>,
      read: (record: C) => U,
    ) => mapCell(constructed, read),
  });
