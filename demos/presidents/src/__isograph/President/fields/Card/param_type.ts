import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__name__read } from '../../../President/fields/name/output_type';
import type { President__number__read } from '../../../President/fields/number/output_type';
import type { President__yearsInOffice__read } from '../../../President/fields/yearsInOffice/output_type';
import type { Name, President, PresidentNumber } from '../../../types';

export type President__Card__param = {
  readonly data: {
    readonly Portrait: President__Portrait__output_type;
    readonly name: ReturnType<typeof President__name__read<Name>>;
    readonly number: ReturnType<
      typeof President__number__read<PresidentNumber>
    >;
    readonly yearsInOffice: ReturnType<
      typeof President__yearsInOffice__read<string>
    >;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
