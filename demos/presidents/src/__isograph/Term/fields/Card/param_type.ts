import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { Term__yearsInOffice__read } from '../../../Term/fields/yearsInOffice/output_type';
import type { Name, Term, TermNumber } from '../../../types';

export type Term__Card__param = {
  readonly data: ReadonlyCell<{
    readonly number: TermNumber;
    readonly president: {
      readonly Portrait: President__Portrait__output_type;
      readonly name: Name;
    };
    readonly yearsInOffice: ReturnType<
      typeof Term__yearsInOffice__read<string>
    >;
  }>;
  readonly parameters: readonly [];
  readonly self: Term;
};
