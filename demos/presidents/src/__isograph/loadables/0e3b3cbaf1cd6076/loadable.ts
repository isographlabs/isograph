import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../entities/Root/fields/LineagePage/output_type';
import record_plan__b733b17ed1298c2a from '../../record_plans/b733b17ed1298c2a';
import type { ResponseCache, TermId } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [termId: TermId]) =>
  execute(
    record_plan__b733b17ed1298c2a().steps,
    parameters,
    globals,
    null,
    [],
  ) as ItemCleanupPair<Root__LineagePage__output_type>;
