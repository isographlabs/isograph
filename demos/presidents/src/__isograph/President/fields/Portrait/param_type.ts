import type { President__isFavorite__output_type } from '../../../President/fields/isFavorite/output_type';
import type { President__name__no_selection_set } from '../../../President/fields/name/output_type';
import type { President__portraitCredit__no_selection_set } from '../../../President/fields/portraitCredit/output_type';
import type { President__portraitUrl__no_selection_set } from '../../../President/fields/portraitUrl/output_type';
import type { President } from '../../../types';

export type President__Portrait__param = {
  readonly data: {
    readonly isFavorite: President__isFavorite__output_type;
    readonly name: ReturnType<typeof President__name__no_selection_set>;
    readonly portrait: {
      readonly credit: ReturnType<
        typeof President__portraitCredit__no_selection_set
      >;
      readonly url: ReturnType<typeof President__portraitUrl__no_selection_set>;
    };
  };
  readonly parameters: readonly [];
  readonly self: President;
};
