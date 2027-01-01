import type { SillyMood, SillyName, SillyPet } from '../../../../types';

export type SillyPet__Wish__param = {
  readonly data: SillyMood<{
    /** How the pet feels. */
    readonly mood: {
      /** What the pet wants. */
      readonly wants: string;
    };
    /** What the pet is called. */
    readonly name: SillyName;
  }>;
  readonly parameters: {};
  readonly self: SillyPet;
};
