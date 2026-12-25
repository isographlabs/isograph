import type { NestedPlan } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__bd6864dd82029162 from './bd6864dd82029162';
import record_plan__cf1301408e53a276 from './cf1301408e53a276';
import record_plan__e4f47bc7f1bb1426 from './e4f47bc7f1bb1426';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      args: [],
      data: null,
      nested: record_plan__bd6864dd82029162,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      args: [],
      data: null,
      nested: record_plan__e4f47bc7f1bb1426,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      args: [],
      data: null,
      nested: record_plan__cf1301408e53a276,
    },
  ],
  selectionSets: [
    readMatch([
      {
        kind: 'TermEnd.Completed',
        valueIndex: 0,
        payload: 'Unit',
      },
      {
        kind: 'TermEnd.DiedInOffice',
        valueIndex: 1,
        payload: 'Selected',
      },
      {
        kind: 'TermEnd.Resigned',
        valueIndex: 2,
        payload: 'Selected',
      },
    ]),
  ],
});
