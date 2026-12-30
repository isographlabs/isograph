import { applyDirectly } from '@isograph/runtime';

export const sillyPet = () =>
  applyDirectly({
    name: 'Rex',
    mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },
  });
