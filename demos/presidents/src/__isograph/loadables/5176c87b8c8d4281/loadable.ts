import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__AllTermsPage__output_type } from '../../Root/fields/AllTermsPage/output_type';
import type { PageSize } from '../../types';
import executionPlan from './execution_plan';

export default (...parameters: readonly [pageSize: PageSize]) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__AllTermsPage__output_type
  >;
