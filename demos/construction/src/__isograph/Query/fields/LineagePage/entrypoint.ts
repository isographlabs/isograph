import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Query as Query__entity } from '../../../../data-layer/entities';
import executionPlan from './execution_plan';
import type { Query__LineagePage__output_type } from './output_type';
import type { Query__LineagePage__parameters } from './parameters_type';

export default (
  record: typeof Query__entity,
  ...parameters: Query__LineagePage__parameters
) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Query__LineagePage__output_type
  >;
