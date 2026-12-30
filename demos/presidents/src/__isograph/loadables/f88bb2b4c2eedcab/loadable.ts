import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__TimelinePage__output_type } from '../../entities/Root/fields/TimelinePage/output_type';
import record_plan__037cd9f9e54b1bf3 from '../../record_plans/037cd9f9e54b1bf3';
import type { ResponseCache } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [pageSize: number]) =>
  execute(
    record_plan__037cd9f9e54b1bf3().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__TimelinePage__output_type>;
