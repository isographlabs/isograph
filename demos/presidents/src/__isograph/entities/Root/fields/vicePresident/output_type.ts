import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { Query$vicePresident as resolver } from '../../../../plugins/graphql/Query$fields';

export declare function Root__vicePresident__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Root__vicePresident__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
