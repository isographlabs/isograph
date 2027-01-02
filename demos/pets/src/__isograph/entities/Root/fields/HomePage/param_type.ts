import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Async, Result } from '../../../../types';

export type Root__HomePage__param = {
  readonly data: {
    /**
     * Fetch several pets. The list has the order of `ids`, with null for each ID
     * that is not the ID of a pet.
     */
    readonly petsById: ReadonlyCell<
      Result<
        Async<
          ReadonlyArray<{
            readonly Some: {
              readonly PetCard: Pet__PetCard__output_type;
              readonly id: string;
            } | null;
          }>
        >
      >
    >;
  };
  readonly parameters: {};
  readonly self: null;
};
