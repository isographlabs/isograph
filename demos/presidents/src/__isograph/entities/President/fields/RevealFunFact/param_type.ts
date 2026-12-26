import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { President__birthplace__output_type } from '../../../../entities/President/fields/birthplace/output_type';
import type { President__funFact__output_type } from '../../../../entities/President/fields/funFact/output_type';
import type { President__name__read } from '../../../../entities/President/fields/name/output_type';
import type { Name, President } from '../../../../types';

export type President__RevealFunFact__param = {
  readonly data: ReadonlyCell<{
    readonly loadFacts: () => ItemCleanupPair<{
      readonly birthplace: President__birthplace__output_type;
      readonly funFact: President__funFact__output_type;
      readonly name: ReturnType<typeof President__name__read<Name>>;
    }>;
  }>;
  readonly parameters: readonly [];
  readonly self: President;
};
