import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__name__no_selection_set } from '../../../President/fields/name/output_type';
import type { President__number__no_selection_set } from '../../../President/fields/number/output_type';
import type { President__term__read } from '../../../President/fields/term/output_type';
import type { Term__yearsInOffice__no_selection_set } from '../../../Term/fields/yearsInOffice/output_type';
import type { President } from '../../../types';

export type President__Card__param = {
  readonly data: {
    readonly Portrait: President__Portrait__output_type;
    readonly name: ReturnType<typeof President__name__no_selection_set>;
    readonly number: ReturnType<typeof President__number__no_selection_set>;
    readonly term: ReturnType<
      typeof President__term__read<{
        readonly yearsInOffice: ReturnType<
          typeof Term__yearsInOffice__no_selection_set
        >;
      }>
    >;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
