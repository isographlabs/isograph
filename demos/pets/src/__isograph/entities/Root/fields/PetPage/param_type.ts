import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Pet__PetDetails__output_type } from '../../../../entities/Pet/fields/PetDetails/output_type';
import type { Root__pet__read } from '../../../../entities/Root/fields/pet/output_type';
import type { Root__PetPage__parameters } from './parameters_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1__Pet = {
  /** Fetch a pet by its ID */
  readonly pet: ReturnType<
    typeof Root__pet__read<
      {
        readonly kind: 'Async.Pending';
        readonly value: Type0__Record;
      } | {
        readonly kind: 'Async.Ready';
        readonly value: {
          readonly kind: 'Result.Err';
          readonly value: Type0__Record;
        } | {
          readonly kind: 'Result.Ok';
          readonly value: {
            readonly kind: 'Option.None';
            readonly value: Type0__Record;
          } | {
            readonly kind: 'Option.Some';
            readonly value: {
              readonly PetCard: Pet__PetCard__output_type;
              readonly loadDetails: () => ItemCleanupPair<
                Pet__PetDetails__output_type
              >;
            };
          };
        };
      }
    >
  >;
};
export type Root__PetPage__param = {
  readonly data: ReadonlyCell<Type1__Pet>;
  readonly parameters: Root__PetPage__parameters;
  readonly self: null;
};
