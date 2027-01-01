import type { ReadonlyCell } from '@isograph/runtime';
import type { Name__asString__read } from '../../../../entities/Name/fields/asString/output_type';
import type { President__NameplateControls__output_type } from '../../../../entities/President/fields/NameplateControls/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { String__uppercase__read } from '../../../../entities/String/fields/uppercase/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { Name, TermId } from '../../../../types';

type Type0__Record = Record<PropertyKey, never>;
type Type1__President = {
  /** Only an ID sends a request. A record is there at once. */
  readonly fetch: ReturnType<
    typeof PresidentRef__fetch__read<
      {
        readonly kind: 'Async.Pending';
        readonly value: Type0__Record;
      } | {
        readonly kind: 'Async.Ready';
        readonly value: {
          readonly kind: 'Result.Err';
          readonly value: Type0__Record;
        } | {
          readonly kind: 'Result.Ok';
          readonly value: {
            /** Add or remove the medal on this president’s portraits. */
            readonly NameplateControls:
              President__NameplateControls__output_type;
            /** The gallery and browser tab use the same name. */
            readonly name: {
              /** Converting a Name to a String leaves the text unchanged. */
              readonly asString: ReturnType<
                typeof Name__asString__read<{
                  /** The conversion ignores the browser’s language setting. */
                  readonly uppercase: ReturnType<
                    typeof String__uppercase__read<string>
                  >;
                }>
              >;
            };
            /** A full phrase, such as Painted by Gilbert Stuart in 1803. */
            readonly portraitCredit: string;
          };
        };
      }
    >
  >;
};
export type Term__Nameplate__param = {
  readonly data: ReadonlyCell<{
    /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
    readonly id: TermId;
    /** Cleveland held office as the 22nd and 24th president. */
    readonly president: Type1__President;
    /** Winning reelection continues the same term in this collection. */
    readonly termEnd: {
      readonly kind: 'TermEnd.Completed';
      readonly value: Type0__Record;
    } | {
      readonly kind: 'TermEnd.DiedInOffice';
      readonly value: {
        /** Garfield died on September 19, 1881. Arthur took office the next day. */
        readonly date: string;
        /** Garfield died from a gunshot wound more than two months after the shooting. */
        readonly reason: {
          readonly kind: 'DeathReason.Assassination';
          readonly value: {
            /** The person who shot the president. */
            readonly assassin: Name;
          };
        } | {
          readonly kind: 'DeathReason.Medical';
          readonly value: {
            /** Harding’s cause of death appears as “Likely a heart attack”. */
            readonly reason: string;
          };
        };
        /** The vice president who took office. */
        readonly successorName: Name;
      };
    } | {
      readonly kind: 'TermEnd.Resigned';
      readonly value: {
        /** The resignation took effect the day after Nixon announced it. */
        readonly effectiveDate: string;
        /** The National Archives hosts a scan of the signed letter. */
        readonly letterUrl: string;
      };
    };
    /** Washington’s term reads 1789–1797. Garfield’s reads 1881. */
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__read<string>
    >;
  }>;
  readonly parameters: {};
  readonly self: TermId;
};
