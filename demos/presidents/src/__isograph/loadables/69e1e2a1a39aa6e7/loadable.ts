import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../Root/fields/MountRushmorePage/output_type';
import executionPlan from './execution_plan';

export default (environment: Environment) =>
  environment.store.execute(executionPlan(), [], null) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
