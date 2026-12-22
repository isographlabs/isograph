import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__name__no_selection_set } from '../../../President/fields/name/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Term__president__read } from '../../../Term/fields/president/output_type';
import type { Term__yearsInOffice__no_selection_set } from '../../../Term/fields/yearsInOffice/output_type';
import type { Term } from '../../../types';

export type Term__Card__param = {
  readonly data: {
    readonly number: ReturnType<typeof Term__number__no_selection_set>;
    readonly president: ReturnType<
      typeof Term__president__read<{
        readonly Portrait: President__Portrait__output_type;
        readonly name: ReturnType<typeof President__name__no_selection_set>;
      }>
    >;
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__no_selection_set
    >;
  };
  readonly parameters: readonly [];
  readonly self: Term;
};
