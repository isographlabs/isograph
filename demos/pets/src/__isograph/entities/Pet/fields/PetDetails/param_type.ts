import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';

export type Pet__PetDetails__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<{
        /** It's probably something from David Foster Wallace or Dostoevsky, keep up. */
        readonly favoritePhrase: Async<Option<string>>;
        /** What you call the pet when you're very happy */
        readonly nicknames: ReadonlyArray<string>;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: string;
};
