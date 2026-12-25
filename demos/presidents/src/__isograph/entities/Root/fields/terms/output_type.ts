import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { terms as resolver } from '../../../../../data-layer/fields.ts';

export declare function Root__terms__constructed_field(
  constructedField: ReturnType<typeof resolver>[0],
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Root__terms__read<TRead>(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
