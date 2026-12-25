import type { ReadonlyCell } from '@isograph/runtime';
import type { Assassination__assassin__read } from '../../../../entities/Assassination/fields/assassin/output_type';
import type { Death__date__read } from '../../../../entities/Death/fields/date/output_type';
import type { Death__reason__read } from '../../../../entities/Death/fields/reason/output_type';
import type { Death__successorName__read } from '../../../../entities/Death/fields/successorName/output_type';
import type { Medical__reason__read } from '../../../../entities/Medical/fields/reason/output_type';
import type { Name__asString__read } from '../../../../entities/Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../../entities/President/fields/NameplateControls/output_type';
import type { President__name__read } from '../../../../entities/President/fields/name/output_type';
import type { President__portraitCredit__read } from '../../../../entities/President/fields/portraitCredit/output_type';
import type { Resignation__effectiveDate__read } from '../../../../entities/Resignation/fields/effectiveDate/output_type';
import type { Resignation__letterUrl__read } from '../../../../entities/Resignation/fields/letterUrl/output_type';
import type { String__uppercase__read } from '../../../../entities/String/fields/uppercase/output_type';
import type { Term__number__read } from '../../../../entities/Term/fields/number/output_type';
import type { Term__president__read } from '../../../../entities/Term/fields/president/output_type';
import type { Term__termEnd__read } from '../../../../entities/Term/fields/termEnd/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { Name, Term, TermNumber } from '../../../../types';

type Type0__TermNumber = {
  readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
  readonly president: ReturnType<
    typeof Term__president__read<{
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
      readonly portraitCredit: ReturnType<
        typeof President__portraitCredit__read<string>
      >;
    }>
  >;
  readonly termEnd: ReturnType<
    typeof Term__termEnd__read<
      {
        readonly kind: 'TermEnd.Completed';
        readonly value: Record<PropertyKey, never>;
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
  readonly yearsInOffice: ReturnType<typeof Term__yearsInOffice__read<string>>;
};
export type Term__Nameplate__param = {
  readonly data: ReadonlyCell<Type0__TermNumber>;
  readonly parameters: readonly [];
  readonly self: Term;
};
