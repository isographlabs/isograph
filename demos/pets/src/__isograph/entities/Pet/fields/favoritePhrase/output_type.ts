import type {
  CheckedConstructedField,
  ConstructedOnRecord,
  ReadonlyCell,
} from '@isograph/runtime';
import type { Pet$favoritePhrase as resolver } from '../../../../plugins/graphql/entities/Pet/fields/favoritePhrase';

export declare function Pet__favoritePhrase__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Pet__favoritePhrase__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<
  typeof constructedField.readerSelectionSet<unknown, ReadonlyCell<TRead>>
>;
