import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__6865f8da6dd9e23a from './6865f8da6dd9e23a';
import record_plan__9071d40c2009076b from './9071d40c2009076b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__6865f8da6dd9e23a,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Medical'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__9071d40c2009076b,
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
