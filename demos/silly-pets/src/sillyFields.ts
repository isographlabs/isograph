import { applyDirectly, brand } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import type { SillyFood, SillyMood } from './__isograph/types';

export const greeting = iso(`
  field SillyPet.greeting
`)(({ self }) => `Hello, ${self.name}.`);

export const mood = iso(`
  field SillyPet.mood to SillyMood<SillyFood> @description("How the pet feels.")
`)(() =>
  applyDirectly(
    brand<SillyMood<SillyFood>>({
      kind: 'SillyMood.Hungry',
      value: brand<SillyFood>({ wants: 'a bone' }),
    }),
  ),
);

export const uppercase = iso(`
  field String.uppercase to String
`)(({ self }) => applyDirectly(self.toUpperCase()));
