import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__name__no_selection_set } from '../../../President/fields/name/output_type';
import type { President__number__no_selection_set } from '../../../President/fields/number/output_type';
import type { President__yearsInOffice__no_selection_set } from '../../../President/fields/yearsInOffice/output_type';

export type President__Card__param = {
  readonly data: {
    readonly Portrait: President__Portrait__output_type;
    readonly name: ReturnType<typeof President__name__no_selection_set>;
    readonly number: ReturnType<typeof President__number__no_selection_set>;
    readonly yearsInOffice: ReturnType<
      typeof President__yearsInOffice__no_selection_set
    >;
  };
  readonly parameters: readonly [];
  readonly self: typeof President__entity;
};
