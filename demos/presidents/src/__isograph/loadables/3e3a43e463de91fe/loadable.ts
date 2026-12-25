import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__cdab5263dccb4253 from '../../record_plans/cdab5263dccb4253';

export default (
  environment: Environment,
  ...parameters: readonly [pageSize: number]
) =>
  environment.store.execute(
    record_plan__cdab5263dccb4253().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
