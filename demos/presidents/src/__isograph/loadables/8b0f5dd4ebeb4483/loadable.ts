import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../Root/fields/GalleryPage/output_type';
import Root__record_plan__4393f33bc9836d94 from '../../Root/record_plans/4393f33bc9836d94';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    Root__record_plan__4393f33bc9836d94().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
