import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { friends as resolver } from '../../../../HomePage';

declare const constructedField: ReturnType<typeof resolver>[0];
export declare const User__friends__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
