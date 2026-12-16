import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Presidency as Presidency__entity } from '../../../../data-layer/entities';
import executionPlan from './execution_plan';
import type { Presidency__GalleryPage__output_type } from './output_type';

export default (record: typeof Presidency__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<
    Presidency__GalleryPage__output_type
  >;
