import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../../Root/fields/MountRushmorePage/output_type';
import executionPlan from './execution_plan';

export default (record: null) =>
  executeLoadable(executionPlan(), [], record) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
