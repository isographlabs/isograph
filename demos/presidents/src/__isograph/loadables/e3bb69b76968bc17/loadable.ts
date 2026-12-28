import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__presidents__read } from '../../entities/Root/fields/presidents/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import type { TermRef__fetch__read } from '../../entities/TermRef/fields/fetch/output_type';
import record_plan__8c081737221d0408 from '../../record_plans/8c081737221d0408';
import type { PresidentId } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [ids: ReadonlyArray<PresidentId>]
) =>
  environment.store.execute(
    record_plan__8c081737221d0408().steps,
    parameters,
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
