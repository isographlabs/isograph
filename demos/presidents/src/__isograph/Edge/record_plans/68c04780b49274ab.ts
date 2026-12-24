import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { node as Edge__node__resolver } from '../../../data-layer/connection';
import President__record_plan__164087d68c13c135 from '../../President/record_plans/164087d68c13c135';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Edge__node__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__164087d68c13c135,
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
