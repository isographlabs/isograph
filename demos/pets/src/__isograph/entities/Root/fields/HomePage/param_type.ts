import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2__Pet = {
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
      };
    };
  };
};
export type Root__HomePage__param = {
  readonly data: ReadonlyCell<{
    /** Fetch a pet by its ID */
    readonly henry: Type1 | Type2__Pet;
    /** Fetch a pet by its ID */
    readonly kiki: Type1 | Type2__Pet;
    /** Fetch a pet by its ID */
    readonly makayla: Type1 | Type2__Pet;
    /** Fetch a pet by its ID */
    readonly mimi: Type1 | Type2__Pet;
    /** Fetch a pet by its ID */
    readonly rezor: Type1 | Type2__Pet;
    /** Fetch a pet by its ID */
    readonly tiberius: Type1 | Type2__Pet;
  }>;
  readonly parameters: {};
  readonly self: null;
};
