import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { email as resolver } from '../../../../HomePage';

declare const constructedField: ReturnType<typeof resolver>;
export declare const User__email__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
