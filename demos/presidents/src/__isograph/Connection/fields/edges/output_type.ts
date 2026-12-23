import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { edges as resolver } from '../../../../data-layer/connection';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export declare function Connection__edges__constructed_field<T>(
  constructedField: ReturnType<typeof typed<T>>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function Connection__edges__no_selection_set<T>(
  constructedField: ReturnType<typeof typed<T>>,
): ReturnType<typeof constructedField.noSelectionSet>;
export declare function Connection__edges__read<T, TRead extends object>(
  constructedField: ReturnType<typeof typed<T>>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
