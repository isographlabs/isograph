import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Query as Query__entity } from '../../../../HomePage';
import executionPlan from './execution_plan';
import type { Query__MountRushmorePage__output_type } from './output_type';

export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<
    Query__MountRushmorePage__output_type
  >;
