import type { ReadonlyCell } from '@isograph/runtime';
import type { President__isFavorite__output_type } from '../../../../entities/President/fields/isFavorite/output_type';
import type { President__name__read } from '../../../../entities/President/fields/name/output_type';
import type { President__portraitCredit__read } from '../../../../entities/President/fields/portraitCredit/output_type';
import type { President__portraitUrl__read } from '../../../../entities/President/fields/portraitUrl/output_type';
import type { Name, President } from '../../../../types';

export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    readonly isFavorite: President__isFavorite__output_type;
    readonly name: ReturnType<typeof President__name__read<Name>>;
    readonly portrait: {
      readonly credit: ReturnType<
        typeof President__portraitCredit__read<string>
      >;
      readonly url: ReturnType<typeof President__portraitUrl__read<string>>;
    };
  }>;
  readonly parameters: readonly [];
  readonly self: President;
};
