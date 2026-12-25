import type { NestedPlan } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__8a20ecf688a5da68 from './8a20ecf688a5da68';
import record_plan__bebf0803978b26f0 from './bebf0803978b26f0';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      args: [],
      data: null,
      nested: record_plan__8a20ecf688a5da68,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      args: [],
      data: null,
      nested: record_plan__bebf0803978b26f0,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'DeathReason.Assassination',
        valueIndex: 0,
        payload: 'Selected',
      },
      {
        kind: 'DeathReason.Medical',
        valueIndex: 1,
        payload: 'Selected',
      },
    ]),
  ],
});
