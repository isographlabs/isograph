import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__VicePresidentsPage__output_type } from '../../entities/Root/fields/VicePresidentsPage/output_type';
import record_plan__ea0208093bb4bccd from '../../record_plans/ea0208093bb4bccd';
import type { GraphQLFetch, GraphQLStore } from '../../types';

export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [id: string]) =>
  execute(
    record_plan__ea0208093bb4bccd().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__VicePresidentsPage__output_type>;
