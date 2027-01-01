import { applyDirectly, mapCell } from '@isograph/runtime';
import { cellOf, type GraphQLField, type Input } from './cellOf';
import { mapAsyncResult } from './mapAsyncResult';
import type { Convert } from './store';

/** The function of each field that is not a list of objects. */
export const readField =
  <T>(field: GraphQLField, convert: Convert<T>) =>
  ({ self, parameters }: Input) =>
    applyDirectly(
      mapCell(
        cellOf(parameters.graphqlStore, field, self, parameters),
        (value) => mapAsyncResult(value, convert),
      ),
    );
