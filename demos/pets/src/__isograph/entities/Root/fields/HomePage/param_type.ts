import type { ReadonlyCell } from '@isograph/runtime';
import type { Person__name__output_type } from '../../../../entities/Person/fields/name/output_type';
import type { Person__pets__read } from '../../../../entities/Person/fields/pets/output_type';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Root__viewer__read } from '../../../../entities/Root/fields/viewer/output_type';

export type Root__HomePage__param = {
  readonly data: ReadonlyCell<{
    /** The person who uses the app */
    readonly viewer: ReturnType<
      typeof Root__viewer__read<{
        /** The first name */
        readonly name: Person__name__output_type;
        /** The other direction of `Pet.owners` */
        readonly pets: ReturnType<
          typeof Person__pets__read<{
            readonly PetCard: Pet__PetCard__output_type;
            readonly id: string;
          }>
        >;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: null;
};
