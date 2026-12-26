import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { execute } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__92cd3f6117311afa from '../../record_plans/92cd3f6117311afa';

export default (environment: Environment) =>
  execute(
    environment.store,
    record_plan__92cd3f6117311afa().steps,
    [],
    null,
  ) as ItemCleanupPair<ReadonlyCell<Root__MountRushmorePage__output_type>>;
