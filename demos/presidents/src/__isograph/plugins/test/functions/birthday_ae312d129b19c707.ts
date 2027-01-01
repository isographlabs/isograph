import { applyDirectly, brand } from '@isograph/runtime';
import type { Option } from '../../../types';

export const birthday = () =>
  applyDirectly(
    brand<Option<Date>>({ kind: 'Option.Some', value: new Date(2019, 4, 1) }),
  );
