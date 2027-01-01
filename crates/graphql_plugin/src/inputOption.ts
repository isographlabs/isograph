import type { Option } from '../../types';
import type { ConvertInput } from './store';

export const inputOption =
  (convert: ConvertInput): ConvertInput =>
  (value) => {
    const option = value as Option<unknown>;
    return option.kind === 'Option.None' ? undefined : convert(option.value);
  };
