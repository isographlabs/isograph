import type { SillyPet } from '../../types';

export const shout = ({ self }: { readonly self: SillyPet }) =>
  `${self.name.toUpperCase()}!`;
