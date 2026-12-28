import type { ReadonlyCell } from '@isograph/runtime';
import type { Name__asString__read } from '../../../../entities/Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../../entities/President/fields/NameplateControls/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { String__uppercase__read } from '../../../../entities/String/fields/uppercase/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { Name, TermNumber } from '../../../../types';

type Type0__TermNumber = ReadonlyCell<{
  readonly number: TermNumber;
  readonly president: {
    readonly fetch: ReturnType<
      typeof PresidentRef__fetch__read<{
        readonly NameplateControls: President__NameplateControls__output_type;
        readonly name: {
          readonly asString: ReturnType<
            typeof Name__asString__read<{
              readonly uppercase: ReturnType<
                typeof String__uppercase__read<string>
              >;
            }>
          >;
        };
        readonly portraitCredit: string;
      }>
    >;
  };
  readonly termEnd: {
    readonly kind: 'TermEnd.Completed';
    readonly value: Record<PropertyKey, never>;
  } | {
    readonly kind: 'TermEnd.DiedInOffice';
    readonly value: {
      readonly date: string;
      readonly reason: {
        readonly kind: 'DeathReason.Assassination';
        readonly value: {
          readonly assassin: Name;
        };
      } | {
        readonly kind: 'DeathReason.Medical';
        readonly value: {
          readonly reason: string;
        };
      };
      readonly successorName: Name;
    };
  } | {
    readonly kind: 'TermEnd.Resigned';
    readonly value: {
      readonly effectiveDate: string;
      readonly letterUrl: string;
    };
  };
  readonly yearsInOffice: ReturnType<typeof Term__yearsInOffice__read<string>>;
}>;
export type Term__Nameplate__param = {
  readonly data: Type0__TermNumber;
  readonly parameters: readonly [];
  readonly self: TermNumber;
};
