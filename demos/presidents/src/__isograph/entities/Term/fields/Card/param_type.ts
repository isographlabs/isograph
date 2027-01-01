import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../../entities/President/fields/Portrait/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { every_type__luckyNumber__output_type } from '../../../../every_type/fields/luckyNumber/output_type';
import type { Name, President, Term, TermId } from '../../../../types';

type Type0__Record = Record<PropertyKey, never>;
export type Term__Card__param = {
  readonly data: ReadonlyCell<{
    /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
    readonly id: TermId;
    /** Picked once for each record, so it stays the same while the page is open. */
    readonly luckyNumber: every_type__luckyNumber__output_type<Term>;
    /** Cleveland held office as the 22nd and 24th president. */
    readonly president: {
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
                /** The image stays hidden until it has finished loading. */
                readonly Portrait: President__Portrait__output_type;
                /** Picked once for each record, so it stays the same while the page is open. */
                readonly luckyNumber: every_type__luckyNumber__output_type<
                  President
                >;
                /** The gallery and browser tab use the same name. */
                readonly name: Name;
              };
            };
          }
        >
      >;
    };
    /** Washington’s term reads 1789–1797. Garfield’s reads 1881. */
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__read<string>
    >;
  }>;
  readonly parameters: {};
  readonly self: TermId;
};
