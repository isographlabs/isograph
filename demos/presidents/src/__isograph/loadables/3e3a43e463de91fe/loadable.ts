import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../Root/fields/TimelinePage/output_type';
import executionPlan from './execution_plan';

export default (
  environment: Environment,
  ...parameters: readonly [pageSize: number]
) =>
  environment.store.execute(
    executionPlan(),
    parameters,
    null,
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
