import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Async, Option, Result } from '../../../../types';

type Type0__Pet = Result<
  Async<
    Option<{
      readonly PetCard: Pet__PetCard__output_type;
    }>
  >
>;
export type Root__HomePage__param = {
  readonly data: ReadonlyCell<{
    /** Fetch a pet by its ID */
    readonly henry: Type0__Pet;
    /** Fetch a pet by its ID */
    readonly kiki: Type0__Pet;
    /** Fetch a pet by its ID */
    readonly makayla: Type0__Pet;
    /** Fetch a pet by its ID */
    readonly mimi: Type0__Pet;
    /** Fetch a pet by its ID */
    readonly rezor: Type0__Pet;
    /** Fetch a pet by its ID */
    readonly tiberius: Type0__Pet;
  }>;
  readonly parameters: {};
  readonly self: null;
};
