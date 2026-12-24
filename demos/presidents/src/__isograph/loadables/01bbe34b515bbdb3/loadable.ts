import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../Root/fields/LineagePage/output_type';
import type { PresidentNumber } from '../../types';
import executionPlan from './execution_plan';

export default (...parameters: readonly [presidentNumber: PresidentNumber]) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__LineagePage__output_type
  >;
