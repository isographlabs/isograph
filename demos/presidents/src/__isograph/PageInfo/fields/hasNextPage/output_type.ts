import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { hasNextPage as resolver } from '../../../../data-layer/connection';

export declare function PageInfo__hasNextPage__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function PageInfo__hasNextPage__no_selection_set(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.noSelectionSet>;
export declare function PageInfo__hasNextPage__read<TRead extends object>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
