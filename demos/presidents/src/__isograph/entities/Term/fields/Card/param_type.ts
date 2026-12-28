import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../../entities/President/fields/Portrait/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { every_type__luckyNumber__output_type } from '../../../../every_type/fields/luckyNumber/output_type';
import type { Name, President, Term, TermNumber } from '../../../../types';

export type Term__Card__param = {
  readonly data: ReadonlyCell<{
    readonly luckyNumber: every_type__luckyNumber__output_type<Term>;
    readonly number: TermNumber;
    readonly president: {
      readonly fetch: ReturnType<
        typeof PresidentRef__fetch__read<{
          readonly Portrait: President__Portrait__output_type;
          readonly luckyNumber: every_type__luckyNumber__output_type<President>;
          readonly name: Name;
        }>
      >;
    };
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__read<string>
    >;
  }>;
  readonly parameters: readonly [];
  readonly self: TermNumber;
};
