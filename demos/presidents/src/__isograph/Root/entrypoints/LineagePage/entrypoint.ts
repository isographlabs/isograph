import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { Root__LineagePage__output_type } from '../../../Root/fields/LineagePage/output_type';
import type { Root__LineagePage__parameters } from '../../../Root/fields/LineagePage/parameters_type';
import executionPlan from './execution_plan';

export default (
  record: typeof Root__entity,
  ...parameters: Root__LineagePage__parameters
) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__LineagePage__output_type
  >;
