import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Pet__checkIns__read } from '../../../../entities/Pet/fields/checkIns/output_type';
import type { Pet__owners__read } from '../../../../entities/Pet/fields/owners/output_type';
import type { Async, CheckIn, Option, Person, Result } from '../../../../types';

export type Pet__PetDetails__param = {
  readonly data: {
    /** Even pets use social media, mmkay. The newest check-in is first. */
    readonly checkIns: ReturnType<
      typeof Pet__checkIns__read<
        ReadonlyCell<Async<Result<ReadonlyArray<CheckIn>>>>
      >
    >;
    readonly details: ReadonlyCell<
      Result<
        Async<{
          /** It's probably something from David Foster Wallace or Dostoevsky, keep up. */
          readonly favoritePhrase: Async<Option<string>>;
          /** What you call the pet when you're very happy */
          readonly nicknames: ReadonlyArray<string>;
          /** Hold your enemies close... */
          readonly potentialBestFriends: ReadonlyArray<{
            readonly PetCard: Pet__PetCard__output_type;
            readonly id: string;
          }>;
          readonly root: {
            /** The person who uses the app */
            readonly viewer: {
              readonly id: string;
            };
          };
          /** Charisma? 100%. The value is null if nobody has measured this pet. */
          readonly stats: {
            readonly kind: 'Option.None';
            readonly value: Record<PropertyKey, never>;
          } | {
            readonly kind: 'Option.Some';
            readonly value: {
              readonly cuteness: number;
            };
          };
        }>
      >
    >;
    /**
     * The people that the pet tolerates. This is the other direction of
     * `Person.pets`.
     */
    readonly owners: ReturnType<
      typeof Pet__owners__read<
        ReadonlyCell<Async<Result<ReadonlyArray<Person>>>>
      >
    >;
  };
  readonly parameters: {};
  readonly self: string;
};
