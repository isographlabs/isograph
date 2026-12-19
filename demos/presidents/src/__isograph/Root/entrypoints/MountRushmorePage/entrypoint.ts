import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { Root__MountRushmorePage__output_type } from '../../../Root/fields/MountRushmorePage/output_type';
import executionPlan from './execution_plan';

export default (record: typeof Root__entity) =>
  executeEntrypoint(executionPlan(), [], record) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
