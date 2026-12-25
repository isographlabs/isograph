import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../Root/fields/LineagePage/output_type';
import Root__record_plan__ff030123ebfe4e44 from '../../Root/record_plans/ff030123ebfe4e44';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    Root__record_plan__ff030123ebfe4e44().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__LineagePage__output_type>;
