import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { President__birthplace__output_type } from '../../../../entities/President/fields/birthplace/output_type';
import type { President__funFact__output_type } from '../../../../entities/President/fields/funFact/output_type';
import type { Name, PresidentId } from '../../../../types';

export type President__RevealFunFact__param = {
  readonly data: ReadonlyCell<{
    readonly loadFacts: () => ItemCleanupPair<{
      readonly birthplace: President__birthplace__output_type;
      readonly funFact: President__funFact__output_type;
      readonly name: Name;
    }>;
  }>;
  readonly parameters: readonly [];
  readonly self: PresidentId;
};
