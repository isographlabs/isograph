import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { execute } from '@isograph/runtime';
import type { Root__LineagePage__output_type } from '../../entities/Root/fields/LineagePage/output_type';
import record_plan__b733b17ed1298c2a from '../../record_plans/b733b17ed1298c2a';
import type { TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  execute(
    environment.store,
    record_plan__b733b17ed1298c2a().steps,
    parameters,
    null,
  ) as ItemCleanupPair<ReadonlyCell<Root__LineagePage__output_type>>;
