import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../Root/fields/LineagePage/output_type';
import type { TermNumber } from '../../types';
import executionPlan from './execution_plan';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    executionPlan(),
    parameters,
    null,
  ) as ItemCleanupPair<Root__LineagePage__output_type>;
