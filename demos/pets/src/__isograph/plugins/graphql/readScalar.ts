import { cellOf, type Input } from './cellOf';
import { mapCell } from './mapCell';
import type { Convert } from './store';

/** The function of a field that contains no object. */
export const readScalar =
  <T>(type: string, field: string, convert: Convert<T>) =>
  (input: Input) =>
    mapCell(cellOf(type, field, input), convert);
