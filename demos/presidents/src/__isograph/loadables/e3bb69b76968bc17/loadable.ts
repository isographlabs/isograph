import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__presidents__read } from '../../entities/Root/fields/presidents/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import type { TermRef__fetch__read } from '../../entities/TermRef/fields/fetch/output_type';
import record_plan__fb57aba7456ec545 from '../../record_plans/fb57aba7456ec545';
import type { PresidentId, ResponseCache } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [ids: ReadonlyArray<PresidentId>]) =>
  execute(
    record_plan__fb57aba7456ec545().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<{
    readonly presidents: ReturnType<
      typeof Root__presidents__read<{
        readonly terms: ReadonlyArray<{
          readonly fetch: ReturnType<
            typeof TermRef__fetch__read<{
              readonly Card: Term__Card__output_type;
            }>
          >;
        }>;
      }>
    >;
  }>;
