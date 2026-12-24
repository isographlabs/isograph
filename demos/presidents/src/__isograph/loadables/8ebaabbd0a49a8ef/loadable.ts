import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { President__Card__output_type } from '../../President/fields/Card/output_type';
import type { President__number__read } from '../../President/fields/number/output_type';
import type { Root__presidents__read } from '../../Root/fields/presidents/output_type';
import type { PresidentNumber } from '../../types';
import executionPlan from './execution_plan';

export default (
  ...parameters: readonly [numbers: ReadonlyArray<PresidentNumber>]
) =>
  executeLoadable(executionPlan(), parameters, null) as ItemCleanupPair<{
    readonly presidents: ReturnType<
      typeof Root__presidents__read<{
        readonly Card: President__Card__output_type;
        readonly number: ReturnType<
          typeof President__number__read<PresidentNumber>
        >;
      }>
    >;
  }>;
