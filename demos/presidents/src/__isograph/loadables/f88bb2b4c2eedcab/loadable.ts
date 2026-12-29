import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__8789d8d5c1b43594 from '../../record_plans/8789d8d5c1b43594';
import type { ResponseCache } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [pageSize: number]) =>
  execute(
    record_plan__8789d8d5c1b43594().steps,
    parameters,
    globals,
    null,
    [],
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
