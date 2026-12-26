import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__343a84d6b3d9daf4 from './343a84d6b3d9daf4';
import record_plan__6af1f2ddfb20b3a3 from './6af1f2ddfb20b3a3';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__343a84d6b3d9daf4,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__6af1f2ddfb20b3a3,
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
