import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { log as resolver } from '../../../plugins/test/7554e59e384484b0/log';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export declare function every_type__log__constructed_field<T>(
  constructedField: ReturnType<typeof typed<T>>[0],
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function every_type__log__read<T, TRead>(
  constructedField: ReturnType<typeof typed<T>>[0],
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
