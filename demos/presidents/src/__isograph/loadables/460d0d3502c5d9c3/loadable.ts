import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { execute } from '@isograph/runtime';
import type { Root__terms__read } from '../../entities/Root/fields/terms/output_type';
import type { Term__Card__output_type } from '../../entities/Term/fields/Card/output_type';
import record_plan__f9f34752c1da057e from '../../record_plans/f9f34752c1da057e';
import type { PresidentIds, TermNumber } from '../../types';

export default (
  environment: Environment,
  ...parameters: readonly [ids: PresidentIds]
) =>
  execute(
    environment.store,
    record_plan__f9f34752c1da057e().steps,
    parameters,
    null,
  ) as ItemCleanupPair<
    ReadonlyCell<{
      readonly terms: ReturnType<
        typeof Root__terms__read<{
          readonly Card: Term__Card__output_type;
          readonly number: TermNumber;
        }>
      >;
    }>
  >;
