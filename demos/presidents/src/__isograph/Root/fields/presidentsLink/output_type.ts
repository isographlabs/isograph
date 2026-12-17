import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { presidentsLink as resolver } from '../../../../data-layer/fields';

declare const constructedField: ReturnType<typeof resolver>[0];
export declare const Root__presidentsLink__constructed_field:
  CheckedConstructedField<
    typeof constructedField,
    typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
    typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
  >;
