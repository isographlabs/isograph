import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Name, PresidentId, Result } from '../../../../types';

export type President__RevealFunFact__param = {
  readonly data: {
    readonly loadFacts: () => ItemCleanupPair<
      ReadonlyCell<
        Async<
          Result<{
            /** Each construction sends its own request, unless the fetch cache is on. */
            readonly birthplace: string;
            /** Each construction sends its own request, unless the fetch cache is on. */
            readonly funFact: string;
            /** The gallery and browser tab use the same name. */
            readonly name: Name;
          }>
        >
      >
    >;
  };
  readonly parameters: {};
  readonly self: PresidentId;
};
