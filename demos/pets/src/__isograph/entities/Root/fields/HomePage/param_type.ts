import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Async, Result } from '../../../../types';

export type Root__HomePage__param = {
  readonly data: {
    /** All the pets! What more could you ask for? */
    readonly pets: ReadonlyCell<
      Result<
        Async<{
          readonly edges: ReadonlyArray<{
            readonly node: {
              readonly PetCard: Pet__PetCard__output_type;
              readonly id: string;
            };
          }>;
        }>
      >
    >;
  };
  readonly parameters: {};
  readonly self: null;
};
