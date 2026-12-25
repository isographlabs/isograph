import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__7e0de27ad5abed92 from './7e0de27ad5abed92';
import record_plan__bb79cf0133bc06ac from './bb79cf0133bc06ac';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__bb79cf0133bc06ac,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__7e0de27ad5abed92,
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
