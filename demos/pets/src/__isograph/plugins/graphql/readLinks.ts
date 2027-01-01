import {
  type CleanupFn,
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../types';
import { cellOf, type Input } from './cellOf';
import { constructLatest } from './constructLatest';
import { mapAsyncResult } from './mapAsyncResult';
import { mapCell } from './mapCell';
import { outputList } from './outputList';
import type { Convert } from './store';

/** The function of a field that is a list of objects. */
export const readLinks =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
      constructLatest(
        cellOf(type, field, input),
        (value): ItemCleanupPair<Async<Result<ReadonlyArray<C>>>> => {
          let cleanup: CleanupFn = () => {};
          const constructed = mapAsyncResult(value, (ids) => {
            const [records, cleanupRecords] = joinCleanupsOfArray(
              outputList(convert)(ids).map(construct),
            );
            cleanup = cleanupRecords;
            return records;
          });
          return [constructed, cleanup];
        },
      ),
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<Async<Result<ReadonlyArray<C>>>>,
      read: (record: C) => T,
    ) =>
      mapCell(constructed, (value) =>
        mapAsyncResult(value, (records): ReadonlyArray<T> => records.map(read)),
      ),
  });
