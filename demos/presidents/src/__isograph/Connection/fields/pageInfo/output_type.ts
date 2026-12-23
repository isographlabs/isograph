import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { pageInfo as resolver } from '../../../../data-layer/connection';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export declare function Connection__pageInfo__constructed_field<T>(
  constructedField: ReturnType<typeof typed<T>>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function Connection__pageInfo__no_selection_set<T>(
  constructedField: ReturnType<typeof typed<T>>,
): ReturnType<typeof constructedField.noSelectionSet>;
export declare function Connection__pageInfo__read<T, TRead extends object>(
  constructedField: ReturnType<typeof typed<T>>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
