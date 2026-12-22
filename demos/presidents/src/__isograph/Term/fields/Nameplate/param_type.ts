import type { Name__asString__read } from '../../../Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../President/fields/NameplateControls/output_type';
import type { President__name__read } from '../../../President/fields/name/output_type';
import type { President__portraitCredit__no_selection_set } from '../../../President/fields/portraitCredit/output_type';
import type { String__uppercase__no_selection_set } from '../../../String/fields/uppercase/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Term__president__read } from '../../../Term/fields/president/output_type';
import type { Term__yearsInOffice__no_selection_set } from '../../../Term/fields/yearsInOffice/output_type';
import type { Term } from '../../../types';

export type Term__Nameplate__param = {
  readonly data: {
    readonly number: ReturnType<typeof Term__number__no_selection_set>;
    readonly president: ReturnType<
      typeof Term__president__read<{
        readonly NameplateControls: President__NameplateControls__output_type;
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
        readonly portraitCredit: ReturnType<
          typeof President__portraitCredit__no_selection_set
        >;
      }>
    >;
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__no_selection_set
    >;
  };
  readonly parameters: readonly [];
  readonly self: Term;
};
