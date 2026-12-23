import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__funFact__output_type } from '../../../President/fields/funFact/output_type';
import type { President } from '../../../types';

export type President__RevealFunFact__param = {
  readonly data: {
    readonly funFact: () => ItemCleanupPair<President__funFact__output_type>;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
