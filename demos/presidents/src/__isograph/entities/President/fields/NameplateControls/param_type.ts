import type { DataCell } from '@isograph/runtime';
import type { President__isFavorite__output_type } from '../../../../entities/President/fields/isFavorite/output_type';
import type { PresidentId } from '../../../../types';

export type President__NameplateControls__param = {
  readonly data: DataCell<{
    readonly isFavorite: President__isFavorite__output_type;
  }>;
  readonly parameters: readonly [];
  readonly self: PresidentId;
};
