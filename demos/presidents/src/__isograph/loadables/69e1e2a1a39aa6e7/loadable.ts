import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__b03fd28619c5bb9a from '../../record_plans/b03fd28619c5bb9a';

export default (environment: Environment) =>
  environment.store.execute(
    record_plan__b03fd28619c5bb9a().steps,
    [],
    null,
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
