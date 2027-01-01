import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__checkIns__read } from '../../../../entities/Pet/fields/checkIns/output_type';
import type { Async, CheckIn, Option, Result } from '../../../../types';

export type Pet__PetDetails__param = {
  readonly data: {
    /** Even pets use social media, mmkay. The newest check-in is first. */
    readonly checkIns: ReturnType<typeof Pet__checkIns__read<CheckIn>>;
    readonly details: ReadonlyCell<
      Result<
        Async<{
          /** It's probably something from David Foster Wallace or Dostoevsky, keep up. */
          readonly favoritePhrase: Async<Option<string>>;
          /** What you call the pet when you're very happy */
          readonly nicknames: ReadonlyArray<string>;
        }>
      >
    >;
  };
  readonly parameters: {};
  readonly self: string;
};
