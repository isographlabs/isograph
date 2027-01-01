import { applyDirectly, createCell } from '@isograph/runtime';
import { text } from '../text';

export const silly = () => applyDirectly(text);

export const sillyPet = () =>
  applyDirectly({
    name: 'Henry',
    toys: createCell({ first: 'a sock', second: 'a shoe' }),
  });
