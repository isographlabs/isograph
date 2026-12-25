import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../entities/Root/fields/LineagePage/output_type';
import record_plan__ff030123ebfe4e44 from '../../record_plans/ff030123ebfe4e44';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    record_plan__ff030123ebfe4e44().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__LineagePage__output_type>;
