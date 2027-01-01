import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__favoritePhrase__read } from '../../../../entities/Pet/fields/favoritePhrase/output_type';
import type { Pet__nicknames__read } from '../../../../entities/Pet/fields/nicknames/output_type';
import type { Async, Option, Result } from '../../../../types';

export type Pet__PetDetails__param = {
  readonly data: ReadonlyCell<{
    /** It's probably something from David Foster Wallace or Dostoevsky, keep up. */
    readonly favoritePhrase: ReturnType<
      typeof Pet__favoritePhrase__read<Async<Result<Option<string>>>>
    >;
    /** What you call the pet when you're very happy */
    readonly nicknames: ReturnType<
      typeof Pet__nicknames__read<Async<Result<ReadonlyArray<string>>>>
    >;
  }>;
  readonly parameters: {};
  readonly self: string;
};
