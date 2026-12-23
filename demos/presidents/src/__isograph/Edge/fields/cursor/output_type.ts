import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { cursor as resolver } from '../../../../data-layer/connection';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export declare function Edge__cursor__constructed_field<T>(
  constructedField: ReturnType<typeof typed<T>>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Edge__cursor__read<T, TRead>(
  constructedField: ReturnType<typeof typed<T>>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
