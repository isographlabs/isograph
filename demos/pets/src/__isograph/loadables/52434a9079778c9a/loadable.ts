import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__HomePage__output_type } from '../../entities/Root/fields/HomePage/output_type';
import record_plan__94b369692e93de3f from '../../record_plans/94b369692e93de3f';
import type { GraphQLFetch, GraphQLStore } from '../../types';

export default (globals: {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
}) =>
  execute(
    record_plan__94b369692e93de3f().steps,
    [],
    globals,
    null,
  ) as ItemCleanupPair<Root__HomePage__output_type>;
