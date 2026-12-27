import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__2dbad38760b0d62b from '../../record_plans/2dbad38760b0d62b';

export default (
  environment: Environment,
  ...parameters: readonly [pageSize: number]
) =>
  environment.store.execute(
    record_plan__2dbad38760b0d62b().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
