import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { allTerms as resolver } from '../../../../data-layer/fields';

export declare function Root__allTerms__constructed_field(
  constructedField: ReturnType<typeof resolver>[0],
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function Root__allTerms__no_selection_set(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<typeof constructedField.noSelectionSet>;
export declare function Root__allTerms__read<TRead extends object>(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
