import type { ItemCleanupPair } from '@isograph/disposable-types';
import { execute } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__741c54f927df9437 from '../../record_plans/741c54f927df9437';
import type { ResponseCache, TermId } from '../../types';

export default (globals: {
  readonly cache: ResponseCache;
}, ...parameters: readonly [termId: TermId]) =>
  execute(
    record_plan__741c54f927df9437().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
