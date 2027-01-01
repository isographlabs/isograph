import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { President__birthplace__read } from '../../../../entities/President/fields/birthplace/output_type';
import type { President__funFact__read } from '../../../../entities/President/fields/funFact/output_type';
import type { Async, Name, PresidentId, Result } from '../../../../types';

type Type0__Result = Async<Result<string>>;
export type President__RevealFunFact__param = {
  readonly data: ReadonlyCell<{
    readonly loadFacts: () => ItemCleanupPair<{
      /** Each construction sends its own request, unless the fetch cache is on. */
      readonly birthplace: ReturnType<
        typeof President__birthplace__read<Type0__Result>
      >;
      /** Each construction sends its own request, unless the fetch cache is on. */
      readonly funFact: ReturnType<
        typeof President__funFact__read<ReadonlyCell<Type0__Result>>
      >;
      /** The gallery and browser tab use the same name. */
      readonly name: Name;
    }>;
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
