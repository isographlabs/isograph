import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../../../types';

export type Pet__PetCard__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<{
        /** It's just a number. */
        readonly age: number;
        readonly id: string;
        /** What do you call the pet when you're happy? */
        readonly name: string;
        /** If your pet was a superhero */
        readonly tagline: string;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: string;
};
