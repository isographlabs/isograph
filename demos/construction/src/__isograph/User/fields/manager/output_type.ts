import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { manager as resolver } from '../../../../ChainPage';

declare const constructedField: ReturnType<typeof resolver>[0];
export declare const User__manager__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
