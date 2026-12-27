import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__fa1535f1c5cec8ef from '../../record_plans/fa1535f1c5cec8ef';

export default (environment: Environment) =>
  environment.store.execute(
    record_plan__fa1535f1c5cec8ef().steps,
    [],
    null,
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
