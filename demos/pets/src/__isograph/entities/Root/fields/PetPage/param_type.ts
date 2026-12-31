import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Pet__PetDetails__output_type } from '../../../../entities/Pet/fields/PetDetails/output_type';
import type { Root__pet__read } from '../../../../entities/Root/fields/pet/output_type';
import type { Root__PetPage__parameters } from './parameters_type';

export type Root__PetPage__param = {
  readonly data: ReadonlyCell<{
    /** Fetch a pet by its ID */
    readonly pet: ReturnType<
      typeof Root__pet__read<{
        readonly Some: {
          readonly PetCard: Pet__PetCard__output_type;
          readonly loadDetails: () => ItemCleanupPair<
            Pet__PetDetails__output_type
          >;
        } | null;
      }>
    >;
  }>;
  readonly parameters: Root__PetPage__parameters;
  readonly self: null;
};
