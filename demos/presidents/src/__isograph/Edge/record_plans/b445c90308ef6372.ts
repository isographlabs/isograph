import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { node as Edge__node__resolver } from '../../../data-layer/connection';
import Term__record_plan__93c823c4f51d9bf6 from '../../Term/record_plans/93c823c4f51d9bf6';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Edge<T0>.node',
      field: Edge__node__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__93c823c4f51d9bf6,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
