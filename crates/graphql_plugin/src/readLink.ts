import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper, ReadonlyCell } from '@isograph/runtime';
import { cellOf, type Input } from './cellOf';
import { constructLatest } from './constructLatest';
import { mapCell } from './mapCell';
import type { Convert } from './store';

/** The function of a field that is one object. */
export const readLink =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
      constructLatest(cellOf(type, field, input), (id) =>
        construct(convert(id)),
      ),
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<PromiseWrapper<C>>,
      read: (record: C) => T,
    ) => mapCell(constructed, read),
  });
