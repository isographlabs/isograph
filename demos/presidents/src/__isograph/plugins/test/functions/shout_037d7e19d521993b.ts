import type { SillyPet, Voice } from '../../../types';

type Input = {
  readonly self: SillyPet;
  readonly parameters: { readonly voice: Voice };
};

export const shout = ({ self, parameters: { voice } }: Input) =>
  voice(self.name);
