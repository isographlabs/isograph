import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../../Root/fields/MountRushmorePage/output_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default (record: Root) =>
  executeLoadable(executionPlan(), [], record) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
