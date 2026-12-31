import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__df11076d61ad13c1 from '../../record_plans/df11076d61ad13c1';
import type { ResponseCache, Voice } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
  readonly voice: Voice;
}) =>
  execute(
    record_plan__df11076d61ad13c1().steps,
    [],
    globals,
    null,
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
