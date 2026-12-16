import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { asString as resolver } from '../../../../HomePage';

declare const constructedField: ReturnType<typeof resolver>;
export declare const Name__asString__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
