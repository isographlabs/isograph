import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { asSome as Option__asSome$President__resolver } from '../../../data-layer/fields';
import President__record_plan__423ee615b9c8c836 from '../../President/record_plans/423ee615b9c8c836';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Option__asSome$President__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__423ee615b9c8c836,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'asSome' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
