import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__92cd3f6117311afa from '../../record_plans/92cd3f6117311afa';
import type { ResponseCache } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}) =>
  execute(
    record_plan__92cd3f6117311afa().steps,
    [],
    globals,
    null,
    [],
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
