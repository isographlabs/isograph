import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__VicePresidentsPage__output_type } from '../../entities/Root/fields/VicePresidentsPage/output_type';
import record_plan__cf7e89afdcbd5390 from '../../record_plans/cf7e89afdcbd5390';
import type { GraphQLStore } from '../../types';

export default (globals: {
  readonly graphqlStore: GraphQLStore;
}) =>
  execute(
    record_plan__cf7e89afdcbd5390().steps,
    [],
    globals,
    null,
  ) as ItemCleanupPair<Root__VicePresidentsPage__output_type>;
