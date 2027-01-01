import type { ReadonlyCell } from '@isograph/runtime';
import type { President__isFavorite__read } from '../../../../entities/President/fields/isFavorite/output_type';
import type { President__toggleFavorite__output_type } from '../../../../entities/President/fields/toggleFavorite/output_type';
import type { PresidentId } from '../../../../types';

export type President__NameplateControls__param = {
  readonly data: {
    /** Both terms of the same president share one favorite. */
    readonly isFavorite: ReturnType<
      typeof President__isFavorite__read<ReadonlyCell<boolean>>
    >;
    readonly toggleFavorite: President__toggleFavorite__output_type;
  };
  readonly parameters: {};
  readonly self: PresidentId;
};
