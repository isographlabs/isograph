import type {
  CheckedConstructedField,
  ConstructedOnRecord,
  ReadonlyCell,
} from '@isograph/runtime';
import type { Biography as resolver } from '../../../../../application/components/BiographySection.tsx';
import type { Async, Result } from '../../../../types';

export declare function President__Biography__constructed_field(
  constructedField: ReturnType<typeof resolver>,
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, unknown>
>;
export declare function President__Biography__read<TRead>(
  constructedField: ReturnType<typeof resolver>,
): ReturnType<
  typeof constructedField.readerSelectionSet<unknown, ReadonlyCell<TRead>>
>;
export type President__Biography__opaque =
  Parameters<
    Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]
  >[0] extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never;
