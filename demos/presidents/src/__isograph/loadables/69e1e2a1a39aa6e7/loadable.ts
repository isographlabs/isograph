import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment } from '@isograph/runtime';
import type { Root__MountRushmorePage__output_type } from '../../entities/Root/fields/MountRushmorePage/output_type';
import record_plan__7154929ff1d7e28b from '../../record_plans/7154929ff1d7e28b';

export default (environment: Environment) =>
  environment.store.execute(
    record_plan__7154929ff1d7e28b().steps,
    [],
    null,
  ) as ItemCleanupPair<Root__MountRushmorePage__output_type>;
