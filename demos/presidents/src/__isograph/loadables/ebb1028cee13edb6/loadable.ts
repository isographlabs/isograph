import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__terms__read } from '../../entities/Root/fields/terms/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import record_plan__0b42722e95205961 from '../../record_plans/0b42722e95205961';
import type { PresidentId, TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [ids: ReadonlyArray<PresidentId>]
) =>
  environment.store.execute(
    record_plan__0b42722e95205961().steps,
    parameters,
    null,
  ) as ItemCleanupPair<{
    readonly terms: ReturnType<
      typeof Root__terms__read<{
        readonly Card: Term__Card__output_type;
        readonly number: TermNumber;
      }>
    >;
  }>;
