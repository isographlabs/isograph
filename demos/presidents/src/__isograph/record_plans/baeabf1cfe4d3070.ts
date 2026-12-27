import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__2c45b60390c29562 from './2c45b60390c29562';
import record_plan__35912b3561393b15 from './35912b3561393b15';
import record_plan__4eb53013f71ad318 from './4eb53013f71ad318';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__35912b3561393b15,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__4eb53013f71ad318,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__2c45b60390c29562,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'TermEnd.Completed',
        valueIndex: 0 as ValueIndex,
      },
      {
        kind: 'TermEnd.DiedInOffice',
        valueIndex: 1 as ValueIndex,
      },
      {
        kind: 'TermEnd.Resigned',
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
