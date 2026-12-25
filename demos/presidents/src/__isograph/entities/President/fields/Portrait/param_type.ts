import type { ReadonlyCell } from '@isograph/runtime';
import type { President__isFavorite__output_type } from '../../../../entities/President/fields/isFavorite/output_type';
import type { Name, PresidentId } from '../../../../types';

export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    readonly isFavorite: President__isFavorite__output_type;
    readonly name: Name;
    readonly portrait: {
      readonly credit: string;
      readonly url: string;
    };
  }>;
  readonly parameters: readonly [];
  readonly self: PresidentId;
};
