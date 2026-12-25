import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__dd1c46459489a936 from '../../record_plans/dd1c46459489a936';

export default (
  environment: Environment,
  ...parameters: readonly [pageSize: number]
) =>
  environment.store.execute(
    record_plan__dd1c46459489a936().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
