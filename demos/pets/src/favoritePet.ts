import { applyDirectly, brand } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import type { Pet } from './__isograph/types';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly(brand<Pet>({ id: 'pet-4' })));
