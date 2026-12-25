import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__e60418be2d8e02ca from '../../record_plans/e60418be2d8e02ca';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    record_plan__e60418be2d8e02ca().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
