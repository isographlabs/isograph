import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { silly as resolver } from '../../../../plugins/test/functions/silly_529abc5b2b63e8ee';

export declare function Root__silly__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function Root__silly__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
