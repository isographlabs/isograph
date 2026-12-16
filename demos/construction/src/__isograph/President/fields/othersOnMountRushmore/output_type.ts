import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { othersOnMountRushmore as resolver } from '../../../../HomePage';

declare const constructedField: ReturnType<typeof resolver>[0];
export declare const President__othersOnMountRushmore__constructed_field:
  CheckedConstructedField<
    typeof constructedField,
    typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
    typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
  >;
