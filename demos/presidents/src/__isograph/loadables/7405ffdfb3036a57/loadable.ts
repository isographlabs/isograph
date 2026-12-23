import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__FavoritesPage__output_type } from '../../Root/fields/FavoritesPage/output_type';
import type { PresidentId } from '../../types';
import executionPlan from './execution_plan';

export default (...parameters: readonly [ids: ReadonlyArray<PresidentId>]) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__FavoritesPage__output_type
  >;
