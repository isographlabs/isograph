import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Pet__favoritePhrase__output_type } from '../../../../entities/Pet/fields/favoritePhrase/output_type';
import type { Pet__nicknames__output_type } from '../../../../entities/Pet/fields/nicknames/output_type';
import type { Pet__potentialBestFriends__read } from '../../../../entities/Pet/fields/potentialBestFriends/output_type';

export type Pet__PetDetails__param = {
  readonly data: ReadonlyCell<{
    readonly favoritePhrase: Pet__favoritePhrase__output_type;
    readonly nicknames: Pet__nicknames__output_type;
    readonly potentialBestFriends: ReturnType<
      typeof Pet__potentialBestFriends__read<{
        readonly PetCard: Pet__PetCard__output_type;
        readonly id: string;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: string;
};
