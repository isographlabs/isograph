import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__1db94dea6d192caf from '../../record_plans/1db94dea6d192caf';
import type { ResponseCache, TermId } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [termId: TermId]) =>
  execute(
    record_plan__1db94dea6d192caf().steps,
    parameters,
    globals,
    null,
    [],
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
