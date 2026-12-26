import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { execute } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../entities/Root/fields/GalleryPage/output_type';
import record_plan__1db94dea6d192caf from '../../record_plans/1db94dea6d192caf';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  execute(
    environment.store,
    record_plan__1db94dea6d192caf().steps,
    parameters,
    null,
  ) as ItemCleanupPair<ReadonlyCell<Root__GalleryPage__output_type>>;
