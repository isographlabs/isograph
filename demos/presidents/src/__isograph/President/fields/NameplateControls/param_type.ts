import type { President__isFavorite__output_type } from '../../../President/fields/isFavorite/output_type';
import type { President__zoom__output_type } from '../../../President/fields/zoom/output_type';
import type { President } from '../../../types';

export type President__NameplateControls__param = {
  readonly data: {
    readonly isFavorite: President__isFavorite__output_type;
    readonly zoom: President__zoom__output_type;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
