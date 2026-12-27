import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__35912b3561393b15 from './35912b3561393b15';
import record_plan__5fa8c46d73a2c2ff from './5fa8c46d73a2c2ff';
import record_plan__72550db8dfef0b27 from './72550db8dfef0b27';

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
      nested: record_plan__72550db8dfef0b27,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__5fa8c46d73a2c2ff,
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
