import { applyDirectly, mapCell } from '@isograph/runtime';
import { cellOf, type Input } from './cellOf';
import { mapAsyncResult } from './mapAsyncResult';
import type { Convert } from './store';

/** The function of each field that is not a list of objects. */
export const readField =
  <T>(type: string, field: string, convert: Convert<T>) =>
  (input: Input) =>
    applyDirectly(
      mapCell(cellOf(type, field, input), (value) =>
        mapAsyncResult(value, convert),
      ),
    );
