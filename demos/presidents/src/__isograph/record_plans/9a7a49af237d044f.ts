import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__6ee0a4402c846a23 from './6ee0a4402c846a23';
import record_plan__8acede508b4b8614 from './8acede508b4b8614';
import record_plan__ca3d163bab055381 from './ca3d163bab055381';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__ca3d163bab055381,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__8acede508b4b8614,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__6ee0a4402c846a23,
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
