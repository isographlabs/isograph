import type { Assassination__assassin__no_selection_set } from '../../../Assassination/fields/assassin/output_type';
import type { Death__date__no_selection_set } from '../../../Death/fields/date/output_type';
import type { Death__reason__read } from '../../../Death/fields/reason/output_type';
import type { Death__successorName__no_selection_set } from '../../../Death/fields/successorName/output_type';
import type { Name__asString__read } from '../../../Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../President/fields/NameplateControls/output_type';
import type { President__name__read } from '../../../President/fields/name/output_type';
import type { President__portraitCredit__no_selection_set } from '../../../President/fields/portraitCredit/output_type';
import type { Resignation__effectiveDate__no_selection_set } from '../../../Resignation/fields/effectiveDate/output_type';
import type { Resignation__letterUrl__no_selection_set } from '../../../Resignation/fields/letterUrl/output_type';
import type { String__uppercase__no_selection_set } from '../../../String/fields/uppercase/output_type';
import type { Term__number__no_selection_set } from '../../../Term/fields/number/output_type';
import type { Term__president__read } from '../../../Term/fields/president/output_type';
import type { Term__termEnd__read } from '../../../Term/fields/termEnd/output_type';
import type { Term__yearsInOffice__no_selection_set } from '../../../Term/fields/yearsInOffice/output_type';
import type { Term } from '../../../types';

type Type0__Term = {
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
  readonly termEnd: ReturnType<
    typeof Term__termEnd__read<
      {
        readonly kind: 'TermEnd.Completed';
        readonly value: null;
      } | {
        readonly kind: 'TermEnd.DiedInOffice';
        readonly value: {
          readonly date: ReturnType<typeof Death__date__no_selection_set>;
          readonly reason: ReturnType<
            typeof Death__reason__read<
              {
                readonly kind: 'DeathReason.Assassination';
                readonly value: {
                  readonly assassin: ReturnType<
                    typeof Assassination__assassin__no_selection_set
                  >;
                };
              } | {
                readonly kind: 'DeathReason.CerebralHemorrhage';
                readonly value: null;
              } | {
                readonly kind: 'DeathReason.Gastroenteritis';
                readonly value: null;
              } | {
                readonly kind: 'DeathReason.HeartAttack';
                readonly value: null;
              } | {
                readonly kind: 'DeathReason.ReportedPneumonia';
                readonly value: null;
              }
            >
          >;
          readonly successorName: ReturnType<
            typeof Death__successorName__no_selection_set
          >;
        };
      } | {
        readonly kind: 'TermEnd.Resigned';
        readonly value: {
          readonly effectiveDate: ReturnType<
            typeof Resignation__effectiveDate__no_selection_set
          >;
          readonly letterUrl: ReturnType<
            typeof Resignation__letterUrl__no_selection_set
          >;
        };
      }
    >
  >;
  readonly yearsInOffice: ReturnType<
    typeof Term__yearsInOffice__no_selection_set
  >;
};
export type Term__Nameplate__param = {
  readonly data: Type0__Term;
  readonly parameters: readonly [];
  readonly self: Term;
};
