import {
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import type { PromiseWrapper, ReadonlyCell } from '@isograph/runtime';
import { cellOf, type Input } from './cellOf';
import { constructLatest } from './constructLatest';
import { mapCell } from './mapCell';
import { outputList } from './outputList';
import type { Convert } from './store';

/** The function of a field that is a list of objects. */
export const readLinks =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
      constructLatest(cellOf(type, field, input), (ids) =>
        joinCleanupsOfArray(outputList(convert)(ids).map(construct)),
      ),
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<PromiseWrapper<ReadonlyArray<C>>>,
      read: (record: C) => T,
    ) => mapCell(constructed, (records) => records.map(read)),
  });
