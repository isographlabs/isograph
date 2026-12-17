import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { yearsInOffice as resolver } from '../../../../data-layer/fields';

declare const constructedField: ReturnType<typeof resolver>;
export declare const President__yearsInOffice__constructed_field:
  CheckedConstructedField<
    typeof constructedField,
    typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
    typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
  >;
