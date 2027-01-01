import type { ConvertInput } from './store';

export const inputList =
  (convert: ConvertInput): ConvertInput =>
  (value) =>
    (value as ReadonlyArray<unknown>).map((item) => convert(item) ?? null);
