import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../../entities/President/fields/Portrait/output_type';
import type { President__name__read } from '../../../../entities/President/fields/name/output_type';
import type { Term__number__read } from '../../../../entities/Term/fields/number/output_type';
import type { Term__president__read } from '../../../../entities/Term/fields/president/output_type';
import type { Term__yearsInOffice__read } from '../../../../entities/Term/fields/yearsInOffice/output_type';
import type { every_type__luckyNumber__output_type } from '../../../../every_type/fields/luckyNumber/output_type';
import type { Name, President, Term, TermNumber } from '../../../../types';

export type Term__Card__param = {
  readonly data: ReadonlyCell<{
    readonly luckyNumber: every_type__luckyNumber__output_type<Term>;
    readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
    readonly president: ReturnType<
      typeof Term__president__read<{
        readonly Portrait: President__Portrait__output_type;
        readonly luckyNumber: every_type__luckyNumber__output_type<President>;
        readonly name: ReturnType<typeof President__name__read<Name>>;
      }>
    >;
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__read<string>
    >;
  }>;
  readonly parameters: readonly [];
  readonly self: Term;
};
