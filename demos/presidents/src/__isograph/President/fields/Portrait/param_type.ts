import type { President__name__no_selection_set } from '../../../President/fields/name/output_type';
import type { President__portraitCredit__no_selection_set } from '../../../President/fields/portraitCredit/output_type';
import type { President__portraitUrl__no_selection_set } from '../../../President/fields/portraitUrl/output_type';
import type { President } from '../../../types';

export type President__Portrait__param = {
  readonly data: {
    readonly name: ReturnType<typeof President__name__no_selection_set>;
    readonly portraitCredit: ReturnType<
      typeof President__portraitCredit__no_selection_set
    >;
    readonly portraitUrl: ReturnType<
      typeof President__portraitUrl__no_selection_set
    >;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
