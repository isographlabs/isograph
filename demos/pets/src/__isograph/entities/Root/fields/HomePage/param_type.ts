import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Root__pet__read } from '../../../../entities/Root/fields/pet/output_type';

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
    readonly henry: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
    /** Fetch a pet by its ID */
    readonly kiki: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
    /** Fetch a pet by its ID */
    readonly makayla: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
    /** Fetch a pet by its ID */
    readonly mimi: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
    /** Fetch a pet by its ID */
    readonly rezor: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
    /** Fetch a pet by its ID */
    readonly tiberius: ReturnType<typeof Root__pet__read<Type1 | Type2__Pet>>;
  }>;
  readonly parameters: {};
  readonly self: null;
};
