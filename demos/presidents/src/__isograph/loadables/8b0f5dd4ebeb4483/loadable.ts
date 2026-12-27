import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__8094613ac227deb8 from '../../record_plans/8094613ac227deb8';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    record_plan__8094613ac227deb8().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
