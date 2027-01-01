import type {
  CheckedConstructedField,
  ConstructedOnRecord,
  ReadonlyCell,
} from '@isograph/runtime';
import type { fetchPresidentWithId as resolver } from '../../../../../data-layer/fields.ts';

export declare function PresidentId__fetch__constructed_field(
  constructedField: ReturnType<typeof resolver>[0],
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function PresidentId__fetch__read<TRead>(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<
  typeof constructedField.readerSelectionSet<unknown, ReadonlyCell<TRead>>
>;
