import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__PetPage__output_type } from '../../entities/Root/fields/PetPage/output_type';
import record_plan__a7ea6b7071590e4c from '../../record_plans/a7ea6b7071590e4c';
import type { GraphQLFetch, GraphQLStore } from '../../types';

export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}, ...parameters: readonly [id: string]) =>
  execute(
    record_plan__a7ea6b7071590e4c().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__PetPage__output_type>;
