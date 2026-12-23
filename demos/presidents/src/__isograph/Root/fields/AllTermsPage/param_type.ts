import type { Root__allTerms__read } from '../../../Root/fields/allTerms/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Root } from '../../../types';
import type { Root__AllTermsPage__parameters } from './parameters_type';

export type Root__AllTermsPage__param = {
  readonly data: {
    readonly allTerms: ReturnType<
      typeof Root__allTerms__read<{
        readonly Card: Term__Card__output_type;
        readonly number: ReturnType<typeof Term__number__no_selection_set>;
      }>
    >;
  };
  readonly parameters: Root__AllTermsPage__parameters;
  readonly self: Root;
};
