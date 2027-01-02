import type { ItemCleanupPair } from '@isograph/disposable-types';
import { mapCell, type ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../types';
import { cellOf, type GraphQLField, type Input } from './cellOf';
import { mapAsyncResult } from './mapAsyncResult';
import type { Convert } from './store';

export const readField =
  <R>(field: GraphQLField, convert: Convert<R>) =>
  ({
    self,
    parameters,
  }: Input): ItemCleanupPair<ReadonlyCell<Async<Result<R>>>> => {
    const [stored, cleanup] = cellOf(
      parameters.graphqlStore,
      field,
      self,
      parameters,
    );
    return [
      mapCell(stored, (value) => mapAsyncResult(value, convert)),
      cleanup,
    ];
  };
