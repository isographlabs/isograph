import type { Assassination__assassin__read } from '../../../Assassination/fields/assassin/output_type';
import type { Death__date__read } from '../../../Death/fields/date/output_type';
import type { Death__reason__read } from '../../../Death/fields/reason/output_type';
import type { Death__successorName__read } from '../../../Death/fields/successorName/output_type';
import type { Medical__reason__read } from '../../../Medical/fields/reason/output_type';
import type { Name__asString__read } from '../../../Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../President/fields/NameplateControls/output_type';
import type { President__name__read } from '../../../President/fields/name/output_type';
import type { President__number__read } from '../../../President/fields/number/output_type';
import type { President__portraitCredit__read } from '../../../President/fields/portraitCredit/output_type';
import type { President__termEnd__read } from '../../../President/fields/termEnd/output_type';
import type { President__yearsInOffice__read } from '../../../President/fields/yearsInOffice/output_type';
import type { Resignation__effectiveDate__read } from '../../../Resignation/fields/effectiveDate/output_type';
import type { Resignation__letterUrl__read } from '../../../Resignation/fields/letterUrl/output_type';
import type { String__uppercase__read } from '../../../String/fields/uppercase/output_type';
import type { Name, President, PresidentNumber } from '../../../types';

type Type0__President = {
  readonly NameplateControls: President__NameplateControls__output_type;
  readonly name: ReturnType<
    typeof President__name__read<{
      readonly asString: ReturnType<
        typeof Name__asString__read<{
          readonly uppercase: ReturnType<
            typeof String__uppercase__read<string>
          >;
        }>
      >;
    }>
  >;
  readonly number: ReturnType<typeof President__number__read<PresidentNumber>>;
  readonly portraitCredit: ReturnType<
    typeof President__portraitCredit__read<string>
  >;
  readonly termEnd: ReturnType<
    typeof President__termEnd__read<
      {
        readonly kind: 'TermEnd.Completed';
        readonly value: null;
      } | {
        readonly kind: 'TermEnd.DiedInOffice';
        readonly value: {
          readonly date: ReturnType<typeof Death__date__read<string>>;
          readonly reason: ReturnType<
            typeof Death__reason__read<
              {
                readonly kind: 'DeathReason.Assassination';
                readonly value: {
                  readonly assassin: ReturnType<
                    typeof Assassination__assassin__read<Name>
                  >;
                };
              } | {
                readonly kind: 'DeathReason.Medical';
                readonly value: {
                  readonly reason: ReturnType<
                    typeof Medical__reason__read<string>
                  >;
                };
              }
            >
          >;
          readonly successorName: ReturnType<
            typeof Death__successorName__read<Name>
          >;
        };
      } | {
        readonly kind: 'TermEnd.Resigned';
        readonly value: {
          readonly effectiveDate: ReturnType<
            typeof Resignation__effectiveDate__read<string>
          >;
          readonly letterUrl: ReturnType<
            typeof Resignation__letterUrl__read<string>
          >;
        };
      }
    >
  >;
  readonly yearsInOffice: ReturnType<
    typeof President__yearsInOffice__read<string>
  >;
};
export type President__Nameplate__param = {
  readonly data: Type0__President;
  readonly parameters: readonly [];
  readonly self: President;
};
