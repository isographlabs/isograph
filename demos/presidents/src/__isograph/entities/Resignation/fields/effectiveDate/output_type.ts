import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { effectiveDate as resolver } from '../../../../../data-layer/fields.ts';

export declare function Resignation__effectiveDate__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Resignation__effectiveDate__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
