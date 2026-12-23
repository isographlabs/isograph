import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Root__AllTermsPage__output_type } from '../../../Root/fields/AllTermsPage/output_type';
import type { Root__AllTermsPage__parameters } from '../../../Root/fields/AllTermsPage/parameters_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default (record: Root, ...parameters: Root__AllTermsPage__parameters) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__AllTermsPage__output_type
  >;
