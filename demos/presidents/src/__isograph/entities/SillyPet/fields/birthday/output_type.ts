import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { birthday as resolver } from '../../../../plugins/test/functions/birthday_ae312d129b19c707';
import type { Option } from '../../../../types';

export declare function SillyPet__birthday__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function SillyPet__birthday__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
export type SillyPet__birthday__opaque =
  Parameters<
    Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]
  >[0] extends Option<infer TOpaque> ? TOpaque : never;
