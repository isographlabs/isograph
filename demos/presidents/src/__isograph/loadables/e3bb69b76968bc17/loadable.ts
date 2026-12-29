import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__presidents__read } from '../../entities/Root/fields/presidents/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import type { TermRef__fetch__read } from '../../entities/TermRef/fields/fetch/output_type';
import record_plan__8c081737221d0408 from '../../record_plans/8c081737221d0408';
import type { PresidentId, ResponseCache } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [ids: ReadonlyArray<PresidentId>]) =>
  execute(
    record_plan__8c081737221d0408().steps,
    parameters,
    globals,
    null,
    [],
  ) as ItemCleanupPair<{
    /** The endpoint returns everyone, and only the presidents with these IDs stay. */
    readonly presidents: ReturnType<
      typeof Root__presidents__read<{
        /** Cleveland has two, 22 and 24. Everyone else in the collection has one. */
        readonly terms: ReadonlyArray<{
          /** Only an ID sends a request. A record is there at once. */
          readonly fetch: ReturnType<
            typeof TermRef__fetch__read<{
              /** Selecting the portrait opens that president’s gallery. */
              readonly Card: Term__Card__output_type;
            }>
          >;
        }>;
      }>
    >;
  }>;
