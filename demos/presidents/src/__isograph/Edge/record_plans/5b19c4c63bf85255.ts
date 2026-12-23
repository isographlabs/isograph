import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { node as Edge__node__resolver } from '../../../data-layer/connection';
import Term__record_plan__b9861bf7c4bdb32b from '../../Term/record_plans/b9861bf7c4bdb32b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Edge__node__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__b9861bf7c4bdb32b,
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
