import type { Option } from '../../types';
import type { Convert } from './store';

export const outputOption =
  <T>(convert: Convert<T>): Convert<Option<T>> =>
  (value) =>
    (value == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: convert(value) }) as Option<T>;
