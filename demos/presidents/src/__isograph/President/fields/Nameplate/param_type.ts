import type { President as President__entity } from '../../../../data-layer/entities';
import type { Name__asString__read } from '../../../Name/fields/asString/output_type';
import type { President__name__read } from '../../../President/fields/name/output_type';
import type { President__number__no_selection_set } from '../../../President/fields/number/output_type';
import type { President__portraitCredit__no_selection_set } from '../../../President/fields/portraitCredit/output_type';
import type { President__yearsInOffice__no_selection_set } from '../../../President/fields/yearsInOffice/output_type';
import type { String__uppercase__no_selection_set } from '../../../String/fields/uppercase/output_type';

export type President__Nameplate__param = {
  readonly data: {
    readonly name: ReturnType<
      typeof President__name__read<{
        readonly asString: ReturnType<
          typeof Name__asString__read<{
            readonly uppercase: ReturnType<
              typeof String__uppercase__no_selection_set
            >;
          }>
        >;
      }>
    >;
    readonly number: ReturnType<typeof President__number__no_selection_set>;
    readonly portraitCredit: ReturnType<
      typeof President__portraitCredit__no_selection_set
    >;
    readonly yearsInOffice: ReturnType<
      typeof President__yearsInOffice__no_selection_set
    >;
  };
  readonly parameters: readonly [];
  readonly self: typeof President__entity;
};
