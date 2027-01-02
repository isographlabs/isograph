import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { mapCell, type ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../types';
import { cellOf, type GraphQLField, type Input } from './cellOf';
import { mapAsyncResult } from './mapAsyncResult';
import type { Convert } from './store';

export const readField =
  <R>(field: GraphQLField, convert: Convert<R>) =>
  ({ self, parameters }: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: ReadonlyCell<Async<Result<R>>>) => ItemCleanupPair<C>,
    ): ItemCleanupPair<C> => {
      const stored = cellOf(parameters.graphqlStore, field, self, parameters);
      const [[, constructed], cleanup] = joinCleanups(
        stored,
        construct(
          mapCell(stored[0], (value) => mapAsyncResult(value, convert)),
        ),
      );
      return [constructed, cleanup];
    },
    readerSelectionSet: <C, T>(constructed: C, read: (constructed: C) => T) =>
      read(constructed),
  });
