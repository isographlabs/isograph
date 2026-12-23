import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../../Root/fields/LineagePage/output_type';
import type { Root__LineagePage__parameters } from '../../../Root/fields/LineagePage/parameters_type';
import executionPlan from './execution_plan';

export default (record: null, ...parameters: Root__LineagePage__parameters) =>
  executeLoadable(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__LineagePage__output_type
  >;
