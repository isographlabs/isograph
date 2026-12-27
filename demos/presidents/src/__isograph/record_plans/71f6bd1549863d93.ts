import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__2b56ec3284480613 from './2b56ec3284480613';
import record_plan__9a3425e10a86cce1 from './9a3425e10a86cce1';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__9a3425e10a86cce1,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__2b56ec3284480613,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'DeathReason.Medical',
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
