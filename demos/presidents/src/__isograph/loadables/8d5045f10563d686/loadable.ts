import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../entities/Root/fields/LineagePage/output_type';
import record_plan__d96dbbf84c13d33f from '../../record_plans/d96dbbf84c13d33f';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(
    record_plan__d96dbbf84c13d33f().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__LineagePage__output_type>;
