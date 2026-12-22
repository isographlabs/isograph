import type { Root__terms__read } from '../../../Root/fields/terms/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Root } from '../../../types';
import type { Root__FavoritesPage__parameters } from './parameters_type';

export type Root__FavoritesPage__param = {
  readonly data: {
    readonly terms: ReturnType<
      typeof Root__terms__read<{
        readonly Card: Term__Card__output_type;
        readonly number: ReturnType<typeof Term__number__no_selection_set>;
      }>
    >;
  };
  readonly parameters: Root__FavoritesPage__parameters;
  readonly self: Root;
};
