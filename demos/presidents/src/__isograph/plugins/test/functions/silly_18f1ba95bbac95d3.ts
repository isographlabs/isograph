import { applyDirectly } from '@isograph/runtime';
import { text } from '../text';

export const silly = () => applyDirectly(text);

export const sillyPet = () =>
  applyDirectly({
    name: 'Henry',
    mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },
    toys: { first: 'a sock', second: 'a shoe' },
  });
