import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__terms__read } from '../../entities/Root/fields/terms/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import type { Term__number__read } from '../../entities/Term/fields/number/output_type';
import record_plan__7348b54054e1a3ae from '../../record_plans/7348b54054e1a3ae';
import type { PresidentId, TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [ids: ReadonlyArray<PresidentId>]
) =>
  environment.store.execute(
    record_plan__7348b54054e1a3ae().steps,
    parameters,
    null,
  ) as ItemCleanupPair<{
    readonly terms: ReturnType<
      typeof Root__terms__read<{
        readonly Card: Term__Card__output_type;
        readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
      }>
    >;
  }>;
