import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { number as resolver } from '../../../../data-layer/fields';

export declare function President__number__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function President__number__no_selection_set(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.noSelectionSet>;
export declare function President__number__read<TRead extends object>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
