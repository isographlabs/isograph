import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Async, Option, Result } from '../../../../types';

type Type0__Pet = ReadonlyCell<
  Async<
    Result<
      Option<{
        /** Fetch a pet by its ID */
        readonly pet: {
          readonly PetCard: Pet__PetCard__output_type;
        };
      }>
    >
  >
>;
export type Root__HomePage__param = {
  readonly data: {
    readonly henry: Type0__Pet;
    readonly kiki: Type0__Pet;
    readonly makayla: Type0__Pet;
    readonly mimi: Type0__Pet;
    readonly rezor: Type0__Pet;
    readonly tiberius: Type0__Pet;
  };
  readonly parameters: {};
  readonly self: null;
};
