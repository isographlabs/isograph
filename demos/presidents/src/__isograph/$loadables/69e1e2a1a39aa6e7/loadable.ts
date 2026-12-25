import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../Root/fields/MountRushmorePage/output_type';
import Root__record_plan__b03fd28619c5bb9a from '../../Root/record_plans/b03fd28619c5bb9a';

export default (environment: Environment) =>
  environment.store.execute(
    Root__record_plan__b03fd28619c5bb9a().steps,
    [],
    null,
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
