import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { portraitCredit as resolver } from '../../../../data-layer/fields';

export declare function President__portraitCredit__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function President__portraitCredit__read<TRead extends object>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
export declare function President__portraitCredit__no_selection_set(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.noSelectionSet>;
