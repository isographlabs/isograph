import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__terms__read } from '../../Root/fields/terms/output_type';
import type { Term__Card__output_type } from '../../Term/fields/Card/output_type';
import type { Term__number__read } from '../../Term/fields/number/output_type';
import type { PresidentId, TermNumber } from '../../types';
import executionPlan from './execution_plan';

export default (
  environment: Environment,
  ...parameters: readonly [ids: ReadonlyArray<PresidentId>]
) =>
  environment.store.execute(
    executionPlan(),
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
