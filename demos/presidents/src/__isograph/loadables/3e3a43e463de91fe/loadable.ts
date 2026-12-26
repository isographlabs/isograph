import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { execute } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__8789d8d5c1b43594 from '../../record_plans/8789d8d5c1b43594';

export default (
  environment: Environment,
  ...parameters: readonly [pageSize: number]
) =>
  execute(
    environment.store,
    record_plan__8789d8d5c1b43594().steps,
    parameters,
    null,
  ) as ItemCleanupPair<ReadonlyCell<Root__TimelinePage__output_type>>;
