import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { Root$petsById as resolver } from '../../../../plugins/graphql/entities/Root/fields/petsById';

export declare function Root__petsById__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Root__petsById__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
