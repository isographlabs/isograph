import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__FavoritesPage__output_type } from '../../../Root/fields/FavoritesPage/output_type';
import type { Root__FavoritesPage__parameters } from '../../../Root/fields/FavoritesPage/parameters_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default (record: Root, ...parameters: Root__FavoritesPage__parameters) =>
  executeLoadable(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__FavoritesPage__output_type
  >;
