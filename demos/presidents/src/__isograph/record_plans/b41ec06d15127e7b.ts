import type { NestedPlan, ValueIndex } from '@isograph/runtime';
import { readMatch, selectVariant } from '@isograph/runtime';
import record_plan__4ea5c54cc6595d2f from './4ea5c54cc6595d2f';
import record_plan__5a924ce2d2ac74da from './5a924ce2d2ac74da';
import record_plan__ca3d163bab055381 from './ca3d163bab055381';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Completed'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__ca3d163bab055381,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.DiedInOffice'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__4ea5c54cc6595d2f,
    },
    {
      kind: 'ConstructField',
      field: selectVariant('TermEnd.Resigned'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__5a924ce2d2ac74da,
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
