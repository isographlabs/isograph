import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../Root/fields/TimelinePage/output_type';
import executionPlan from './execution_plan';

export default (...parameters: readonly [pageSize: number]) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__TimelinePage__output_type
  >;
